//! Config de usuario + perfiles.

use crate::i18n::Lang;
use crate::logic::ThemeId;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    #[serde(default = "default_interval")]
    pub interval: f64,
    #[serde(default = "default_top")]
    pub top: usize,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default = "default_true")]
    pub splash: bool,
}

fn default_interval() -> f64 {
    1.0
}
fn default_top() -> usize {
    24
}
fn default_theme() -> String {
    "inti".into()
}
fn default_lang() -> String {
    "en".into()
}
fn default_true() -> bool {
    true
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            interval: default_interval(),
            top: default_top(),
            theme: default_theme(),
            lang: default_lang(),
            profile: None,
            splash: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Default,
    Game,
    Minimal,
}

impl Profile {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" | "full" => Some(Profile::Default),
            "game" | "gaming" => Some(Profile::Game),
            "minimal" | "min" => Some(Profile::Minimal),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Profile::Default => "default",
            Profile::Game => "game",
            Profile::Minimal => "minimal",
        }
    }

    /// Ajustes de densidad para el live UI.
    pub fn apply(self, cfg: &mut ResolvedSettings) {
        match self {
            Profile::Default => {}
            Profile::Game => {
                cfg.top = cfg.top.max(8).min(15);
                cfg.dense = true;
                cfg.focus_gpu = true;
            }
            Profile::Minimal => {
                cfg.top = cfg.top.min(8);
                cfg.dense = true;
                cfg.focus_gpu = false;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedSettings {
    pub interval: f64,
    pub top: usize,
    pub theme: ThemeId,
    pub lang: Lang,
    pub profile: Profile,
    pub splash: bool,
    pub dense: bool,
    pub focus_gpu: bool,
}

impl Default for ResolvedSettings {
    fn default() -> Self {
        Self {
            interval: 1.0,
            top: 24,
            theme: ThemeId::Inti,
            lang: Lang::En,
            profile: Profile::Default,
            splash: true,
            dense: false,
            focus_gpu: false,
        }
    }
}

pub fn config_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("intistats").join("config.toml");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".config")
            .join("intistats")
            .join("config.toml");
    }
    PathBuf::from("intistats-config.toml")
}

pub fn load_user_config() -> UserConfig {
    let path = config_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return UserConfig::default();
    };
    toml::from_str(&raw).unwrap_or_default()
}

/// Resuelve CLI > config > defaults.
pub fn resolve(
    cli_interval: Option<f64>,
    cli_top: Option<usize>,
    cli_theme: Option<&str>,
    cli_lang: Option<&str>,
    cli_profile: Option<&str>,
    cli_splash: Option<bool>,
) -> ResolvedSettings {
    let file = load_user_config();
    let lang = cli_lang
        .map(Lang::parse)
        .unwrap_or_else(|| Lang::parse(&file.lang));

    let mut r = ResolvedSettings {
        interval: cli_interval.unwrap_or(file.interval).max(0.1),
        top: cli_top.unwrap_or(file.top).max(1),
        theme: cli_theme
            .and_then(ThemeId::from_str_cfg)
            .or_else(|| ThemeId::from_str_cfg(&file.theme))
            .unwrap_or(ThemeId::Inti),
        lang,
        profile: cli_profile
            .and_then(Profile::parse)
            .or_else(|| file.profile.as_deref().and_then(Profile::parse))
            .unwrap_or(Profile::Default),
        splash: cli_splash.unwrap_or(file.splash),
        dense: false,
        focus_gpu: false,
    };
    r.profile.apply(&mut r);
    r
}

/// Escribe un ejemplo de config si no existe (no se llama automáticamente).
pub fn example_toml() -> String {
    r#"# intistats config — %APPDATA%\intistats\config.toml
interval = 1.0
top = 12
theme = "inti"          # inti | matrix | ice | 8bit | neon | ember | high-contrast
lang = "en"             # en | es
# profile = "game"      # default | game | minimal
splash = true
"#
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_without_file() {
        let r = resolve(None, None, None, None, None, None);
        assert!((r.interval - 1.0).abs() < f64::EPSILON);
        assert_eq!(r.top, 24);
        assert_eq!(r.theme, ThemeId::Inti);
        assert_eq!(r.lang, Lang::En);
    }

    #[test]
    fn cli_overrides() {
        let r = resolve(Some(0.5), Some(20), Some("matrix"), Some("es"), Some("game"), Some(false));
        assert!((r.interval - 0.5).abs() < f64::EPSILON);
        assert_eq!(r.theme, ThemeId::Matrix);
        assert_eq!(r.lang, Lang::Es);
        assert_eq!(r.profile, Profile::Game);
        assert!(!r.splash);
        assert!(r.focus_gpu);
    }

    #[test]
    fn example_mentions_themes() {
        assert!(example_toml().contains("inti"));
        assert!(example_toml().contains("matrix"));
    }
}
