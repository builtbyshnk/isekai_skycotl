use std::{collections::HashMap, fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use super::{
    events::EVENT_DEFINITIONS,
    i18n::{LocaleCode, detect_preferred_locale},
    sky_time::{detect_local_time_zone, is_valid_time_zone},
};

pub const SKY_PROCESS_NAMES: &[&str] = &["Sky.exe", "Sky", "Sky-Win64-Shipping.exe"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppThemeMode {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccentColor {
    Mira,
    Blue,
    Violet,
    Rose,
    Amber,
    Emerald,
    Cyan,
    Slate,
}

impl AccentColor {
    pub const ALL: [Self; 8] = [
        Self::Mira,
        Self::Blue,
        Self::Violet,
        Self::Rose,
        Self::Amber,
        Self::Emerald,
        Self::Cyan,
        Self::Slate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mira => "Mira",
            Self::Blue => "Blue",
            Self::Violet => "Violet",
            Self::Rose => "Rose",
            Self::Amber => "Amber",
            Self::Emerald => "Emerald",
            Self::Cyan => "Cyan",
            Self::Slate => "Slate",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontFamily {
    System,
    Inter,
    Montserrat,
    Lexend,
    Nunito,
    Outfit,
    WorkSans,
    SourceSans3,
}

impl FontFamily {
    pub const ALL: [Self; 8] = [
        Self::System,
        Self::Inter,
        Self::Montserrat,
        Self::Lexend,
        Self::Nunito,
        Self::Outfit,
        Self::WorkSans,
        Self::SourceSans3,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Inter => "Inter",
            Self::Montserrat => "Montserrat",
            Self::Lexend => "Lexend",
            Self::Nunito => "Nunito",
            Self::Outfit => "Outfit",
            Self::WorkSans => "Work Sans",
            Self::SourceSans3 => "Source Sans 3",
        }
    }

    pub fn font_name(self) -> &'static str {
        match self {
            Self::System => ".SystemUIFont",
            Self::Inter => "Inter",
            Self::Montserrat => "Montserrat",
            Self::Lexend => "Lexend",
            Self::Nunito => "Nunito",
            Self::Outfit => "Outfit",
            Self::WorkSans => "Work Sans",
            Self::SourceSans3 => "Source Sans 3",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceSettings {
    pub accent_color: AccentColor,
    pub font_family: FontFamily,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            accent_color: AccentColor::Mira,
            font_family: FontFamily::Lexend,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayMode {
    Clock,
    Route,
    MiniMap,
    ClockRoute,
}

impl OverlayMode {
    pub const ALL: [Self; 4] = [Self::Clock, Self::Route, Self::MiniMap, Self::ClockRoute];

    pub fn next(self) -> Self {
        match self {
            Self::Clock => Self::Route,
            Self::Route => Self::MiniMap,
            Self::MiniMap => Self::ClockRoute,
            Self::ClockRoute => Self::Clock,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayPosition {
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
    Custom,
}

impl OverlayPosition {
    pub const PRESETS: [Self; 4] = [
        Self::TopRight,
        Self::TopLeft,
        Self::BottomRight,
        Self::BottomLeft,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetectionSettings {
    pub enabled: bool,
    pub show_overlay_on_start: bool,
    pub hide_overlay_on_exit: bool,
    pub startup_delay_ms: u32,
    pub process_names: Vec<String>,
}

impl Default for GameDetectionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            show_overlay_on_start: true,
            hide_overlay_on_exit: true,
            startup_delay_ms: 3_000,
            process_names: SKY_PROCESS_NAMES.iter().map(|s| (*s).to_string()).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MiniMapSettings {
    pub expanded: bool,
    pub size: u32,
}

impl Default for MiniMapSettings {
    fn default() -> Self {
        Self {
            expanded: false,
            size: 300,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlaySettings {
    pub enabled: bool,
    pub game_detection: GameDetectionSettings,
    pub mode: OverlayMode,
    pub position: OverlayPosition,
    pub opacity: f32,
    pub scale: f32,
    pub max_events: usize,
    pub corner_radius: u32,
    pub click_through: bool,
    pub mini_map: MiniMapSettings,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            enabled: true,
            game_detection: GameDetectionSettings::default(),
            mode: OverlayMode::Clock,
            position: OverlayPosition::TopRight,
            opacity: 0.92,
            scale: 1.0,
            max_events: 5,
            corner_radius: 0,
            click_through: true,
            mini_map: MiniMapSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiscordRpcMode {
    Auto,
    Events,
    CandleRun,
    Route,
    Goals,
    Overlay,
}

impl DiscordRpcMode {
    pub const ALL: [Self; 6] = [
        Self::Auto,
        Self::Events,
        Self::CandleRun,
        Self::Route,
        Self::Goals,
        Self::Overlay,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiscordRpcSafePreset {
    Planning,
    FarmingWax,
    TrackingGoals,
    WatchingTimers,
}

impl DiscordRpcSafePreset {
    pub const ALL: [Self; 4] = [
        Self::Planning,
        Self::FarmingWax,
        Self::TrackingGoals,
        Self::WatchingTimers,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordRpcSettings {
    pub enabled: bool,
    pub client_id: String,
    pub mode: DiscordRpcMode,
    pub safe_preset: DiscordRpcSafePreset,
    pub show_buttons: bool,
    pub require_sky_detection: bool,
}

impl Default for DiscordRpcSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            client_id: String::new(),
            mode: DiscordRpcMode::Auto,
            safe_preset: DiscordRpcSafePreset::Planning,
            show_buttons: true,
            require_sky_detection: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeySettings {
    pub toggle_overlay: String,
    pub show_main_window: String,
    pub cycle_overlay_mode: String,
    pub next_route_target: String,
    pub previous_route_target: String,
    pub toggle_route_target_complete: String,
    pub toggle_mini_map_expanded: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            toggle_overlay: "F8".to_string(),
            show_main_window: "Shift+F8".to_string(),
            cycle_overlay_mode: "F9".to_string(),
            next_route_target: "F10".to_string(),
            previous_route_target: "Shift+F10".to_string(),
            toggle_route_target_complete: "F11".to_string(),
            toggle_mini_map_expanded: "Shift+F11".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplaySettings {
    pub time_format: String,
    pub local_time_zone: String,
    pub show_sky_time: bool,
    pub show_local_time: bool,
    pub warning_minutes: Vec<u32>,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            time_format: "system".to_string(),
            local_time_zone: detect_local_time_zone(),
            show_sky_time: true,
            show_local_time: true,
            warning_minutes: vec![5, 15, 30],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub language: LocaleCode,
    pub theme: AppThemeMode,
    pub appearance: AppearanceSettings,
    pub overlay: OverlaySettings,
    pub discord_rpc: DiscordRpcSettings,
    pub hotkeys: HotkeySettings,
    pub events: HashMap<String, bool>,
    pub display: DisplaySettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: detect_preferred_locale(),
            theme: AppThemeMode::Dark,
            appearance: AppearanceSettings::default(),
            overlay: OverlaySettings::default(),
            discord_rpc: DiscordRpcSettings::default(),
            hotkeys: HotkeySettings::default(),
            events: EVENT_DEFINITIONS
                .iter()
                .map(|def| (def.id.to_string(), def.enabled_by_default))
                .collect(),
            display: DisplaySettings::default(),
        }
    }
}

impl AppSettings {
    pub fn sanitize(mut self) -> Self {
        if !is_valid_time_zone(&self.display.local_time_zone) {
            self.display.local_time_zone = detect_local_time_zone();
        }
        self.overlay.opacity = self.overlay.opacity.clamp(0.2, 1.0);
        self.overlay.scale = self.overlay.scale.clamp(0.8, 1.4);
        self.overlay.max_events = self.overlay.max_events.clamp(3, 8);
        self.overlay.corner_radius = self.overlay.corner_radius.min(32);
        self.overlay.game_detection.startup_delay_ms = self
            .overlay
            .game_detection
            .startup_delay_ms
            .clamp(2_000, 5_000);
        if self.overlay.game_detection.process_names.is_empty() {
            self.overlay.game_detection.process_names =
                SKY_PROCESS_NAMES.iter().map(|s| (*s).to_string()).collect();
        }
        self.overlay.mini_map.size = self.overlay.mini_map.size.clamp(220, 420);
        self.discord_rpc.client_id = self.discord_rpc.client_id.trim().to_string();

        for def in EVENT_DEFINITIONS {
            self.events
                .entry(def.id.to_string())
                .or_insert(def.enabled_by_default);
        }

        self
    }

    pub fn from_json_str(raw: &str) -> Self {
        serde_json::from_str::<serde_json::Value>(raw)
            .ok()
            .map(merge_settings_value)
            .unwrap_or_default()
    }
}

pub fn merge_settings_value(stored: serde_json::Value) -> AppSettings {
    let mut base = serde_json::to_value(AppSettings::default()).unwrap_or_default();
    deep_merge_json(&mut base, stored);
    serde_json::from_value::<AppSettings>(base)
        .unwrap_or_default()
        .sanitize()
}

pub(crate) fn deep_merge_json(target: &mut serde_json::Value, patch: serde_json::Value) {
    match (target, patch) {
        (serde_json::Value::Object(target_map), serde_json::Value::Object(patch_map)) => {
            for (key, value) in patch_map {
                if value.is_null() {
                    continue;
                }
                match target_map.get_mut(&key) {
                    Some(existing) if existing.is_object() && value.is_object() => {
                        deep_merge_json(existing, value);
                    }
                    _ => {
                        target_map.insert(key, value);
                    }
                }
            }
        }
        (target, patch) if !patch.is_null() => *target = patch,
        _ => {}
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("isekai")
}

pub fn load_settings() -> AppSettings {
    let path = config_dir().join("settings.json");
    fs::read_to_string(path)
        .map(|raw| AppSettings::from_json_str(&raw))
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) {
    let dir = config_dir();
    if fs::create_dir_all(&dir).is_ok()
        && let Ok(json) = serde_json::to_string_pretty(settings)
    {
        let _ = fs::write(dir.join("settings.json"), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_partial_settings_and_clamps_ranges() {
        let merged = AppSettings::from_json_str(
            r#"{
                "theme": "light",
                "overlay": {
                    "opacity": 0.05,
                    "maxEvents": 99,
                    "gameDetection": { "startupDelayMs": 100 },
                    "miniMap": { "size": 999 }
                },
                "discordRpc": { "clientId": "  12345  " }
            }"#,
        );

        assert_eq!(merged.theme, AppThemeMode::Light);
        assert_eq!(merged.overlay.opacity, 0.2);
        assert_eq!(merged.overlay.max_events, 8);
        assert_eq!(merged.overlay.game_detection.startup_delay_ms, 2_000);
        assert_eq!(merged.overlay.mini_map.size, 420);
        assert_eq!(merged.discord_rpc.client_id, "12345");
        assert!(merged.events.contains_key("geyser"));
    }

    #[test]
    fn falls_back_to_valid_timezone_if_invalid() {
        let merged = AppSettings::from_json_str(r#"{"display":{"localTimeZone":"Not/AZone"}}"#);
        assert!(is_valid_time_zone(&merged.display.local_time_zone));
    }
}
