use std::rc::Rc;

use gpui_kit::{AnyElement, App, Window};

use crate::domain::{planner::PlannerState, settings::AppSettings};

pub mod app;
pub mod components;
pub mod overlay;
pub mod overlay_window;
pub mod pages;
pub mod sidebar;
pub mod sidebar_calendar;

pub type UiAction = Rc<dyn Fn(&mut Window, &mut App)>;
pub type UiCallback<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
pub type UiElementFactory = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
pub type SettingsMutator = Box<dyn FnOnce(&mut AppSettings)>;
pub type PlannerMutator = Box<dyn FnOnce(&mut PlannerState)>;
