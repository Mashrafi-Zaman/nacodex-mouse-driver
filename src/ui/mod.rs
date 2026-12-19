pub mod detail;
pub mod dpi_tab;
pub mod home;
pub mod keys_tab;
pub mod others_tab;
pub mod performance_tab;
pub mod theme;
pub mod toast;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::hid_driver::{DetectedDevice, HidBridge, HidCommand, HidEvent};
use crate::models::{
    default_mouse_keys, resolve_key_display_name, Macro, MouseConfig, MouseModelSpec,
    MouseProfile,
};
use crate::storage::{
    load_macros, load_profiles, load_theme_mode, save_macros, save_profiles, save_theme_mode,
    ThemeMode,
};
use crate::strings::tr;
use crate::ui::detail::{render_detail_screen, DetailEvent, DetailState};
use crate::ui::home::render_home_screen;
use crate::ui::theme::{install_fonts, sync_theme};
use crate::ui::toast::{ToastKind, ToastManager};

pub enum AppScreen {
    Home,
    Detail(DetectedDevice),
}

pub struct NacodexApp {
    pub hid: HidBridge,
    pub devices: Vec<DetectedDevice>,
    pub screen: AppScreen,
    pub detail_state: DetailState,
    pub toasts: ToastManager,
    pub profiles: Vec<MouseProfile>,
    pub profile_index: usize,
    pub macros: Vec<Macro>,
    pub device_version: String,
    pub battery: u8,
    pub charge_flag: u8,
    pub theme_mode: ThemeMode,
    pub quit_flag: Arc<AtomicBool>,
}

impl NacodexApp {
    pub fn new(cc: &eframe::CreationContext<'_>, quit_flag: Arc<AtomicBool>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        install_fonts(&cc.egui_ctx);
        let theme_mode = load_theme_mode();
        sync_theme(&cc.egui_ctx, theme_mode);

        Self {
            hid: HidBridge::spawn(),
            devices: Vec::new(),
            screen: AppScreen::Home,
            detail_state: DetailState::default(),
            toasts: ToastManager::default(),
            profiles: Vec::new(),
            profile_index: 0,
            macros: Vec::new(),
            device_version: "1.0.1".into(),
            battery: 0,
            charge_flag: 0,
            theme_mode,
            quit_flag,
        }
    }

    fn save_active_state(&self) {
        if let AppScreen::Detail(ref dev) = self.screen {
            save_profiles(dev.model.display_name, &self.profiles);
            save_macros(dev.model.display_name, &self.macros);
        }
    }

    fn default_profiles_for(model: &MouseModelSpec) -> Vec<MouseProfile> {
        vec![MouseProfile {
            name: "onboardConfig".into(),
            active: true,
            mouse_keys: default_mouse_keys(model.key_count),
            default_config: MouseConfig::default(),
        }]
    }

    fn compare_versions(a: &str, b: &str) -> i32 {
        let pa: Vec<u32> = a.split('.').filter_map(|s| s.parse().ok()).collect();
        let pb: Vec<u32> = b.split('.').filter_map(|s| s.parse().ok()).collect();
        for i in 0..pa.len().max(pb.len()) {
            let va = *pa.get(i).unwrap_or(&0);
            let vb = *pb.get(i).unwrap_or(&0);
            if va < vb {
                return -1;
            }
            if va > vb {
                return 1;
            }
        }
        0
    }

    fn open_device(&mut self, dev: DetectedDevice) {
        let key = dev.model.display_name;
        self.profiles = load_profiles(key).unwrap_or_else(|| Self::default_profiles_for(dev.model));
        self.profile_index = self
            .profiles
            .iter()
            .position(|p| p.active)
            .unwrap_or(0);
        if let Some(p) = self.profiles.get_mut(self.profile_index) {
            p.active = true;
        }
        self.macros = load_macros(key);
        self.detail_state = DetailState::default();
        self.hid.send(HidCommand::Connect(dev.clone()));
        self.screen = AppScreen::Detail(dev);
    }

    fn process_hid_events(&mut self) {
        while let Ok(evt) = self.hid.evt_rx.try_recv() {
            match evt {
                HidEvent::DevicesUpdated(list) => {
                    self.devices = list;
                }
                HidEvent::Connected {
                    path: _,
                    version,
                    battery,
                    charge_flag,
                    keys,
                    config,
                } => {
                    self.device_version = version;
                    if battery > 0 {
                        self.battery = battery;
                        self.charge_flag = charge_flag;
                    }
                    if let AppScreen::Detail(ref dev) = self.screen {
                        let model = dev.model;
                        if let Some(active) = self.profiles.get_mut(self.profile_index) {
                            if let Some(hw_keys) = keys {
                                let def_keys = default_mouse_keys(model.key_count);
                                let resolved = def_keys
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, dk)| {
                                        if let Some(hk) = hw_keys.get(i) {
                                            if hk.key_type == 0 || hk.key_type == 255 {
                                                dk
                                            } else {
                                                let name = resolve_key_display_name(
                                                    hk.key_type,
                                                    hk.code1,
                                                    hk.code2,
                                                    hk.code3,
                                                    &self.macros,
                                                );
                                                let mut merged = dk;
                                                merged.key_name = name;
                                                merged.key_type = hk.key_type;
                                                merged.code1 = hk.code1;
                                                merged.code2 = hk.code2;
                                                merged.code3 = hk.code3;
                                                merged
                                            }
                                        } else {
                                            dk
                                        }
                                    })
                                    .collect();
                                active.mouse_keys = resolved;
                            }
                            if let Some(hw_cfg) = config {
                                if hw_cfg.dpi1_value > 0 && hw_cfg.dpi1_value < 65000 {
                                    active.default_config = hw_cfg.clone();
                                    self.detail_state.dpi_state.sync_from_config(&hw_cfg);
                                }
                            }
                        }
                        save_profiles(model.display_name, &self.profiles);
                    }
                }
                HidEvent::Disconnected => {
                    if matches!(self.screen, AppScreen::Detail(_)) {
                        self.screen = AppScreen::Home;
                    }
                }
                HidEvent::StatusChanged {
                    dpi_index,
                    report_rate,
                } => {
                    if let Some(active) = self.profiles.get_mut(self.profile_index) {
                        active.default_config.dpi_index = dpi_index;
                        active.default_config.report_rate = report_rate;
                        self.detail_state
                            .dpi_state
                            .sync_from_config(&active.default_config);
                    }
                    if let AppScreen::Detail(ref dev) = self.screen {
                        save_profiles(dev.model.display_name, &self.profiles);
                    }
                }
                HidEvent::BatteryChanged {
                    battery,
                    charge_flag,
                } => {
                    self.battery = battery;
                    self.charge_flag = charge_flag;
                }
                HidEvent::MouseStatusChanged { .. } => {}
                HidEvent::Error(msg) => {
                    self.toasts.push(msg, None, ToastKind::Error);
                }
            }
        }
    }
}

impl eframe::App for NacodexApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_active_state();
        self.hid.shutdown();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.quit_flag.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        // Sync effective theme (handles OS System theme switches live with zero overhead)
        sync_theme(ctx, self.theme_mode);

        self.process_hid_events();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let mut next_screen: Option<AppScreen> = None;

                match &self.screen {
                    AppScreen::Home => {
                        let (selected, theme_changed) =
                            render_home_screen(ui, &self.devices, &mut self.theme_mode);
                        if theme_changed {
                            save_theme_mode(self.theme_mode);
                            sync_theme(ctx, self.theme_mode);
                        }
                        if let Some(dev) = selected {
                            self.open_device(dev);
                        }
                    }
                    AppScreen::Detail(dev) => {
                        let model = dev.model;
                        let connect_mode = dev.connect_mode;
                        let has_macro_type4 =
                            Self::compare_versions(&self.device_version, "2.0.0") >= 0;

                        let ev = render_detail_screen(
                            ui,
                            &mut self.detail_state,
                            model,
                            connect_mode,
                            &self.device_version,
                            self.battery,
                            self.charge_flag,
                            has_macro_type4,
                            &mut self.profiles,
                            self.profile_index,
                            &mut self.macros,
                            &mut self.toasts,
                        );

                        match ev {
                            DetailEvent::NavigateBack => {
                                self.hid.send(HidCommand::Disconnect);
                                next_screen = Some(AppScreen::Home);
                            }
                            DetailEvent::ProfilesChanged => {
                                if !self.profiles.iter().any(|p| p.active)
                                    && !self.profiles.is_empty()
                                {
                                    self.profiles[0].active = true;
                                }
                                self.profile_index =
                                    self.profiles.iter().position(|p| p.active).unwrap_or(0);
                                save_profiles(model.display_name, &self.profiles);
                            }
                            DetailEvent::SwitchProfile(new_idx) => {
                                for (i, p) in self.profiles.iter_mut().enumerate() {
                                    p.active = i == new_idx;
                                }
                                self.profile_index = new_idx;
                                if let Some(p) = self.profiles.get(new_idx) {
                                    self.detail_state
                                        .dpi_state
                                        .sync_from_config(&p.default_config);
                                    self.hid.send(HidCommand::SetMouseKeys {
                                        keys: p.mouse_keys.clone(),
                                        key_count: model.key_count,
                                    });
                                    self.hid.send(HidCommand::SetMouseConfig(
                                        p.default_config.clone(),
                                    ));
                                }
                                save_profiles(model.display_name, &self.profiles);
                            }
                            DetailEvent::KeysUpdated => {
                                if let Some(p) = self.profiles.get(self.profile_index) {
                                    self.hid.send(HidCommand::SetMouseKeys {
                                        keys: p.mouse_keys.clone(),
                                        key_count: model.key_count,
                                    });
                                    save_profiles(model.display_name, &self.profiles);
                                }
                            }
                            DetailEvent::ResetSingleKey(idx) => {
                                let def = default_mouse_keys(model.key_count);
                                if let (Some(p), Some(dk)) =
                                    (self.profiles.get_mut(self.profile_index), def.get(idx))
                                {
                                    if let Some(target) = p.mouse_keys.get_mut(idx) {
                                        *target = dk.clone();
                                    }
                                    self.hid.send(HidCommand::SetMouseKeys {
                                        keys: p.mouse_keys.clone(),
                                        key_count: model.key_count,
                                    });
                                    save_profiles(model.display_name, &self.profiles);
                                }
                            }
                            DetailEvent::ResetAllKeys => {
                                if let Some(p) = self.profiles.get_mut(self.profile_index) {
                                    p.mouse_keys = default_mouse_keys(model.key_count);
                                    self.hid.send(HidCommand::ResetAllMouseKeys);
                                    save_profiles(model.display_name, &self.profiles);
                                }
                            }
                            DetailEvent::ConfigUpdated => {
                                if let Some(p) = self.profiles.get(self.profile_index) {
                                    self.hid.send(HidCommand::SetMouseConfig(
                                        p.default_config.clone(),
                                    ));
                                    save_profiles(model.display_name, &self.profiles);
                                }
                            }
                            DetailEvent::LightModeUpdated(mode) => {
                                if let Some(p) = self.profiles.get_mut(self.profile_index) {
                                    p.default_config.light_mode = mode;
                                    self.hid.send(HidCommand::SetLightMode(mode));
                                    save_profiles(model.display_name, &self.profiles);
                                }
                            }
                            DetailEvent::MacrosUpdated => {
                                save_macros(model.display_name, &self.macros);
                                self.hid.send(HidCommand::SetMacro {
                                    macros: self.macros.clone(),
                                    index: 0,
                                });
                                if let Some(p) = self.profiles.get(self.profile_index) {
                                    self.hid.send(HidCommand::SetMouseKeys {
                                        keys: p.mouse_keys.clone(),
                                        key_count: model.key_count,
                                    });
                                    save_profiles(model.display_name, &self.profiles);
                                }
                            }
                            DetailEvent::MacroDeleted(deleted_idx) => {
                                shift_macro_indices_on_delete(
                                    &mut self.profiles,
                                    model.key_count,
                                    deleted_idx,
                                );
                                save_macros(model.display_name, &self.macros);
                                save_profiles(model.display_name, &self.profiles);
                                self.hid.send(HidCommand::SetMacro {
                                    macros: self.macros.clone(),
                                    index: 0,
                                });
                                if let Some(p) = self.profiles.get(self.profile_index) {
                                    self.hid.send(HidCommand::SetMouseKeys {
                                        keys: p.mouse_keys.clone(),
                                        key_count: model.key_count,
                                    });
                                }
                            }
                            DetailEvent::RestoreFactorySettings => {
                                if let Some(p) = self.profiles.get_mut(self.profile_index) {
                                    p.default_config = MouseConfig::default();
                                    p.mouse_keys = default_mouse_keys(model.key_count);
                                    self.detail_state
                                        .dpi_state
                                        .sync_from_config(&p.default_config);
                                    self.hid.send(HidCommand::SetMouseConfig(
                                        p.default_config.clone(),
                                    ));
                                    self.hid.send(HidCommand::ResetAllMouseKeys);
                                    save_profiles(model.display_name, &self.profiles);
                                    self.toasts.push(
                                        tr("restoreFactorySetting"),
                                        Some(tr("mouseReset").into()),
                                        ToastKind::Success,
                                    );
                                }
                            }
                            DetailEvent::None => {}
                        }
                    }
                }

                if let Some(ns) = next_screen {
                    self.screen = ns;
                }
            });

        self.toasts.render(ctx);
    }
}

pub fn shift_macro_indices_on_delete(
    profiles: &mut [MouseProfile],
    key_count: usize,
    deleted_idx: usize,
) {
    let def = default_mouse_keys(key_count);
    for prof in profiles.iter_mut() {
        for mk in prof.mouse_keys.iter_mut() {
            if mk.key_type == 112 && mk.code1 as usize == deleted_idx {
                if let Some(d) = def.get(mk.key_value) {
                    mk.key_type = d.key_type;
                    mk.key_name = d.key_name.clone();
                    mk.code1 = d.code1;
                    mk.code2 = d.code2;
                    mk.code3 = d.code3;
                }
            } else if mk.key_type == 112 && (mk.code1 as usize) > deleted_idx {
                mk.code1 -= 1;
            }
        }
    }
}
