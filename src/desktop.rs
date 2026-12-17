use std::collections::HashMap;

use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager,
    hotkey::{Code, HotKey, Modifiers},
};
use tray_icon::{
    Icon as TrayIconImage, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem},
};

use crate::domain::settings::HotkeySettings;

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icons/icon.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HotkeyActionKind {
    ToggleOverlay,
    ShowMainWindow,
    CycleOverlayMode,
    NextRouteTarget,
    PreviousRouteTarget,
    ToggleRouteTargetComplete,
    ToggleMiniMapExpanded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ShowMain,
    Quit,
}

pub struct DesktopTray {
    _tray: TrayIcon,
    show_id: MenuId,
    quit_id: MenuId,
}

impl DesktopTray {
    pub fn try_new() -> Option<Self> {
        let menu = Menu::new();
        let show_item = MenuItem::new("Show Isekai", true, None);
        let quit_item = MenuItem::new("Quit", true, None);
        let show_id = show_item.id().clone();
        let quit_id = quit_item.id().clone();

        let _ = menu.append(&show_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let mut builder = TrayIconBuilder::new()
            .with_tooltip("Isekai")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false);

        if let Some(icon) = load_tray_icon() {
            builder = builder.with_icon(icon);
        }

        let tray = builder.build().ok()?;
        Some(Self {
            _tray: tray,
            show_id,
            quit_id,
        })
    }

    pub fn poll_actions(&self) -> Vec<TrayAction> {
        let mut actions = Vec::new();
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.show_id {
                actions.push(TrayAction::ShowMain);
            } else if event.id == self.quit_id {
                actions.push(TrayAction::Quit);
            }
        }
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: tray_icon::MouseButton::Left,
                    ..
                }
            ) {
                actions.push(TrayAction::ShowMain);
            }
        }
        actions
    }
}

fn load_tray_icon() -> Option<TrayIconImage> {
    let decoded = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let (width, height) = decoded.dimensions();
    TrayIconImage::from_rgba(decoded.into_raw(), width, height).ok()
}

pub struct GlobalHotkeyBridge {
    manager: Option<GlobalHotKeyManager>,
    registered: Vec<HotKey>,
    action_by_id: HashMap<u32, HotkeyActionKind>,
    pub last_error: String,
}

impl GlobalHotkeyBridge {
    pub fn new(hotkeys: &HotkeySettings) -> Self {
        let manager = GlobalHotKeyManager::new().ok();
        let mut bridge = Self {
            manager,
            registered: Vec::new(),
            action_by_id: HashMap::new(),
            last_error: String::new(),
        };
        bridge.register_all(hotkeys);
        bridge
    }

    pub fn register_all(&mut self, hotkeys: &HotkeySettings) {
        let Some(manager) = self.manager.as_ref() else {
            self.last_error =
                "Global hotkey manager unavailable on this display server.".to_string();
            return;
        };

        if !self.registered.is_empty() {
            let _ = manager.unregister_all(&self.registered);
            self.registered.clear();
            self.action_by_id.clear();
        }

        let bindings = [
            (HotkeyActionKind::ToggleOverlay, &hotkeys.toggle_overlay),
            (HotkeyActionKind::ShowMainWindow, &hotkeys.show_main_window),
            (
                HotkeyActionKind::CycleOverlayMode,
                &hotkeys.cycle_overlay_mode,
            ),
            (
                HotkeyActionKind::NextRouteTarget,
                &hotkeys.next_route_target,
            ),
            (
                HotkeyActionKind::PreviousRouteTarget,
                &hotkeys.previous_route_target,
            ),
            (
                HotkeyActionKind::ToggleRouteTargetComplete,
                &hotkeys.toggle_route_target_complete,
            ),
            (
                HotkeyActionKind::ToggleMiniMapExpanded,
                &hotkeys.toggle_mini_map_expanded,
            ),
        ];

        let mut errors = Vec::new();
        for (kind, spec) in bindings {
            match parse_hotkey(spec) {
                Some(hotkey) => match manager.register(hotkey) {
                    Ok(()) => {
                        self.action_by_id.insert(hotkey.id(), kind);
                        self.registered.push(hotkey);
                    }
                    Err(err) => errors.push(format!("{spec}: {err}")),
                },
                None => errors.push(format!("Unsupported shortcut: {spec}")),
            }
        }

        self.last_error = errors.join(" | ");
    }

    pub fn poll_actions(&self) -> Vec<HotkeyActionKind> {
        let mut actions = Vec::new();
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state == global_hotkey::HotKeyState::Pressed
                && let Some(kind) = self.action_by_id.get(&event.id)
            {
                actions.push(*kind);
            }
        }
        actions
    }
}

pub fn parse_hotkey(spec: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut code: Option<Code> = None;

    for part in spec.split('+').map(str::trim).filter(|s| !s.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "alt" | "option" => mods |= Modifiers::ALT,
            "super" | "meta" | "cmd" | "command" | "win" => mods |= Modifiers::META,
            other => {
                code = parse_key_code(other);
            }
        }
    }

    code.map(|c| HotKey::new(if mods.is_empty() { None } else { Some(mods) }, c))
}

fn parse_key_code(key: &str) -> Option<Code> {
    Some(match key {
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        "space" => Code::Space,
        "tab" => Code::Tab,
        "enter" => Code::Enter,
        "escape" | "esc" => Code::Escape,
        _ => return None,
    })
}

pub fn send_desktop_notification(title: &str, body: &str) {
    let title = title.to_string();
    let body = body.to_string();
    std::thread::spawn(move || {
        let _ = notify_rust::Notification::new()
            .summary(&title)
            .body(&body)
            .appname("Isekai")
            .show();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_hotkey_strings() {
        assert!(parse_hotkey("F8").is_some());
        assert!(parse_hotkey("Shift+F8").is_some());
        assert!(parse_hotkey("Ctrl+Shift+O").is_some());
        assert!(parse_hotkey("Alt+F10").is_some());
    }
}
