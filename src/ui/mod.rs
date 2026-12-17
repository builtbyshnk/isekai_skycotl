use std::rc::Rc;

use gpui_kit::{AnyElement, App, Window};

pub mod app;
pub mod components;
pub mod overlay;
pub mod pages;
pub mod sidebar;
pub mod sidebar_calendar;

pub type UiAction = Rc<dyn Fn(&mut Window, &mut App)>;
pub type UiCallback<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
pub type UiElementFactory = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
