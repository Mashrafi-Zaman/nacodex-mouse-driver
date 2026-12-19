use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::models::{Macro, MouseProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct AppSettings {
    #[serde(default)]
    theme: ThemeMode,
}

fn data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "nacodex", "NACODEX") {
        let dir = proj.data_local_dir().to_path_buf();
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    PathBuf::from(".")
}

fn sanitize_key(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn load_theme_mode() -> ThemeMode {
    let path = data_dir().join("settings.json");
    let Ok(text) = fs::read_to_string(path) else {
        return ThemeMode::System;
    };
    serde_json::from_str::<AppSettings>(&text)
        .map(|s| s.theme)
        .unwrap_or(ThemeMode::System)
}

pub fn save_theme_mode(theme: ThemeMode) {
    let path = data_dir().join("settings.json");
    let settings = AppSettings { theme };
    if let Ok(json) = serde_json::to_string_pretty(&settings) {
        let _ = fs::write(path, json);
    }
}

pub fn load_profiles(device_key: &str) -> Option<Vec<MouseProfile>> {
    let path = data_dir().join(format!("profiles_{}.json", sanitize_key(device_key)));
    let text = fs::read_to_string(path).ok()?;
    let mut profiles: Vec<MouseProfile> = serde_json::from_str(&text).ok()?;
    for p in &mut profiles {
        if matches!(
            p.name.as_str(),
            "板载配置"
                | "Встроеная конфигурация"
                | "Konfiguracja pokładowa."
                | "온보드 구성"
                | "オンボード設定"
                | "Configuration intégrée"
                | "Configuración integrada"
                | "Onboard configuration"
                | "Onboard-Konfiguration"
        ) {
            p.name = "onboardConfig".to_string();
        }
    }
    if profiles.is_empty() {
        None
    } else {
        Some(profiles)
    }
}

pub fn save_profiles(device_key: &str, profiles: &[MouseProfile]) {
    if profiles.is_empty() {
        return;
    }
    let path = data_dir().join(format!("profiles_{}.json", sanitize_key(device_key)));
    if let Ok(json) = serde_json::to_string_pretty(profiles) {
        let _ = fs::write(path, json);
    }
}

pub fn load_macros(device_key: &str) -> Vec<Macro> {
    let path = data_dir().join(format!("macros_{}.json", sanitize_key(device_key)));
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_macros(device_key: &str, macros: &[Macro]) {
    let path = data_dir().join(format!("macros_{}.json", sanitize_key(device_key)));
    if let Ok(json) = serde_json::to_string_pretty(macros) {
        let _ = fs::write(path, json);
    }
}
