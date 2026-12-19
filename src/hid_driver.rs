use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use hidapi::{HidApi, HidDevice};

use crate::models::{
    find_model_by_pid, web_code_to_hid, ConnectMode, Macro, MouseConfig, MouseKey,
    MouseModelSpec, USAGE_PAGE_VENDOR, USAGE_VENDOR, VENDOR_ID_24G, VENDOR_ID_WIRED,
};

#[derive(Debug, Clone)]
pub struct DetectedDevice {
    pub path: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub model: &'static MouseModelSpec,
    pub connect_mode: ConnectMode,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum HidEvent {
    DevicesUpdated(Vec<DetectedDevice>),
    Connected {
        path: String,
        version: String,
        battery: u8,
        charge_flag: u8,
        keys: Option<Vec<MouseKey>>,
        config: Option<MouseConfig>,
    },
    Disconnected,
    StatusChanged {
        dpi_index: u8,
        report_rate: u8,
    },
    BatteryChanged {
        battery: u8,
        charge_flag: u8,
    },
    MouseStatusChanged {
        status: u8,
    },
    Error(String),
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum HidCommand {
    Connect(DetectedDevice),
    Disconnect,
    SetMouseKeys {
        keys: Vec<MouseKey>,
        key_count: usize,
    },
    ResetAllMouseKeys,
    SetMouseConfig(MouseConfig),
    SetLightMode(u8),
    SetMacro {
        macros: Vec<Macro>,
        index: usize,
    },
    ResetMacroData,
    RefreshConfig,
    Shutdown,
}

pub struct HidBridge {
    cmd_tx: Sender<HidCommand>,
    pub evt_rx: Receiver<HidEvent>,
    worker: Option<thread::JoinHandle<()>>,
}

impl HidBridge {
    pub fn spawn() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (evt_tx, evt_rx) = mpsc::channel();

        let handle = thread::spawn(move || {
            hid_worker_loop(cmd_rx, evt_tx);
        });

        Self {
            cmd_tx,
            evt_rx,
            worker: Some(handle),
        }
    }

    pub fn send(&self, cmd: HidCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn shutdown(&mut self) {
        let _ = self.cmd_tx.send(HidCommand::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn scan_devices(api: &HidApi) -> Vec<DetectedDevice> {
    let mut found = Vec::new();
    for info in api.device_list() {
        let vid = info.vendor_id();
        let pid = info.product_id();
        if vid != VENDOR_ID_WIRED && vid != VENDOR_ID_24G {
            continue;
        }
        if info.usage_page() != USAGE_PAGE_VENDOR || info.usage() != USAGE_VENDOR {
            continue;
        }
        let Some(model) = find_model_by_pid(pid) else {
            continue;
        };
        let path = info.path().to_string_lossy().to_string();
        if found.iter().any(|d: &DetectedDevice| d.path == path) {
            continue;
        }
        found.push(DetectedDevice {
            path,
            vendor_id: vid,
            product_id: pid,
            model,
            connect_mode: if vid == VENDOR_ID_WIRED {
                ConnectMode::Wired
            } else {
                ConnectMode::Wireless24G
            },
        });
    }
    found.sort_by_key(|d| if d.vendor_id == VENDOR_ID_WIRED { 0 } else { 1 });
    found
}

fn hid_worker_loop(cmd_rx: Receiver<HidCommand>, evt_tx: Sender<HidEvent>) {
    let mut api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            let _ = evt_tx.send(HidEvent::Error(format!("Failed to initialize HID API: {e}")));
            return;
        }
    };

    let mut last_devices = scan_devices(&api);
    let _ = evt_tx.send(HidEvent::DevicesUpdated(last_devices.clone()));

    let mut active_dev: Option<(DetectedDevice, HidDevice)> = None;
    let mut last_scan = Instant::now();
    let mut should_exit = false;

    loop {
        // 1. Drain commands
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                HidCommand::Connect(target) => {
                    active_dev = None;
                    let _ = api.refresh_devices();
                    let open_res = api
                        .device_list()
                        .find(|d| d.path().to_string_lossy() == target.path)
                        .and_then(|d| d.open_device(&api).ok())
                        .or_else(|| {
                            api.device_list()
                                .find(|d| {
                                    d.vendor_id() == target.vendor_id
                                        && d.product_id() == target.product_id
                                        && d.usage_page() == USAGE_PAGE_VENDOR
                                        && d.usage() == USAGE_VENDOR
                                })
                                .and_then(|d| d.open_device(&api).ok())
                        });

                    if let Some(dev) = open_res {
                        let version =
                            query_version(&dev, &evt_tx).unwrap_or_else(|| "1.0.1".into());
                        let (battery, charge_flag) =
                            query_battery(&dev, &evt_tx).unwrap_or((0, 0));
                        let _ = query_mouse_info(&dev, &evt_tx);
                        let keys = query_mouse_keys(&dev, target.model.key_count, &evt_tx);
                        let config = query_mouse_config(&dev, &evt_tx);
                        let path = target.path.clone();
                        active_dev = Some((target, dev));
                        let _ = evt_tx.send(HidEvent::Connected {
                            path,
                            version,
                            battery,
                            charge_flag,
                            keys,
                            config,
                        });
                    } else {
                        let _ = evt_tx.send(HidEvent::Error(
                            "Failed to open HID mouse interface".into(),
                        ));
                    }
                }
                HidCommand::Disconnect => {
                    active_dev = None;
                }
                HidCommand::SetMouseKeys { keys, key_count } => {
                    if let Some((_, ref dev)) = active_dev {
                        let pkt = build_set_mouse_keys_packet(&keys, key_count);
                        write_and_drain(dev, &pkt, &evt_tx);
                    }
                }
                HidCommand::ResetAllMouseKeys => {
                    if let Some((_, ref dev)) = active_dev {
                        let pkt = build_reset_all_keys_packet();
                        write_and_drain(dev, &pkt, &evt_tx);
                    }
                }
                HidCommand::SetMouseConfig(cfg) => {
                    if let Some((_, ref dev)) = active_dev {
                        let pkt = build_set_config_packet(&cfg);
                        write_and_drain(dev, &pkt, &evt_tx);
                    }
                }
                HidCommand::SetLightMode(mode) => {
                    if let Some((_, ref dev)) = active_dev {
                        let mut pkt = [0u8; 64];
                        pkt[0] = 240;
                        pkt[1] = 33;
                        pkt[4] = 3;
                        pkt[10] = mode;
                        write_and_drain(dev, &pkt, &evt_tx);
                    }
                }
                HidCommand::SetMacro { macros, index } => {
                    if let Some((_, ref dev)) = active_dev {
                        let packets = build_macro_packets(&macros, index);
                        for pkt in packets {
                            write_and_drain(dev, &pkt, &evt_tx);
                        }
                    }
                }
                HidCommand::ResetMacroData => {
                    if let Some((_, ref dev)) = active_dev {
                        let mut pkt = [0u8; 64];
                        pkt[0] = 6;
                        pkt[1] = 15;
                        pkt[2] = 4;
                        write_and_drain(dev, &pkt, &evt_tx);
                    }
                }
                HidCommand::RefreshConfig => {
                    if let Some((ref target, ref dev)) = active_dev {
                        let version =
                            query_version(dev, &evt_tx).unwrap_or_else(|| "1.0.1".into());
                        let (battery, charge_flag) =
                            query_battery(dev, &evt_tx).unwrap_or((0, 0));
                        let keys = query_mouse_keys(dev, target.model.key_count, &evt_tx);
                        let config = query_mouse_config(dev, &evt_tx);
                        let _ = evt_tx.send(HidEvent::Connected {
                            path: target.path.clone(),
                            version,
                            battery,
                            charge_flag,
                            keys,
                            config,
                        });
                    }
                }
                HidCommand::Shutdown => {
                    should_exit = true;
                }
            }
        }
        if should_exit {
            return;
        }

        // 2. Poll incoming HID input reports when connected
        if let Some((_, ref dev)) = active_dev {
            let mut buf = [0u8; 65];
            match dev.read_timeout(&mut buf, 20) {
                Ok(n) if n > 0 => {
                    dispatch_async_report(&buf[..n], &evt_tx);
                }
                Err(_) => {
                    active_dev = None;
                    let _ = evt_tx.send(HidEvent::Disconnected);
                }
                _ => {}
            }
        } else {
            thread::sleep(Duration::from_millis(25));
        }

        // 3. Hotplug device scan every 800ms
        if last_scan.elapsed() >= Duration::from_millis(800) {
            last_scan = Instant::now();
            if api.refresh_devices().is_ok() {
                let current = scan_devices(&api);
                let changed = current.len() != last_devices.len()
                    || current
                        .iter()
                        .zip(last_devices.iter())
                        .any(|(a, b)| a.path != b.path || a.product_id != b.product_id);
                if changed {
                    if let Some((ref active, _)) = active_dev {
                        if !current.iter().any(|d| d.path == active.path) {
                            active_dev = None;
                            let _ = evt_tx.send(HidEvent::Disconnected);
                        }
                    }
                    last_devices = current.clone();
                    let _ = evt_tx.send(HidEvent::DevicesUpdated(current));
                }
            }
        }
    }
}

fn normalize_report(raw: &[u8]) -> &[u8] {
    if raw.len() >= 2 && raw[0] == 240 && !matches!(raw[1], 82 | 237) {
        &raw[1..]
    } else {
        raw
    }
}

fn dispatch_async_report(raw: &[u8], evt_tx: &Sender<HidEvent>) {
    let o = normalize_report(raw);
    if o.len() >= 10 && o[0] == 250 && o[8] != 208 {
        let _ = evt_tx.send(HidEvent::StatusChanged {
            dpi_index: o[8].saturating_sub(1),
            report_rate: o[9].saturating_sub(1),
        });
    } else if o.len() >= 9 && o[0] == 48 {
        let _ = evt_tx.send(HidEvent::BatteryChanged {
            battery: o[7],
            charge_flag: o[8],
        });
    } else if o.len() >= 9 && o[0] == 240 && o[1] == 237 {
        let _ = evt_tx.send(HidEvent::MouseStatusChanged { status: o[8] });
    }
}

fn write_and_read_matching<F>(
    dev: &HidDevice,
    pkt: &[u8; 64],
    evt_tx: &Sender<HidEvent>,
    matcher: F,
) -> Option<Vec<u8>>
where
    F: Fn(&[u8]) -> bool,
{
    dev.write(pkt).ok()?;
    let deadline = Instant::now() + Duration::from_millis(500);
    let mut buf = [0u8; 65];
    while Instant::now() < deadline {
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .clamp(10, 150) as i32;
        match dev.read_timeout(&mut buf, remaining) {
            Ok(n) if n > 0 => {
                let norm = normalize_report(&buf[..n]);
                if matcher(norm) {
                    return Some(norm.to_vec());
                }
                dispatch_async_report(&buf[..n], evt_tx);
            }
            _ => {}
        }
    }
    None
}

fn write_and_drain(dev: &HidDevice, pkt: &[u8; 64], evt_tx: &Sender<HidEvent>) {
    if dev.write(pkt).is_ok() {
        let mut buf = [0u8; 65];
        if let Ok(n) = dev.read_timeout(&mut buf, 40) {
            if n > 0 {
                dispatch_async_report(&buf[..n], evt_tx);
            }
        }
    }
}

fn query_version(dev: &HidDevice, evt_tx: &Sender<HidEvent>) -> Option<String> {
    let mut pkt = [0u8; 64];
    pkt[0] = 240;
    pkt[1] = 3;
    let t = write_and_read_matching(dev, &pkt, evt_tx, |o| o.len() >= 25 && o[0] == 3)?;
    let mut ver = String::new();
    for (idx, b) in [t[22], t[23], t[24]].iter().enumerate() {
        if *b >= 48 && *b <= 57 {
            ver.push(*b as char);
        } else {
            ver.push('0');
        }
        if idx < 2 {
            ver.push('.');
        }
    }
    Some(ver)
}

fn query_battery(dev: &HidDevice, evt_tx: &Sender<HidEvent>) -> Option<(u8, u8)> {
    let mut pkt = [0u8; 64];
    pkt[0] = 240;
    pkt[1] = 48;
    pkt[2] = 165;
    pkt[3] = 11;
    pkt[4] = 46;
    pkt[5] = 1;
    pkt[6] = 1;
    pkt[7] = 1;
    let o = write_and_read_matching(dev, &pkt, evt_tx, |r| r.len() >= 9 && r[0] == 48)?;
    Some((o[7], o[8]))
}

fn query_mouse_info(dev: &HidDevice, evt_tx: &Sender<HidEvent>) -> Option<String> {
    let mut pkt = [0u8; 64];
    pkt[0] = 240;
    pkt[1] = 82;
    pkt[2] = 165;
    pkt[3] = 11;
    pkt[4] = 26;
    let t = write_and_read_matching(dev, &pkt, evt_tx, |o| {
        o.len() >= 22 && o[0] == 240 && o[1] == 82
    })?;
    if t[8] != 0 {
        let s: String = t[8..22].iter().map(|&b| b as char).collect();
        return Some(s);
    }
    None
}

fn query_mouse_keys(
    dev: &HidDevice,
    key_count: usize,
    evt_tx: &Sender<HidEvent>,
) -> Option<Vec<MouseKey>> {
    let mut pkt = [0u8; 64];
    pkt[0] = 240;
    pkt[1] = 8;
    pkt[2] = 165;
    pkt[3] = 11;
    pkt[4] = 44;
    let t = write_and_read_matching(dev, &pkt, evt_tx, |o| o.len() >= 31 && o[0] == 8)?;
    let o = &t[7..];
    let mut out = Vec::with_capacity(key_count);
    for i in 0..key_count.min(6) {
        let base = i * 4;
        if base + 3 < o.len() {
            out.push(MouseKey {
                index: i,
                key_value: i,
                key_name: String::new(),
                lang: String::new(),
                key_type: o[base],
                code1: o[base + 1],
                code2: o[base + 2],
                code3: o[base + 3],
            });
        }
    }
    Some(out)
}

fn validate_dpi(v: u32) -> u32 {
    v.clamp(50, 50000)
}

fn query_mouse_config(dev: &HidDevice, evt_tx: &Sender<HidEvent>) -> Option<MouseConfig> {
    let mut pkt = [0u8; 64];
    pkt[0] = 240;
    pkt[1] = 14;
    pkt[2] = 165;
    pkt[3] = 11;
    pkt[4] = 46;
    pkt[5] = 1;
    pkt[6] = 1;
    pkt[7] = 1;
    let t = write_and_read_matching(dev, &pkt, evt_tx, |o| o.len() >= 54 && o[0] == 14)?;
    if (t[13] == 0 && t[14] == 0 && t[15] == 0)
        || (t[13] == 255 && t[14] == 255 && t[15] == 255)
    {
        return Some(MouseConfig {
            light_mode: 0,
            report_rate: 3,
            dpi_index: 2,
            dpi_flag: 6,
            dpi_count: 6,
            dpi1_value: 800,
            dpi2_value: 1600,
            dpi3_value: 2400,
            dpi4_value: 3200,
            dpi5_value: 5000,
            dpi6_value: 12000,
            scroll_flag: 0,
            lod_value: 1,
            sensor_flag: 53,
            key_respond: 8,
            sleep_light: 10,
            highspeed_mode: 0,
            wakeup_flag: 1,
            move_light_flag: 0,
        });
    }
    let u16_le = |lo: u8, hi: u8| -> u32 { ((hi as u32) << 8) | (lo as u32) };
    Some(MouseConfig {
        light_mode: t[8],
        report_rate: t[9].saturating_sub(1),
        dpi_index: t[11].saturating_sub(1),
        dpi_flag: t[10],
        dpi_count: t[10],
        dpi1_value: validate_dpi(u16_le(t[12], t[13])),
        dpi2_value: validate_dpi(u16_le(t[14], t[15])),
        dpi3_value: validate_dpi(u16_le(t[16], t[17])),
        dpi4_value: validate_dpi(u16_le(t[18], t[19])),
        dpi5_value: validate_dpi(u16_le(t[20], t[21])),
        dpi6_value: validate_dpi(u16_le(t[22], t[23])),
        scroll_flag: t[47],
        lod_value: t[48],
        sensor_flag: t[49],
        key_respond: t[50],
        sleep_light: t[51],
        highspeed_mode: t[52],
        wakeup_flag: (t[53] >> 4) & 15,
        move_light_flag: (t[53] >> 4) & 15,
    })
}

pub fn build_reset_all_keys_packet() -> [u8; 64] {
    let mut t = [0u8; 64];
    t[0] = 240;
    t[1] = 9;
    t[2] = 165;
    t[3] = 34;
    t[4] = 44;
    t[8] = 32; t[9] = 1;
    t[12] = 32; t[13] = 2;
    t[16] = 32; t[17] = 4;
    t[20] = 32; t[21] = 8;
    t[24] = 32; t[25] = 16;
    t[28] = 33; t[29] = 85;
    t[32] = 33; t[33] = 56; t[34] = 1;
    t[36] = 33; t[37] = 56; t[38] = 255;
    t
}

pub fn build_set_mouse_keys_packet(keys: &[MouseKey], key_count: usize) -> [u8; 64] {
    let mut t = build_reset_all_keys_packet();
    let count = key_count.min(keys.len()).min(6);
    for (i, k) in keys.iter().take(count).enumerate() {
        t[4 * i + 8] = k.key_type;
        t[4 * i + 9] = k.code1;
        t[4 * i + 10] = k.code2;
        t[4 * i + 11] = k.code3;
    }
    t
}

pub fn build_set_config_packet(cfg: &MouseConfig) -> [u8; 64] {
    let mut t = [0u8; 64];
    t[0] = 240;
    t[1] = 15;
    t[2] = 174;
    t[3] = 10;
    t[4] = 47;
    t[5] = 1;
    t[6] = 1;
    t[7] = 1;
    t[10] = cfg.report_rate.saturating_add(1);
    t[11] = cfg.dpi_count;
    t[12] = cfg.dpi_index.saturating_add(1);
    let dpis = cfg.dpi_values();
    for (i, &val) in dpis.iter().enumerate() {
        t[13 + i * 2] = (val & 0xFF) as u8;
        t[14 + i * 2] = ((val >> 8) & 0xFF) as u8;
    }
    t[48] = cfg.scroll_flag;
    t[49] = cfg.lod_value;
    t[50] = cfg.sensor_flag;
    t[51] = cfg.key_respond;
    t[52] = cfg.sleep_light;
    t[53] = cfg.highspeed_mode;
    t[54] = ((cfg.wakeup_flag & 0x0F) << 4) | (cfg.move_light_flag & 0x0F);
    t
}

#[derive(Debug, Clone)]
struct EncodedMacroStep {
    code: u8,
    action: String,
    delay: u32,
}

pub fn build_macro_packets(macros: &[Macro], macro_page_index: usize) -> Vec<[u8; 64]> {
    let mut header = [0u8; 64];
    let mut data_byte_len: usize = 0;
    let mut encoded_macros: Vec<Vec<EncodedMacroStep>> = Vec::with_capacity(macros.len());

    for (idx, m) in macros.iter().take(32).enumerate() {
        let mut steps: Vec<EncodedMacroStep> = Vec::new();
        for act in &m.actions {
            if act.action_type == 1 {
                let code = web_code_to_hid(&act.web_code);
                steps.push(EncodedMacroStep {
                    code,
                    action: act.action.clone(),
                    delay: 0,
                });
            } else if act.action_type == 3 {
                let code = match act.web_code.as_str() {
                    "0" => 1,
                    "1" => 4,
                    "2" => 2,
                    "3" => 8,
                    "4" => 16,
                    _ => 1,
                };
                steps.push(EncodedMacroStep {
                    code,
                    action: act.action.clone(),
                    delay: 0,
                });
            } else if act.action_type == 2 {
                if let Some(last) = steps.last_mut() {
                    last.delay = last.delay.saturating_add(act.delay.max(10));
                }
            }
        }

        if !steps.is_empty() {
            let off = data_byte_len + 68;
            header[2 * idx] = (off & 0xFF) as u8;
            header[2 * idx + 1] = ((off >> 8) & 0xFF) as u8;
            data_byte_len += 4 * steps.len();
        } else {
            header[2 * idx] = 64;
            header[2 * idx + 1] = 0;
        }
        encoded_macros.push(steps);
    }

    let mut payload = vec![0u8; data_byte_len];
    let mut c = 0usize;
    for steps in &encoded_macros {
        let len = steps.len();
        for (i, step) in steps.iter().enumerate() {
            let delay = if step.delay == 0 { 2 } else { step.delay };
            let is_last: u8 = if i + 1 == len { 1 } else { 0 };
            let is_down: u8 = if step.action == "keydown" || step.action == "mousedown" {
                1
            } else {
                0
            };
            let kind_bits: u8 = if step.code >= 224 {
                1
            } else if step.action == "mousedown" || step.action == "mouseup" {
                3
            } else {
                2
            };
            let flags = kind_bits | (is_down << 6) | (is_last << 7);
            payload[c] = (delay & 0xFF) as u8;
            payload[c + 1] = ((delay >> 8) & 0xFF) as u8;
            payload[c + 2] = flags;
            payload[c + 3] = if step.code >= 224 {
                1u8 << (step.code & 15)
            } else {
                step.code
            };
            c += 4;
        }
    }

    let mut full = Vec::with_capacity(68 + payload.len());
    full.extend_from_slice(&header);
    full.extend_from_slice(&[0, 0, 128, 0]);
    full.extend_from_slice(&payload);

    let mut packets = Vec::new();
    for (chunk_idx, chunk) in full.chunks(56).enumerate() {
        let offset = 2048 * macro_page_index + 56 * chunk_idx;
        let mut frame = Vec::with_capacity(4 + chunk.len());
        frame.push(chunk.len() as u8);
        frame.push((offset & 0xFF) as u8);
        frame.push(((offset >> 8) & 0xFF) as u8);
        frame.push(0);
        frame.extend_from_slice(chunk);
        let checksum: u8 = (frame.iter().map(|&b| b as u32).sum::<u32>() & 0xFF) as u8;

        let mut pkt = [0u8; 64];
        pkt[0] = 240;
        pkt[1] = 13;
        pkt[2] = 0;
        pkt[3] = checksum;
        for (i, &b) in frame.iter().enumerate() {
            if 4 + i < 64 {
                pkt[4 + i] = b;
            }
        }
        packets.push(pkt);
    }

    let mut commit = [0u8; 64];
    commit[0] = 240;
    commit[1] = 16;
    commit[2] = 165;
    commit[3] = 34;
    commit[7] = 5;
    packets.push(commit);

    packets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{default_mouse_keys, resolve_key_display_name, MacroAction};

    #[test]
    fn test_reset_all_keys_packet() {
        let pkt = build_reset_all_keys_packet();
        assert_eq!(pkt[0], 240);
        assert_eq!(pkt[1], 9);
        assert_eq!(pkt[2], 165);
        assert_eq!(pkt[3], 34);
        assert_eq!(pkt[4], 44);
        assert_eq!(&pkt[8..12], &[32, 1, 0, 0]);
        assert_eq!(&pkt[28..32], &[33, 85, 0, 0]);
        assert_eq!(&pkt[36..40], &[33, 56, 255, 0]);
    }

    #[test]
    fn test_set_config_packet_encoding() {
        let cfg = MouseConfig {
            report_rate: 3,
            dpi_index: 1,
            dpi_count: 6,
            dpi1_value: 400,
            dpi2_value: 800,
            dpi3_value: 1600,
            dpi4_value: 3200,
            dpi5_value: 6400,
            dpi6_value: 24000,
            scroll_flag: 1,
            lod_value: 1,
            sensor_flag: 0,
            key_respond: 8,
            sleep_light: 10,
            highspeed_mode: 0,
            wakeup_flag: 1,
            move_light_flag: 0,
            ..Default::default()
        };
        let pkt = build_set_config_packet(&cfg);
        assert_eq!(pkt[0], 240);
        assert_eq!(pkt[1], 15);
        assert_eq!(pkt[10], 4); // report_rate + 1
        assert_eq!(pkt[11], 6); // dpi_count
        assert_eq!(pkt[12], 2); // dpi_index + 1
        assert_eq!((pkt[14] as u32) << 8 | pkt[13] as u32, 400);
        assert_eq!((pkt[24] as u32) << 8 | pkt[23] as u32, 24000);
        assert_eq!(pkt[48], 1); // scroll_flag
        assert_eq!(pkt[52], 10); // sleep_light
        assert_eq!(pkt[54], 16); // wakeup_flag << 4
    }

    #[test]
    fn test_macro_packet_encoding() {
        let macros = vec![Macro {
            name: "TestMacro".into(),
            macro_type: 0,
            cycle: Some(1),
            actions: vec![
                MacroAction {
                    id: "1".into(),
                    action_type: 1,
                    web_code: "KeyA".into(),
                    action: "keydown".into(),
                    delay: 0,
                },
                MacroAction {
                    id: "2".into(),
                    action_type: 2,
                    web_code: String::new(),
                    action: String::new(),
                    delay: 50,
                },
                MacroAction {
                    id: "3".into(),
                    action_type: 1,
                    web_code: "KeyA".into(),
                    action: "keyup".into(),
                    delay: 0,
                },
            ],
        }];
        let pkts = build_macro_packets(&macros, 0);
        assert!(pkts.len() >= 2);
        assert_eq!(pkts[0][0], 240);
        assert_eq!(pkts[0][1], 13);
        let commit = pkts.last().unwrap();
        assert_eq!(&commit[0..8], &[240, 16, 165, 34, 0, 0, 0, 5]);
    }

    #[test]
    fn test_english_key_display_resolution() {
        let keys = default_mouse_keys(6);
        assert_eq!(
            resolve_key_display_name(keys[0].key_type, keys[0].code1, keys[0].code2, keys[0].code3, &[]),
            "Left button"
        );
        assert_eq!(resolve_key_display_name(16, 1, 6, 0, &[]), "Copy");
        assert_eq!(resolve_key_display_name(16, 1, 29, 0, &[]), "Ctrl + Z");
        assert_eq!(resolve_key_display_name(16, 3, 4, 0, &[]), "CTRL+SHIFT+A");
        assert_eq!(
            resolve_key_display_name(112, 0, 1, 0, &[Macro {
                name: "MyCombo".into(),
                macro_type: 0,
                cycle: Some(1),
                actions: vec![],
            }]),
            "MyCombo"
        );
    }

    #[test]
    fn test_all_categories_encode_and_resolve_roundtrip() {
        use crate::models::{KEYBOARD_CATEGORIES, ORDER_CATEGORIES, SYSTEM_CATEGORIES};

        let mut total_checked = 0usize;
        for (group_name, cats) in [
            ("SYSTEM", SYSTEM_CATEGORIES),
            ("KEYBOARD", KEYBOARD_CATEGORIES),
            ("ORDER", ORDER_CATEGORIES),
        ] {
            for cat in cats {
                for item in cat.items {
                    let mut keys = default_mouse_keys(6);
                    keys[4] = MouseKey {
                        index: 4,
                        key_value: 4,
                        key_name: item.name.to_string(),
                        lang: String::new(),
                        key_type: item.key_type,
                        code1: item.code1,
                        code2: item.code2,
                        code3: item.code3,
                    };
                    let pkt = build_set_mouse_keys_packet(&keys, 6);
                    let base = 4 * 4 + 8;
                    assert_eq!(
                        &pkt[base..base + 4],
                        &[item.key_type, item.code1, item.code2, item.code3],
                        "{group_name}/{}/{} bytes mismatch",
                        cat.name,
                        item.name
                    );
                    let resolved = resolve_key_display_name(
                        pkt[base],
                        pkt[base + 1],
                        pkt[base + 2],
                        pkt[base + 3],
                        &[],
                    );
                    assert!(
                        !resolved.is_empty(),
                        "{group_name}/{}/{} failed to resolve display name",
                        cat.name,
                        item.name
                    );
                    assert!(
                        !resolved.contains('\0'),
                        "{group_name}/{}/{} contains NUL byte",
                        cat.name,
                        item.name
                    );
                    total_checked += 1;
                }
            }
        }
        assert!(total_checked > 100, "expected >100 key entries, got {total_checked}");
    }

    #[test]
    fn test_all_egui_keys_map_to_valid_hid_and_label() {
        use crate::models::{egui_key_to_web_code, web_code_label};
        let keys = [
            egui::Key::A, egui::Key::B, egui::Key::C, egui::Key::D, egui::Key::E,
            egui::Key::F, egui::Key::G, egui::Key::H, egui::Key::I, egui::Key::J,
            egui::Key::K, egui::Key::L, egui::Key::M, egui::Key::N, egui::Key::O,
            egui::Key::P, egui::Key::Q, egui::Key::R, egui::Key::S, egui::Key::T,
            egui::Key::U, egui::Key::V, egui::Key::W, egui::Key::X, egui::Key::Y,
            egui::Key::Z,
            egui::Key::Num0, egui::Key::Num1, egui::Key::Num2, egui::Key::Num3,
            egui::Key::Num4, egui::Key::Num5, egui::Key::Num6, egui::Key::Num7,
            egui::Key::Num8, egui::Key::Num9,
            egui::Key::Enter, egui::Key::Escape, egui::Key::Backspace, egui::Key::Tab,
            egui::Key::Space, egui::Key::Minus, egui::Key::Equals,
            egui::Key::OpenBracket, egui::Key::CloseBracket, egui::Key::Backslash,
            egui::Key::Semicolon, egui::Key::Quote, egui::Key::Backtick,
            egui::Key::Comma, egui::Key::Period, egui::Key::Slash,
            egui::Key::F1, egui::Key::F2, egui::Key::F3, egui::Key::F4,
            egui::Key::F5, egui::Key::F6, egui::Key::F7, egui::Key::F8,
            egui::Key::F9, egui::Key::F10, egui::Key::F11, egui::Key::F12,
            egui::Key::Insert, egui::Key::Home, egui::Key::PageUp, egui::Key::Delete,
            egui::Key::End, egui::Key::PageDown,
            egui::Key::ArrowRight, egui::Key::ArrowLeft, egui::Key::ArrowDown, egui::Key::ArrowUp,
        ];
        for k in keys {
            let wc = egui_key_to_web_code(k).unwrap_or_else(|| panic!("unmapped key {k:?}"));
            let hid = web_code_to_hid(wc);
            assert_ne!(hid, 0, "key {k:?} ({wc}) mapped to HID 0");
            assert!(!web_code_label(wc).is_empty(), "key {k:?} ({wc}) missing label");
        }
        for wc in ["ControlLeft", "ShiftLeft", "AltLeft", "MetaLeft"] {
            assert!(web_code_to_hid(wc) >= 224, "{wc} should be modifier >= 224");
            assert!(!web_code_label(wc).is_empty(), "{wc} missing label");
        }
    }

    #[test]
    fn test_macro_multipacket_checksum_modifiers_and_mouse() {
        let mut actions = Vec::new();
        actions.push(MacroAction {
            id: "lead".into(),
            action_type: 2,
            web_code: String::new(),
            action: String::new(),
            delay: 25,
        });
        let seq = [
            (1u8, "ControlLeft", "keydown", 15u32),
            (1u8, "KeyC", "keydown", 5),
            (1u8, "KeyC", "keyup", 20),
            (1u8, "ControlLeft", "keyup", 10),
            (3u8, "0", "mousedown", 30),
            (3u8, "0", "mouseup", 0),
        ];
        for rep in 0..4 {
            for (i, &(atype, wc, act, delay)) in seq.iter().enumerate() {
                actions.push(MacroAction {
                    id: format!("a_{rep}_{i}"),
                    action_type: atype,
                    web_code: wc.into(),
                    action: act.into(),
                    delay: 0,
                });
                if delay > 0 {
                    actions.push(MacroAction {
                        id: format!("d_{rep}_{i}"),
                        action_type: 2,
                        web_code: String::new(),
                        action: String::new(),
                        delay,
                    });
                }
            }
        }
        let macros = vec![Macro {
            name: "MultiPkt".into(),
            macro_type: 0,
            cycle: Some(1),
            actions,
        }];
        let pkts = build_macro_packets(&macros, 0);
        assert_eq!(pkts.len(), 4);
        for pkt in &pkts[..pkts.len() - 1] {
            assert_eq!(pkt[0], 240);
            assert_eq!(pkt[1], 13);
            let chunk_len = pkt[4] as usize;
            assert!(chunk_len > 0 && chunk_len <= 56);
            let calc_sum: u8 = (pkt[4..4 + 4 + chunk_len]
                .iter()
                .map(|&b| b as u32)
                .sum::<u32>()
                & 0xFF) as u8;
            assert_eq!(pkt[3], calc_sum, "macro frame checksum mismatch");
        }
        assert_eq!(&pkts.last().unwrap()[0..8], &[240, 16, 165, 34, 0, 0, 0, 5]);
    }

    #[test]
    fn test_macro_empty_and_delay_only() {
        let macros = vec![
            Macro {
                name: "Empty".into(),
                macro_type: 0,
                cycle: Some(1),
                actions: vec![],
            },
            Macro {
                name: "OnlyDelay".into(),
                macro_type: 0,
                cycle: Some(1),
                actions: vec![MacroAction {
                    id: "d".into(),
                    action_type: 2,
                    web_code: String::new(),
                    action: String::new(),
                    delay: 50,
                }],
            },
        ];
        let pkts = build_macro_packets(&macros, 0);
        assert!(pkts.len() >= 2);
        assert_eq!(pkts[0][8], 64);
        assert_eq!(pkts[0][9], 0);
        assert_eq!(pkts[0][10], 64);
        assert_eq!(pkts[0][11], 0);
    }

    #[test]
    fn test_key_defaults_and_5_key_boundary() {
        let keys5 = default_mouse_keys(5);
        assert_eq!(keys5.len(), 5);
        for i in 0..5 {
            assert!(keys5[i].is_default_for(i));
        }
        let pkt = build_set_mouse_keys_packet(&keys5, 5);
        assert_eq!(&pkt[28..32], &[33, 85, 0, 0]);
        assert_eq!(&pkt[36..40], &[33, 56, 255, 0]);
    }

    #[test]
    fn test_all_categories_have_valid_translation() {
        use crate::models::{ORDER_CATEGORIES, SYSTEM_CATEGORIES};
        use crate::strings::tr;
        for cat in SYSTEM_CATEGORIES.iter().chain(ORDER_CATEGORIES.iter()) {
            assert_ne!(tr(cat.name), "", "empty category name for {}", cat.name);
            for item in cat.items {
                let name_tr = tr(item.name);
                assert!(!name_tr.trim().is_empty(), "empty label for {}", item.name);
                if !item.desc.is_empty() {
                    let desc_tr = tr(item.desc);
                    assert!(!desc_tr.trim().is_empty(), "empty desc for {}", item.desc);
                }
            }
        }
    }

    #[test]
    fn test_profile_macro_and_theme_serde_roundtrip() {
        use crate::models::MouseProfile;
        use crate::storage::ThemeMode;
        let prof = MouseProfile {
            name: "Gaming".into(),
            active: true,
            mouse_keys: default_mouse_keys(6),
            default_config: MouseConfig::default(),
        };
        let json = serde_json::to_string(&prof).unwrap();
        let back: MouseProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "Gaming");
        assert!(back.active);
        assert_eq!(back.mouse_keys.len(), 6);
        assert_eq!(back.default_config, MouseConfig::default());

        for mode in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark] {
            let j = serde_json::to_string(&mode).unwrap();
            let b: ThemeMode = serde_json::from_str(&j).unwrap();
            assert_eq!(b, mode);
        }
    }

    #[test]
    fn test_fit_inside_preserves_aspect_ratio() {
        use crate::ui::theme::fit_inside;
        let bounds = egui::Rect::from_min_size(
            egui::Pos2::new(10.0, 20.0),
            egui::Vec2::new(300.0, 400.0),
        );
        let fitted = fit_inside(bounds, 282.0, 553.0);
        let ratio_orig = 282.0 / 553.0;
        let ratio_fit = fitted.width() / fitted.height();
        assert!((ratio_orig - ratio_fit).abs() < 0.001);
        assert!((fitted.center().x - bounds.center().x).abs() < 0.01);
        assert!((fitted.center().y - bounds.center().y).abs() < 0.01);
        assert!(fitted.width() <= bounds.width() + 0.01);
        assert!(fitted.height() <= bounds.height() + 0.01);
    }

    #[test]
    fn test_cross_profile_macro_deletion_updates_all_profiles() {
        use crate::models::MouseProfile;
        use crate::ui::shift_macro_indices_on_delete;

        let mut active = MouseProfile {
            name: "Active".into(),
            active: true,
            mouse_keys: default_mouse_keys(6),
            default_config: MouseConfig::default(),
        };
        active.mouse_keys[4].key_type = 112;
        active.mouse_keys[4].key_name = "M0".into();
        active.mouse_keys[4].code1 = 0;

        let mut inactive = MouseProfile {
            name: "Inactive".into(),
            active: false,
            mouse_keys: default_mouse_keys(6),
            default_config: MouseConfig::default(),
        };
        inactive.mouse_keys[3].key_type = 112;
        inactive.mouse_keys[3].key_name = "M2".into();
        inactive.mouse_keys[3].code1 = 2;
        inactive.mouse_keys[4].key_type = 112;
        inactive.mouse_keys[4].key_name = "M0".into();
        inactive.mouse_keys[4].code1 = 0;

        let mut profiles = vec![active, inactive];
        shift_macro_indices_on_delete(&mut profiles, 6, 0);

        // Deleted macro 0 resets back to default on BOTH active and inactive profiles
        assert!(profiles[0].mouse_keys[4].is_default_for(4));
        assert!(profiles[1].mouse_keys[4].is_default_for(4));
        // Higher macro index 2 on inactive profile shifts down to 1
        assert_eq!(profiles[1].mouse_keys[3].key_type, 112);
        assert_eq!(profiles[1].mouse_keys[3].code1, 1);
    }

    #[test]
    #[ignore = "Requires a physical NACODEX NJ07/NJ08 mouse plugged in"]
    fn test_hid_key_remap_hardware_roundtrip() {
        let api = HidApi::new().expect("HID API init failed");
        let devices = scan_devices(&api);
        let target = devices.first().expect("No NACODEX mouse detected");
        let dev = api
            .device_list()
            .find(|d| d.path().to_string_lossy() == target.path)
            .expect("Device vanished")
            .open_device(&api)
            .expect("Failed to open HID device");
        let (evt_tx, _evt_rx) = mpsc::channel();
        let original = query_mouse_keys(&dev, target.model.key_count, &evt_tx)
            .expect("Failed to read original keys");

        let mut test_keys = original.clone();
        test_keys[4].key_type = 16;
        test_keys[4].code1 = 1;
        test_keys[4].code2 = 6;
        test_keys[4].code3 = 0;

        let pkt = build_set_mouse_keys_packet(&test_keys, target.model.key_count);
        write_and_drain(&dev, &pkt, &evt_tx);
        std::thread::sleep(Duration::from_millis(80));
        let readback = query_mouse_keys(&dev, target.model.key_count, &evt_tx);

        let restore = build_set_mouse_keys_packet(&original, target.model.key_count);
        write_and_drain(&dev, &restore, &evt_tx);

        let rb = readback.expect("Failed to read back keys after write");
        assert_eq!(rb[4].key_type, 16);
        assert_eq!(rb[4].code1, 1);
        assert_eq!(rb[4].code2, 6);
        assert_eq!(rb[4].code3, 0);
    }
}

