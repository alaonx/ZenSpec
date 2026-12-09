use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// 持久化用户偏好（保存于系统应用配置目录 ZenSpec/settings.json）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub dark_theme: bool,
    pub always_on_top: bool,
    pub mini_mode: bool,
    pub recent_queries: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            dark_theme: true,
            always_on_top: false,
            mini_mode: false,
            recent_queries: Vec::new(),
        }
    }
}

impl AppSettings {
    pub fn push_recent(&mut self, query: &str) {
        let q = query.trim().to_string();
        if q.is_empty() {
            return;
        }
        self.recent_queries.retain(|x| !x.eq_ignore_ascii_case(&q));
        self.recent_queries.insert(0, q);
        self.recent_queries.truncate(10);
    }

    pub fn load() -> Self {
        let Some(path) = settings_file_path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = settings_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

pub fn app_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("ZenSpec"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join("ZenSpec")
        })
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(|p| PathBuf::from(p).join("zenspec"))
            .or_else(|| {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("zenspec"))
            })
    }
}

fn settings_file_path() -> Option<PathBuf> {
    app_data_dir().map(|d| d.join("settings.json"))
}
