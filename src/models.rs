use serde::{Deserialize, Serialize};

pub const MAX_PROFILES: usize = 6;
pub const MAX_MACROS: usize = 32;

pub const VENDOR_ID_WIRED: u16 = 43172; // 0xA8A4
pub const VENDOR_ID_24G: u16 = 43173;   // 0xA8A5
pub const USAGE_PAGE_VENDOR: u16 = 65281; // 0xFF01
pub const USAGE_VENDOR: u16 = 16;         // 0x0010

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectMode {
    Wired,
    Wireless24G,
}

impl ConnectMode {
    pub fn label_key(&self) -> &'static str {
        match self {
            ConnectMode::Wired => "wiredConnect",
            ConnectMode::Wireless24G => "2.4GConnect",
        }
    }

    pub fn is_wired(&self) -> bool {
        matches!(self, ConnectMode::Wired)
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MouseModelSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub product_id: u16,
    pub key_count: usize,
    pub has_light_setting: bool,
    pub max_dpi: u32,
    pub slider_marks: &'static [u32],
    pub keys_layout: &'static [KeyLayoutSpec],
}

#[derive(Debug, Clone, Copy)]
pub struct KeyLayoutSpec {
    pub key_left: Option<f32>,
    pub key_right: Option<f32>,
    pub key_top: f32,
    pub line1_left: f32,
    pub line1_top: f32,
    pub line1_width: f32,
    pub line2_left: f32,
    pub line2_top: f32,
    pub line2_width: f32,
    pub line2_rotate_deg: f32,
    pub key_dot_left: f32,
    pub key_dot_top: f32,
}

const LAYOUT_6_KEYS: &[KeyLayoutSpec] = &[
    KeyLayoutSpec {
        key_left: None,
        key_right: Some(295.0),
        key_top: 12.0,
        line1_left: -43.0,
        line1_top: 32.0,
        line1_width: 44.0,
        line2_left: -4.0,
        line2_top: 48.0,
        line2_width: 76.0,
        line2_rotate_deg: 26.0,
        key_dot_left: 68.0,
        key_dot_top: 62.0,
    },
    KeyLayoutSpec {
        key_left: Some(290.0),
        key_right: None,
        key_top: 12.0,
        line1_left: 245.0,
        line1_top: 32.0,
        line1_width: 44.0,
        line2_left: 173.0,
        line2_top: 49.0,
        line2_width: 76.0,
        line2_rotate_deg: -26.0,
        key_dot_left: 173.0,
        key_dot_top: 62.0,
    },
    KeyLayoutSpec {
        key_left: Some(290.0),
        key_right: None,
        key_top: 75.0,
        line1_left: 130.0,
        line1_top: 95.0,
        line1_width: 160.0,
        line2_left: 230.0,
        line2_top: 100.0,
        line2_width: 0.0,
        line2_rotate_deg: 0.0,
        key_dot_left: 125.0,
        key_dot_top: 90.0,
    },
    KeyLayoutSpec {
        key_left: None,
        key_right: Some(294.0),
        key_top: 240.0,
        line1_left: -43.0,
        line1_top: 260.0,
        line1_width: 47.0,
        line2_left: -4.0,
        line2_top: 263.0,
        line2_width: 0.0,
        line2_rotate_deg: 0.0,
        key_dot_left: 2.0,
        key_dot_top: 254.0,
    },
    KeyLayoutSpec {
        key_left: None,
        key_right: Some(294.0),
        key_top: 170.0,
        line1_left: -43.0,
        line1_top: 190.0,
        line1_width: 44.0,
        line2_left: -4.0,
        line2_top: 193.0,
        line2_width: 0.0,
        line2_rotate_deg: 0.0,
        key_dot_left: -3.0,
        key_dot_top: 184.0,
    },
    KeyLayoutSpec {
        key_left: Some(290.0),
        key_right: None,
        key_top: 175.0,
        line1_left: 130.0,
        line1_top: 195.0,
        line1_width: 160.0,
        line2_left: 230.0,
        line2_top: 190.0,
        line2_width: 0.0,
        line2_rotate_deg: 0.0,
        key_dot_left: 125.0,
        key_dot_top: 190.0,
    },
];

const LAYOUT_5_KEYS: &[KeyLayoutSpec] = &[
    LAYOUT_6_KEYS[0],
    LAYOUT_6_KEYS[1],
    LAYOUT_6_KEYS[2],
    LAYOUT_6_KEYS[3],
    LAYOUT_6_KEYS[4],
];

const MARKS_12800: &[u32] = &[
    50, 1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000, 9000, 10000, 11000, 12000, 12800,
];
const MARKS_24000: &[u32] = &[
    50, 2000, 4000, 6000, 8000, 10000, 12000, 14000, 16000, 18000, 20000, 22000, 24000,
];

pub const SUPPORTED_MODELS: &[MouseModelSpec] = &[
    MouseModelSpec {
        id: "NACODEX_NJ07_MC_PRO",
        display_name: "NJ07 MC PRO",
        product_id: 8567,
        key_count: 6,
        has_light_setting: false,
        max_dpi: 24000,
        slider_marks: MARKS_24000,
        keys_layout: LAYOUT_6_KEYS,
    },
    MouseModelSpec {
        id: "NACODEX_NJ08_MC_PRO",
        display_name: "NJ08 MC PRO",
        product_id: 8568,
        key_count: 5,
        has_light_setting: true,
        max_dpi: 24000,
        slider_marks: MARKS_24000,
        keys_layout: LAYOUT_5_KEYS,
    },
    MouseModelSpec {
        id: "NACODEX_NJ07_MC",
        display_name: "NJ07 MC",
        product_id: 8551,
        key_count: 6,
        has_light_setting: false,
        max_dpi: 24000,
        slider_marks: MARKS_24000,
        keys_layout: LAYOUT_6_KEYS,
    },
    MouseModelSpec {
        id: "NACODEX_NJ08_MC",
        display_name: "NJ08 MC",
        product_id: 8552,
        key_count: 5,
        has_light_setting: true,
        max_dpi: 24000,
        slider_marks: MARKS_24000,
        keys_layout: LAYOUT_5_KEYS,
    },
    MouseModelSpec {
        id: "NACODEX_NJ07",
        display_name: "NJ07",
        product_id: 8535,
        key_count: 6,
        has_light_setting: false,
        max_dpi: 12800,
        slider_marks: MARKS_12800,
        keys_layout: LAYOUT_6_KEYS,
    },
    MouseModelSpec {
        id: "NACODEX_NJ08",
        display_name: "NJ08",
        product_id: 8536,
        key_count: 5,
        has_light_setting: true,
        max_dpi: 12800,
        slider_marks: MARKS_12800,
        keys_layout: LAYOUT_5_KEYS,
    },
];

pub fn find_model_by_pid(pid: u16) -> Option<&'static MouseModelSpec> {
    SUPPORTED_MODELS.iter().find(|m| m.product_id == pid)
}

#[allow(dead_code)]
pub fn find_model_by_name(name: &str) -> &'static MouseModelSpec {
    SUPPORTED_MODELS
        .iter()
        .find(|m| name.contains(m.display_name))
        .unwrap_or(&SUPPORTED_MODELS[4])
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MouseKey {
    pub index: usize,
    #[serde(rename = "keyValue")]
    pub key_value: usize,
    #[serde(rename = "keyName")]
    pub key_name: String,
    #[serde(default)]
    pub lang: String,
    #[serde(rename = "type")]
    pub key_type: u8,
    pub code1: u8,
    pub code2: u8,
    pub code3: u8,
}

impl MouseKey {
    pub fn is_default_for(&self, idx: usize) -> bool {
        match idx {
            0 => self.key_type == 32 && self.code1 == 1,
            1 => self.key_type == 32 && self.code1 == 2,
            2 => self.key_type == 32 && self.code1 == 4,
            3 => self.key_type == 32 && self.code1 == 8,
            4 => self.key_type == 32 && self.code1 == 16,
            5 => self.key_type == 33 && self.code1 == 85,
            _ => false,
        }
    }
}

pub fn default_mouse_keys(key_count: usize) -> Vec<MouseKey> {
    let mut keys = vec![
        MouseKey {
            index: 0,
            key_value: 0,
            key_name: "leftButton".into(),
            lang: "102".into(),
            key_type: 32,
            code1: 1,
            code2: 0,
            code3: 0,
        },
        MouseKey {
            index: 1,
            key_value: 1,
            key_name: "rightButton".into(),
            lang: "104".into(),
            key_type: 32,
            code1: 2,
            code2: 0,
            code3: 0,
        },
        MouseKey {
            index: 2,
            key_value: 2,
            key_name: "middleButton".into(),
            lang: "105".into(),
            key_type: 32,
            code1: 4,
            code2: 0,
            code3: 0,
        },
        MouseKey {
            index: 3,
            key_value: 3,
            key_name: "backward".into(),
            lang: "107".into(),
            key_type: 32,
            code1: 8,
            code2: 0,
            code3: 0,
        },
        MouseKey {
            index: 4,
            key_value: 4,
            key_name: "forward".into(),
            lang: "106".into(),
            key_type: 32,
            code1: 16,
            code2: 0,
            code3: 0,
        },
    ];
    if key_count >= 6 {
        keys.push(MouseKey {
            index: 5,
            key_value: 5,
            key_name: "dpi".into(),
            lang: "dpi".into(),
            key_type: 33,
            code1: 85,
            code2: 0,
            code3: 0,
        });
    }
    keys
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MouseConfig {
    pub report_rate: u8,
    pub dpi_index: u8,
    pub dpi_flag: u8,
    pub dpi_count: u8,
    pub dpi1_value: u32,
    pub dpi2_value: u32,
    pub dpi3_value: u32,
    pub dpi4_value: u32,
    pub dpi5_value: u32,
    pub dpi6_value: u32,
    pub scroll_flag: u8,
    pub lod_value: u8,
    pub sensor_flag: u8,
    pub key_respond: u8,
    pub sleep_light: u8,
    pub highspeed_mode: u8,
    #[serde(default = "default_one")]
    pub wakeup_flag: u8,
    #[serde(default)]
    pub move_light_flag: u8,
    #[serde(default)]
    pub light_mode: u8,
}

fn default_one() -> u8 {
    1
}

impl Default for MouseConfig {
    fn default() -> Self {
        Self {
            report_rate: 3,
            dpi_index: 1,
            dpi_flag: 6,
            dpi_count: 6,
            dpi1_value: 400,
            dpi2_value: 800,
            dpi3_value: 1200,
            dpi4_value: 1600,
            dpi5_value: 2400,
            dpi6_value: 3200,
            scroll_flag: 0,
            lod_value: 1,
            sensor_flag: 0,
            key_respond: 8,
            sleep_light: 5,
            highspeed_mode: 0,
            wakeup_flag: 1,
            move_light_flag: 0,
            light_mode: 0,
        }
    }
}

impl MouseConfig {
    pub fn dpi_values(&self) -> [u32; 6] {
        [
            self.dpi1_value,
            self.dpi2_value,
            self.dpi3_value,
            self.dpi4_value,
            self.dpi5_value,
            self.dpi6_value,
        ]
    }

    pub fn set_dpi_values(&mut self, values: [u32; 6]) {
        self.dpi1_value = values[0];
        self.dpi2_value = values[1];
        self.dpi3_value = values[2];
        self.dpi4_value = values[3];
        self.dpi5_value = values[4];
        self.dpi6_value = values[5];
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouseProfile {
    pub name: String,
    pub active: bool,
    #[serde(rename = "mouseKeys")]
    pub mouse_keys: Vec<MouseKey>,
    #[serde(rename = "defaultConfig")]
    pub default_config: MouseConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedProfileFile {
    #[serde(rename = "deviceModel")]
    pub device_model: String,
    #[serde(rename = "profileData")]
    pub profile_data: MouseProfile,
}

#[derive(Debug, Clone)]
pub struct DpiGroupSpec {
    pub default_value: u32,
    #[allow(dead_code)]
    pub color_rgb: [u8; 3],
}

pub const DEFAULT_DPI_GROUPS: &[DpiGroupSpec] = &[
    DpiGroupSpec { default_value: 400,  color_rgb: [0xff, 0x00, 0x00] },
    DpiGroupSpec { default_value: 800,  color_rgb: [0x00, 0xff, 0x00] },
    DpiGroupSpec { default_value: 1200, color_rgb: [0x00, 0x00, 0xff] },
    DpiGroupSpec { default_value: 1600, color_rgb: [0x00, 0xff, 0xff] },
    DpiGroupSpec { default_value: 2400, color_rgb: [0xff, 0xff, 0x00] },
    DpiGroupSpec { default_value: 3200, color_rgb: [0x80, 0x00, 0x80] },
];

pub const LIGHT_MODES: &[(u8, &str)] = &[
    (0, "wave"),
    (1, "neonLight"),
    (2, "touringFlash"),
    (3, "yoyoBall"),
    (4, "unidirectionalFlashing"),
    (5, "circularBreathing"),
    (6, "turnOffTheLight"),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MacroAction {
    pub id: String,
    /// 1 = keyboard, 2 = delay, 3 = mouse button
    #[serde(rename = "type")]
    pub action_type: u8,
    #[serde(default, rename = "webCode")]
    pub web_code: String,
    #[serde(default)]
    pub action: String, // "keydown" | "keyup" | "mousedown" | "mouseup" | "time" | ""
    #[serde(default)]
    pub delay: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Macro {
    pub name: String,
    /// 2 = Hold down to loop, 4 = Loop same key, 3 = Loop other key, 0 = Repeatedly loop / once, -1 = unset
    #[serde(rename = "type")]
    pub macro_type: i32,
    pub actions: Vec<MacroAction>,
    #[serde(default)]
    pub cycle: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct KeyCodeEntry {
    pub name: &'static str,
    pub desc: &'static str,
    pub key_type: u8,
    pub code1: u8,
    pub code2: u8,
    pub code3: u8,
}

#[derive(Debug, Clone)]
pub struct KeyCategory {
    pub name: &'static str,
    pub items: &'static [KeyCodeEntry],
}

pub const SYSTEM_CATEGORIES: &[KeyCategory] = &[
    KeyCategory {
        name: "mouse",
        items: &[
            KeyCodeEntry { name: "leftButton", desc: "", key_type: 32, code1: 1, code2: 0, code3: 0 },
            KeyCodeEntry { name: "rightButton", desc: "", key_type: 32, code1: 2, code2: 0, code3: 0 },
            KeyCodeEntry { name: "middleButton", desc: "", key_type: 32, code1: 4, code2: 0, code3: 0 },
            KeyCodeEntry { name: "forward", desc: "", key_type: 32, code1: 16, code2: 0, code3: 0 },
            KeyCodeEntry { name: "backward", desc: "", key_type: 32, code1: 8, code2: 0, code3: 0 },
            KeyCodeEntry { name: "scrollUp", desc: "", key_type: 33, code1: 56, code2: 1, code3: 0 },
            KeyCodeEntry { name: "scrollDown", desc: "", key_type: 33, code1: 56, code2: 255, code3: 0 },
            KeyCodeEntry { name: "DPI", desc: "", key_type: 33, code1: 85, code2: 0, code3: 0 },
        ],
    },
    KeyCategory {
        name: "edit",
        items: &[
            KeyCodeEntry { name: "cut", desc: "", key_type: 16, code1: 1, code2: 27, code3: 0 },
            KeyCodeEntry { name: "copy", desc: "", key_type: 16, code1: 1, code2: 6, code3: 0 },
            KeyCodeEntry { name: "paste", desc: "", key_type: 16, code1: 1, code2: 25, code3: 0 },
        ],
    },
    KeyCategory {
        name: "multimedia",
        items: &[
            KeyCodeEntry { name: "playPause", desc: "", key_type: 48, code1: 205, code2: 0, code3: 0 },
            KeyCodeEntry { name: "mute", desc: "", key_type: 48, code1: 226, code2: 0, code3: 0 },
            KeyCodeEntry { name: "stopPlaying", desc: "", key_type: 48, code1: 183, code2: 0, code3: 0 },
            KeyCodeEntry { name: "previousTrack", desc: "", key_type: 48, code1: 182, code2: 0, code3: 0 },
            KeyCodeEntry { name: "nextTrack", desc: "", key_type: 48, code1: 181, code2: 0, code3: 0 },
            KeyCodeEntry { name: "volumeUp", desc: "", key_type: 48, code1: 233, code2: 0, code3: 0 },
            KeyCodeEntry { name: "volumeDown", desc: "", key_type: 48, code1: 234, code2: 0, code3: 0 },
            KeyCodeEntry { name: "multimedia", desc: "", key_type: 48, code1: 131, code2: 1, code3: 0 },
        ],
    },
    KeyCategory {
        name: "system",
        items: &[
            KeyCodeEntry { name: "screenBrightnessUp", desc: "", key_type: 48, code1: 111, code2: 0, code3: 0 },
            KeyCodeEntry { name: "screenBrightnessDown", desc: "", key_type: 48, code1: 112, code2: 0, code3: 0 },
            KeyCodeEntry { name: "browserHomePage", desc: "", key_type: 48, code1: 35, code2: 2, code3: 0 },
            KeyCodeEntry { name: "browserRefresh", desc: "", key_type: 48, code1: 39, code2: 2, code3: 0 },
            KeyCodeEntry { name: "browserStop", desc: "", key_type: 48, code1: 38, code2: 2, code3: 0 },
            KeyCodeEntry { name: "browserForward", desc: "", key_type: 48, code1: 37, code2: 2, code3: 0 },
            KeyCodeEntry { name: "browserBackward", desc: "", key_type: 48, code1: 36, code2: 2, code3: 0 },
            KeyCodeEntry { name: "browserFavorite", desc: "", key_type: 48, code1: 42, code2: 2, code3: 0 },
            KeyCodeEntry { name: "browserSearch", desc: "", key_type: 48, code1: 33, code2: 2, code3: 0 },
            KeyCodeEntry { name: "calculator", desc: "", key_type: 48, code1: 146, code2: 1, code3: 0 },
            KeyCodeEntry { name: "myComputer", desc: "", key_type: 48, code1: 148, code2: 1, code3: 0 },
            KeyCodeEntry { name: "mailbox", desc: "", key_type: 48, code1: 138, code2: 1, code3: 0 },
        ],
    },
];

pub const KEYBOARD_CATEGORIES: &[KeyCategory] = &[KeyCategory {
    name: "keyboard",
    items: &[
        KeyCodeEntry { name: "-", desc: "", key_type: 16, code1: 0, code2: 45, code3: 0 },
        KeyCodeEntry { name: ",", desc: "", key_type: 16, code1: 0, code2: 54, code3: 0 },
        KeyCodeEntry { name: ";", desc: "", key_type: 16, code1: 0, code2: 51, code3: 0 },
        KeyCodeEntry { name: ".", desc: "", key_type: 16, code1: 0, code2: 55, code3: 0 },
        KeyCodeEntry { name: "'", desc: "", key_type: 16, code1: 0, code2: 52, code3: 0 },
        KeyCodeEntry { name: "[", desc: "", key_type: 16, code1: 0, code2: 47, code3: 0 },
        KeyCodeEntry { name: "]", desc: "", key_type: 16, code1: 0, code2: 48, code3: 0 },
        KeyCodeEntry { name: "\\", desc: "", key_type: 16, code1: 0, code2: 49, code3: 0 },
        KeyCodeEntry { name: "/", desc: "", key_type: 16, code1: 0, code2: 56, code3: 0 },
        KeyCodeEntry { name: "`", desc: "", key_type: 16, code1: 0, code2: 53, code3: 0 },
        KeyCodeEntry { name: "=", desc: "", key_type: 16, code1: 0, code2: 46, code3: 0 },
        KeyCodeEntry { name: "0", desc: "", key_type: 16, code1: 0, code2: 39, code3: 0 },
        KeyCodeEntry { name: "1", desc: "", key_type: 16, code1: 0, code2: 30, code3: 0 },
        KeyCodeEntry { name: "2", desc: "", key_type: 16, code1: 0, code2: 31, code3: 0 },
        KeyCodeEntry { name: "3", desc: "", key_type: 16, code1: 0, code2: 32, code3: 0 },
        KeyCodeEntry { name: "4", desc: "", key_type: 16, code1: 0, code2: 33, code3: 0 },
        KeyCodeEntry { name: "5", desc: "", key_type: 16, code1: 0, code2: 34, code3: 0 },
        KeyCodeEntry { name: "6", desc: "", key_type: 16, code1: 0, code2: 35, code3: 0 },
        KeyCodeEntry { name: "7", desc: "", key_type: 16, code1: 0, code2: 36, code3: 0 },
        KeyCodeEntry { name: "8", desc: "", key_type: 16, code1: 0, code2: 37, code3: 0 },
        KeyCodeEntry { name: "9", desc: "", key_type: 16, code1: 0, code2: 38, code3: 0 },
        KeyCodeEntry { name: "A", desc: "", key_type: 16, code1: 0, code2: 4, code3: 0 },
        KeyCodeEntry { name: "B", desc: "", key_type: 16, code1: 0, code2: 5, code3: 0 },
        KeyCodeEntry { name: "C", desc: "", key_type: 16, code1: 0, code2: 6, code3: 0 },
        KeyCodeEntry { name: "D", desc: "", key_type: 16, code1: 0, code2: 7, code3: 0 },
        KeyCodeEntry { name: "E", desc: "", key_type: 16, code1: 0, code2: 8, code3: 0 },
        KeyCodeEntry { name: "F", desc: "", key_type: 16, code1: 0, code2: 9, code3: 0 },
        KeyCodeEntry { name: "G", desc: "", key_type: 16, code1: 0, code2: 10, code3: 0 },
        KeyCodeEntry { name: "H", desc: "", key_type: 16, code1: 0, code2: 11, code3: 0 },
        KeyCodeEntry { name: "I", desc: "", key_type: 16, code1: 0, code2: 12, code3: 0 },
        KeyCodeEntry { name: "J", desc: "", key_type: 16, code1: 0, code2: 13, code3: 0 },
        KeyCodeEntry { name: "K", desc: "", key_type: 16, code1: 0, code2: 14, code3: 0 },
        KeyCodeEntry { name: "L", desc: "", key_type: 16, code1: 0, code2: 15, code3: 0 },
        KeyCodeEntry { name: "M", desc: "", key_type: 16, code1: 0, code2: 16, code3: 0 },
        KeyCodeEntry { name: "N", desc: "", key_type: 16, code1: 0, code2: 17, code3: 0 },
        KeyCodeEntry { name: "O", desc: "", key_type: 16, code1: 0, code2: 18, code3: 0 },
        KeyCodeEntry { name: "P", desc: "", key_type: 16, code1: 0, code2: 19, code3: 0 },
        KeyCodeEntry { name: "Q", desc: "", key_type: 16, code1: 0, code2: 20, code3: 0 },
        KeyCodeEntry { name: "R", desc: "", key_type: 16, code1: 0, code2: 21, code3: 0 },
        KeyCodeEntry { name: "S", desc: "", key_type: 16, code1: 0, code2: 22, code3: 0 },
        KeyCodeEntry { name: "T", desc: "", key_type: 16, code1: 0, code2: 23, code3: 0 },
        KeyCodeEntry { name: "U", desc: "", key_type: 16, code1: 0, code2: 24, code3: 0 },
        KeyCodeEntry { name: "V", desc: "", key_type: 16, code1: 0, code2: 25, code3: 0 },
        KeyCodeEntry { name: "W", desc: "", key_type: 16, code1: 0, code2: 26, code3: 0 },
        KeyCodeEntry { name: "X", desc: "", key_type: 16, code1: 0, code2: 27, code3: 0 },
        KeyCodeEntry { name: "Y", desc: "", key_type: 16, code1: 0, code2: 28, code3: 0 },
        KeyCodeEntry { name: "Z", desc: "", key_type: 16, code1: 0, code2: 29, code3: 0 },
        KeyCodeEntry { name: "Backspace", desc: "", key_type: 16, code1: 0, code2: 42, code3: 0 },
        KeyCodeEntry { name: "Caps Lock", desc: "", key_type: 16, code1: 0, code2: 57, code3: 0 },
        KeyCodeEntry { name: "Delete", desc: "", key_type: 16, code1: 0, code2: 76, code3: 0 },
        KeyCodeEntry { name: "Down", desc: "", key_type: 16, code1: 0, code2: 81, code3: 0 },
        KeyCodeEntry { name: "End", desc: "", key_type: 16, code1: 0, code2: 77, code3: 0 },
        KeyCodeEntry { name: "Enter", desc: "", key_type: 16, code1: 0, code2: 40, code3: 0 },
        KeyCodeEntry { name: "Esc", desc: "", key_type: 16, code1: 0, code2: 41, code3: 0 },
        KeyCodeEntry { name: "F1", desc: "", key_type: 16, code1: 0, code2: 58, code3: 0 },
        KeyCodeEntry { name: "F2", desc: "", key_type: 16, code1: 0, code2: 59, code3: 0 },
        KeyCodeEntry { name: "F3", desc: "", key_type: 16, code1: 0, code2: 60, code3: 0 },
        KeyCodeEntry { name: "F4", desc: "", key_type: 16, code1: 0, code2: 61, code3: 0 },
        KeyCodeEntry { name: "F5", desc: "", key_type: 16, code1: 0, code2: 62, code3: 0 },
        KeyCodeEntry { name: "F6", desc: "", key_type: 16, code1: 0, code2: 63, code3: 0 },
        KeyCodeEntry { name: "F7", desc: "", key_type: 16, code1: 0, code2: 64, code3: 0 },
        KeyCodeEntry { name: "F8", desc: "", key_type: 16, code1: 0, code2: 65, code3: 0 },
        KeyCodeEntry { name: "F9", desc: "", key_type: 16, code1: 0, code2: 66, code3: 0 },
        KeyCodeEntry { name: "F10", desc: "", key_type: 16, code1: 0, code2: 67, code3: 0 },
        KeyCodeEntry { name: "F11", desc: "", key_type: 16, code1: 0, code2: 68, code3: 0 },
        KeyCodeEntry { name: "F12", desc: "", key_type: 16, code1: 0, code2: 69, code3: 0 },
        KeyCodeEntry { name: "Home", desc: "", key_type: 16, code1: 0, code2: 74, code3: 0 },
        KeyCodeEntry { name: "Insert", desc: "", key_type: 16, code1: 0, code2: 73, code3: 0 },
        KeyCodeEntry { name: "Left", desc: "", key_type: 16, code1: 0, code2: 80, code3: 0 },
        KeyCodeEntry { name: "Num -", desc: "", key_type: 16, code1: 0, code2: 86, code3: 0 },
        KeyCodeEntry { name: "Num *", desc: "", key_type: 16, code1: 0, code2: 85, code3: 0 },
        KeyCodeEntry { name: "Num /", desc: "", key_type: 16, code1: 0, code2: 84, code3: 0 },
        KeyCodeEntry { name: "Num +", desc: "", key_type: 16, code1: 0, code2: 87, code3: 0 },
        KeyCodeEntry { name: "Num 0", desc: "", key_type: 16, code1: 0, code2: 98, code3: 0 },
        KeyCodeEntry { name: "Num 1", desc: "", key_type: 16, code1: 0, code2: 89, code3: 0 },
        KeyCodeEntry { name: "Num 2", desc: "", key_type: 16, code1: 0, code2: 90, code3: 0 },
        KeyCodeEntry { name: "Num 3", desc: "", key_type: 16, code1: 0, code2: 91, code3: 0 },
        KeyCodeEntry { name: "Num 4", desc: "", key_type: 16, code1: 0, code2: 92, code3: 0 },
        KeyCodeEntry { name: "Num 5", desc: "", key_type: 16, code1: 0, code2: 93, code3: 0 },
        KeyCodeEntry { name: "Num 6", desc: "", key_type: 16, code1: 0, code2: 94, code3: 0 },
        KeyCodeEntry { name: "Num 7", desc: "", key_type: 16, code1: 0, code2: 95, code3: 0 },
        KeyCodeEntry { name: "Num 8", desc: "", key_type: 16, code1: 0, code2: 96, code3: 0 },
        KeyCodeEntry { name: "Num 9", desc: "", key_type: 16, code1: 0, code2: 97, code3: 0 },
        KeyCodeEntry { name: "Num Del", desc: "", key_type: 16, code1: 0, code2: 99, code3: 0 },
        KeyCodeEntry { name: "Num Enter", desc: "", key_type: 16, code1: 0, code2: 88, code3: 0 },
        KeyCodeEntry { name: "Num Lock", desc: "", key_type: 16, code1: 0, code2: 83, code3: 0 },
        KeyCodeEntry { name: "Page Down", desc: "", key_type: 16, code1: 0, code2: 78, code3: 0 },
        KeyCodeEntry { name: "Page Up", desc: "", key_type: 16, code1: 0, code2: 75, code3: 0 },
        KeyCodeEntry { name: "Pause", desc: "", key_type: 16, code1: 0, code2: 72, code3: 0 },
        KeyCodeEntry { name: "Right", desc: "", key_type: 16, code1: 0, code2: 79, code3: 0 },
        KeyCodeEntry { name: "Left Windows", desc: "", key_type: 16, code1: 0, code2: 227, code3: 0 },
        KeyCodeEntry { name: "Right Windows", desc: "", key_type: 16, code1: 0, code2: 231, code3: 0 },
        KeyCodeEntry { name: "Left Alt", desc: "", key_type: 16, code1: 0, code2: 226, code3: 0 },
        KeyCodeEntry { name: "Right Alt", desc: "", key_type: 16, code1: 0, code2: 230, code3: 0 },
        KeyCodeEntry { name: "Left Ctrl", desc: "", key_type: 16, code1: 0, code2: 224, code3: 0 },
        KeyCodeEntry { name: "Right Ctrl", desc: "", key_type: 16, code1: 0, code2: 228, code3: 0 },
        KeyCodeEntry { name: "Left Shift", desc: "", key_type: 16, code1: 0, code2: 225, code3: 0 },
        KeyCodeEntry { name: "Right Shift", desc: "", key_type: 16, code1: 0, code2: 229, code3: 0 },
        KeyCodeEntry { name: "Scroll Lock", desc: "", key_type: 16, code1: 0, code2: 71, code3: 0 },
        KeyCodeEntry { name: "Space", desc: "", key_type: 16, code1: 0, code2: 44, code3: 0 },
        KeyCodeEntry { name: "Tab", desc: "", key_type: 16, code1: 0, code2: 43, code3: 0 },
        KeyCodeEntry { name: "Up", desc: "", key_type: 16, code1: 0, code2: 82, code3: 0 },
    ],
}];

pub const ORDER_CATEGORIES: &[KeyCategory] = &[
    KeyCategory {
        name: "edit",
        items: &[
            KeyCodeEntry { name: "Ctrl + -", desc: "zoomOut", key_type: 16, code1: 1, code2: 45, code3: 0 },
            KeyCodeEntry { name: "Ctrl + Y", desc: "restore", key_type: 16, code1: 1, code2: 28, code3: 0 },
            KeyCodeEntry { name: "Ctrl + =", desc: "zoomIn", key_type: 16, code1: 1, code2: 46, code3: 0 },
            KeyCodeEntry { name: "Ctrl + 0", desc: "resetting", key_type: 16, code1: 1, code2: 39, code3: 0 },
            KeyCodeEntry { name: "Ctrl + C", desc: "copy", key_type: 16, code1: 1, code2: 6, code3: 0 },
            KeyCodeEntry { name: "Ctrl + A", desc: "selectAll", key_type: 16, code1: 1, code2: 4, code3: 0 },
            KeyCodeEntry { name: "Ctrl + N", desc: "new", key_type: 16, code1: 1, code2: 17, code3: 0 },
            KeyCodeEntry { name: "Ctrl + X", desc: "cut", key_type: 16, code1: 1, code2: 27, code3: 0 },
            KeyCodeEntry { name: "Ctrl + S", desc: "save", key_type: 16, code1: 1, code2: 22, code3: 0 },
            KeyCodeEntry { name: "Ctrl + V", desc: "paste", key_type: 16, code1: 1, code2: 25, code3: 0 },
            KeyCodeEntry { name: "Ctrl + Z", desc: "undo", key_type: 16, code1: 1, code2: 29, code3: 0 },
            KeyCodeEntry { name: "Ctrl + O", desc: "open", key_type: 16, code1: 1, code2: 18, code3: 0 },
            KeyCodeEntry { name: "Ctrl + T", desc: "newItem", key_type: 16, code1: 1, code2: 23, code3: 0 },
            KeyCodeEntry { name: "Ctrl + W", desc: "closeItem", key_type: 16, code1: 1, code2: 26, code3: 0 },
        ],
    },
    KeyCategory {
        name: "navigation",
        items: &[
            KeyCodeEntry { name: "Alt + Left", desc: "retreat", key_type: 16, code1: 4, code2: 80, code3: 0 },
            KeyCodeEntry { name: "Alt + Right", desc: "forwardLead", key_type: 16, code1: 4, code2: 79, code3: 0 },
        ],
    },
    KeyCategory {
        name: "Windows",
        items: &[
            KeyCodeEntry { name: "LWindows + tab", desc: "taskbar", key_type: 16, code1: 8, code2: 43, code3: 0 },
            KeyCodeEntry { name: "LWindows + D", desc: "hideShowDesktop", key_type: 16, code1: 8, code2: 7, code3: 0 },
            KeyCodeEntry { name: "LWindows + Ctrl + Enter", desc: "openNarrator", key_type: 16, code1: 9, code2: 40, code3: 0 },
            KeyCodeEntry { name: "LWindows + T", desc: "cycleTaskbarApps", key_type: 16, code1: 8, code2: 23, code3: 0 },
            KeyCodeEntry { name: "LWindows + A", desc: "actionCenter", key_type: 16, code1: 8, code2: 4, code3: 0 },
            KeyCodeEntry { name: "LWindows + E", desc: "fileExplorer", key_type: 16, code1: 8, code2: 8, code3: 0 },
            KeyCodeEntry { name: "LWindows + I", desc: "windowsSettingsCenter", key_type: 16, code1: 8, code2: 12, code3: 0 },
            KeyCodeEntry { name: "LWindows + L", desc: "lockScreen", key_type: 16, code1: 8, code2: 15, code3: 0 },
            KeyCodeEntry { name: "LWindows + K", desc: "projectToOtherDevices", key_type: 16, code1: 8, code2: 14, code3: 0 },
            KeyCodeEntry { name: "LWindows + B", desc: "jumpToTray", key_type: 16, code1: 8, code2: 5, code3: 0 },
            KeyCodeEntry { name: "LWindows + G", desc: "launchXboxGameBar", key_type: 16, code1: 8, code2: 10, code3: 0 },
            KeyCodeEntry { name: "LWindows + R", desc: "run", key_type: 16, code1: 8, code2: 21, code3: 0 },
            KeyCodeEntry { name: "LWindows + S", desc: "search", key_type: 16, code1: 8, code2: 22, code3: 0 },
            KeyCodeEntry { name: "LWindows + U", desc: "displaySettings", key_type: 16, code1: 8, code2: 24, code3: 0 },
            KeyCodeEntry { name: "LWindows + X", desc: "easyMenu", key_type: 16, code1: 8, code2: 27, code3: 0 },
            KeyCodeEntry { name: "LWindows + .", desc: "emojiPanel", key_type: 16, code1: 8, code2: 55, code3: 0 },
            KeyCodeEntry { name: "LWindows + =", desc: "magnifier", key_type: 16, code1: 8, code2: 46, code3: 0 },
        ],
    },
    KeyCategory {
        name: "efficiency",
        items: &[
            KeyCodeEntry { name: "Ctrl + Shift + Esc", desc: "taskManager", key_type: 16, code1: 3, code2: 41, code3: 0 },
            KeyCodeEntry { name: "Ctrl + Esc", desc: "startMenu", key_type: 16, code1: 1, code2: 41, code3: 0 },
            KeyCodeEntry { name: "Alt + Tab", desc: "appSwitcher", key_type: 16, code1: 4, code2: 43, code3: 0 },
            KeyCodeEntry { name: "Alt + F4", desc: "endApp", key_type: 16, code1: 4, code2: 61, code3: 0 },
            KeyCodeEntry { name: "Alt + Esc", desc: "switchToNextApp", key_type: 16, code1: 4, code2: 41, code3: 0 },
        ],
    },
    KeyCategory {
        name: "other",
        items: &[KeyCodeEntry { name: "forbidden", desc: "", key_type: 32, code1: 0, code2: 0, code3: 0 }],
    },
    KeyCategory {
        name: "dpi",
        items: &[
            KeyCodeEntry { name: "DPI +", desc: "", key_type: 240, code1: 1, code2: 1, code3: 0 },
            KeyCodeEntry { name: "DPI -", desc: "", key_type: 240, code1: 1, code2: 2, code3: 0 },
            KeyCodeEntry { name: "dpiSwitch", desc: "", key_type: 240, code1: 1, code2: 3, code3: 0 },
        ],
    },
];

pub fn resolve_key_display_name(
    key_type: u8,
    code1: u8,
    code2: u8,
    code3: u8,
    macros: &[Macro],
) -> String {
    if key_type == 112 {
        if let Some(m) = macros.get(code1 as usize) {
            return m.name.clone();
        }
        return format!("{}{}", crate::strings::tr("530"), code1 + 1);
    }

    for cat in SYSTEM_CATEGORIES {
        if let Some(found) = cat
            .items
            .iter()
            .find(|k| k.key_type == key_type && k.code1 == code1 && k.code2 == code2 && k.code3 == code3)
        {
            return crate::strings::tr(found.name).to_string();
        }
    }

    for cat in ORDER_CATEGORIES {
        if let Some(found) = cat
            .items
            .iter()
            .find(|k| k.key_type == key_type && k.code1 == code1 && k.code2 == code2 && k.code3 == code3)
        {
            return crate::strings::tr(found.name).to_string();
        }
    }

    for cat in KEYBOARD_CATEGORIES {
        if let Some(found) = cat
            .items
            .iter()
            .find(|k| k.key_type == key_type && k.code1 == code1 && k.code2 == code2 && k.code3 == code3)
        {
            return found.name.to_string();
        }
    }

    if key_type == 16 {
        let mut parts: Vec<&str> = Vec::new();
        if (code1 & 1) != 0 || ((code1 >> 4) & 1) != 0 {
            parts.push("CTRL");
        }
        if ((code1 >> 3) & 1) != 0 || ((code1 >> 7) & 1) != 0 {
            parts.push("WIN");
        }
        if ((code1 >> 2) & 1) != 0 || ((code1 >> 6) & 1) != 0 {
            parts.push("ALT");
        }
        if ((code1 >> 1) & 1) != 0 || ((code1 >> 5) & 1) != 0 {
            parts.push("SHIFT");
        }
        if let Some(found) = KEYBOARD_CATEGORIES[0].items.iter().find(|k| k.code2 == code2) {
            parts.push(found.name);
        }
        return parts.join("+");
    }

    String::new()
}

pub fn web_code_to_hid(web_code: &str) -> u8 {
    match web_code {
        "KeyA" => 4,  "KeyB" => 5,  "KeyC" => 6,  "KeyD" => 7,
        "KeyE" => 8,  "KeyF" => 9,  "KeyG" => 10, "KeyH" => 11,
        "KeyI" => 12, "KeyJ" => 13, "KeyK" => 14, "KeyL" => 15,
        "KeyM" => 16, "KeyN" => 17, "KeyO" => 18, "KeyP" => 19,
        "KeyQ" => 20, "KeyR" => 21, "KeyS" => 22, "KeyT" => 23,
        "KeyU" => 24, "KeyV" => 25, "KeyW" => 26, "KeyX" => 27,
        "KeyY" => 28, "KeyZ" => 29,
        "Digit1" => 30, "Digit2" => 31, "Digit3" => 32, "Digit4" => 33,
        "Digit5" => 34, "Digit6" => 35, "Digit7" => 36, "Digit8" => 37,
        "Digit9" => 38, "Digit0" => 39,
        "Enter" => 40, "Escape" => 41, "Backspace" => 42, "Tab" => 43,
        "Space" => 44, "Minus" => 45, "Equal" => 46, "BracketLeft" => 47,
        "BracketRight" => 48, "Backslash" => 49, "Semicolon" => 51, "Quote" => 52,
        "Backquote" => 53, "Comma" => 54, "Period" => 55, "Slash" => 56,
        "CapsLock" => 57,
        "F1" => 58, "F2" => 59, "F3" => 60, "F4" => 61,
        "F5" => 62, "F6" => 63, "F7" => 64, "F8" => 65,
        "F9" => 66, "F10" => 67, "F11" => 68, "F12" => 69,
        "F13" => 104, "F14" => 105, "F15" => 106, "F16" => 107,
        "F17" => 108, "F18" => 109, "F19" => 110, "F20" => 111,
        "F21" => 112, "F22" => 113, "F23" => 114, "F24" => 115,
        "PrintScreen" => 70, "ScrollLock" => 71, "Pause" => 72,
        "Insert" => 73, "Home" => 74, "PageUp" => 75, "Delete" => 76,
        "End" => 77, "PageDown" => 78, "ArrowRight" => 79, "ArrowLeft" => 80,
        "ArrowDown" => 81, "ArrowUp" => 82,
        "NumLock" => 83, "NumpadDivide" => 84, "NumpadMultiply" => 85,
        "NumpadSubtract" => 86, "NumpadAdd" => 87, "NumpadEnter" => 88,
        "Numpad1" => 89, "Numpad2" => 90, "Numpad3" => 91, "Numpad4" => 92,
        "Numpad5" => 93, "Numpad6" => 94, "Numpad7" => 95, "Numpad8" => 96,
        "Numpad9" => 97, "Numpad0" => 98, "NumpadDecimal" => 99,
        "ContextMenu" => 101, "NumpadEqual" => 103, "Help" => 117,
        "AudioVolumeMute" => 168, "AudioVolumeUp" => 169, "AudioVolumeDown" => 170,
        "ControlLeft" => 224, "ShiftLeft" => 225, "AltLeft" => 226, "MetaLeft" => 227,
        "ControlRight" => 228, "ShiftRight" => 229, "AltRight" => 230, "MetaRight" => 231,
        _ => 0,
    }
}

pub fn web_code_label(web_code: &str) -> &str {
    match web_code {
        "KeyA" => "A", "KeyB" => "B", "KeyC" => "C", "KeyD" => "D",
        "KeyE" => "E", "KeyF" => "F", "KeyG" => "G", "KeyH" => "H",
        "KeyI" => "I", "KeyJ" => "J", "KeyK" => "K", "KeyL" => "L",
        "KeyM" => "M", "KeyN" => "N", "KeyO" => "O", "KeyP" => "P",
        "KeyQ" => "Q", "KeyR" => "R", "KeyS" => "S", "KeyT" => "T",
        "KeyU" => "U", "KeyV" => "V", "KeyW" => "W", "KeyX" => "X",
        "KeyY" => "Y", "KeyZ" => "Z",
        "Digit1" => "1 !", "Digit2" => "2 @", "Digit3" => "3 #", "Digit4" => "4 $",
        "Digit5" => "5 %", "Digit6" => "6 ^", "Digit7" => "7 &", "Digit8" => "8 *",
        "Digit9" => "9 (", "Digit0" => "0 )",
        "Enter" => "ENTER", "Escape" => "ESC", "Backspace" => "BACKSPACE", "Tab" => "TAB",
        "Space" => "SPACE", "Minus" => "- _", "Equal" => "= +", "BracketLeft" => "[ {",
        "BracketRight" => "] }", "Backslash" => "\\ |", "Semicolon" => "; :", "Quote" => "' \"",
        "Backquote" => "`", "Comma" => ", <", "Period" => ". >", "Slash" => "/ ?",
        "CapsLock" => "CAPS",
        "F1" => "F1", "F2" => "F2", "F3" => "F3", "F4" => "F4",
        "F5" => "F5", "F6" => "F6", "F7" => "F7", "F8" => "F8",
        "F9" => "F9", "F10" => "F10", "F11" => "F11", "F12" => "F12",
        "F13" => "F13",
        "PrintScreen" => "PR", "ScrollLock" => "SC", "Pause" => "PS",
        "Insert" => "INS", "Home" => "HOME", "PageUp" => "PGUP", "Delete" => "DEL",
        "End" => "END", "PageDown" => "PGDN",
        "ArrowRight" => "→", "ArrowLeft" => "←", "ArrowDown" => "↓", "ArrowUp" => "↑",
        "NumLock" => "N.Lck", "NumpadDivide" => "÷", "NumpadMultiply" => "×",
        "NumpadSubtract" => "-", "NumpadAdd" => "+", "NumpadEnter" => "N.Ent",
        "NumpadDecimal" => ".", "NumpadEqual" => "=",
        "Numpad1" => "Num 1", "Numpad2" => "Num 2", "Numpad3" => "Num 3",
        "Numpad4" => "Num 4", "Numpad5" => "Num 5", "Numpad6" => "Num 6",
        "Numpad7" => "Num 7", "Numpad8" => "Num 8", "Numpad9" => "Num 9",
        "Numpad0" => "Num 0",
        "ContextMenu" => "MENU", "Help" => "Help",
        "AltLeft" | "AltRight" => "ALT",
        "ControlLeft" | "ControlRight" => "CTRL",
        "MetaLeft" | "MetaRight" => "WIN",
        "ShiftLeft" | "ShiftRight" => "SHIFT",
        "AudioVolumeUp" => "Vol+", "AudioVolumeDown" => "Vol-", "AudioVolumeMute" => "Mute",
        _ => "",
    }
}

pub fn egui_key_to_web_code(key: egui::Key) -> Option<&'static str> {
    use egui::Key::*;
    Some(match key {
        A => "KeyA", B => "KeyB", C => "KeyC", D => "KeyD",
        E => "KeyE", F => "KeyF", G => "KeyG", H => "KeyH",
        I => "KeyI", J => "KeyJ", K => "KeyK", L => "KeyL",
        M => "KeyM", N => "KeyN", O => "KeyO", P => "KeyP",
        Q => "KeyQ", R => "KeyR", S => "KeyS", T => "KeyT",
        U => "KeyU", V => "KeyV", W => "KeyW", X => "KeyX",
        Y => "KeyY", Z => "KeyZ",
        Num0 => "Digit0", Num1 => "Digit1", Num2 => "Digit2", Num3 => "Digit3",
        Num4 => "Digit4", Num5 => "Digit5", Num6 => "Digit6", Num7 => "Digit7",
        Num8 => "Digit8", Num9 => "Digit9",
        Enter => "Enter", Escape => "Escape", Backspace => "Backspace", Tab => "Tab",
        Space => "Space", Minus => "Minus", Equals => "Equal",
        OpenBracket => "BracketLeft", CloseBracket => "BracketRight",
        Backslash => "Backslash", Semicolon => "Semicolon", Quote => "Quote",
        Backtick => "Backquote", Comma => "Comma", Period => "Period", Slash => "Slash",
        F1 => "F1", F2 => "F2", F3 => "F3", F4 => "F4",
        F5 => "F5", F6 => "F6", F7 => "F7", F8 => "F8",
        F9 => "F9", F10 => "F10", F11 => "F11", F12 => "F12",
        Insert => "Insert", Home => "Home", PageUp => "PageUp", Delete => "Delete",
        End => "End", PageDown => "PageDown",
        ArrowRight => "ArrowRight", ArrowLeft => "ArrowLeft",
        ArrowDown => "ArrowDown", ArrowUp => "ArrowUp",
        _ => return None,
    })
}
