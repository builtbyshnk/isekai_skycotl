use gpui_kit::{
    App, Bounds, Context, IntoElement, ParentElement as _, Pixels, Render, Styled as _, Window,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, div, point, px, size,
};

use crate::{
    domain::{
        events::EventInstance,
        planner::PlannerState,
        settings::{AppSettings, OverlayMode, OverlayPosition},
        skygame::{SkyRouteFilters, sky_game_data, string_field},
    },
    theme::extra_colors,
};

use super::overlay::render_overlay_surface;

const OVERLAY_WIDTH: f32 = 360.0;
const OVERLAY_HEADER_HEIGHT: f32 = 58.0;
const OVERLAY_ROW_HEIGHT: f32 = 76.0;
const OVERLAY_ROW_GAP: f32 = 8.0;
const OVERLAY_ROUTE_CARD_HEIGHT: f32 = 150.0;
const OVERLAY_ROUTE_TEXT_HEIGHT: f32 = 74.0;
const OVERLAY_MARGIN: f32 = 24.0;

pub struct OverlayWindowView {
    pub events: Vec<EventInstance>,
    pub settings: AppSettings,
    pub planner: PlannerState,
}

impl Render for OverlayWindowView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let extra = extra_colors(&self.settings, cx);
        div().size_full().p_1().child(render_overlay_surface(
            &self.events,
            &self.planner,
            &self.settings,
            extra,
            cx,
        ))
    }
}

pub fn overlay_window_size(
    settings: &AppSettings,
    planner: &PlannerState,
) -> gpui_kit::Size<Pixels> {
    let rows = settings.overlay.max_events.clamp(3, 8) as f32;
    let clock_rows_height =
        OVERLAY_HEADER_HEIGHT + rows * OVERLAY_ROW_HEIGHT + (rows - 1.0) * OVERLAY_ROW_GAP;

    let data = sky_game_data();
    let area_guid = planner.active_route.area_guid.as_deref();
    let active_area = area_guid.and_then(|guid| data.area_route(guid));
    let route_filters = SkyRouteFilters {
        spirits: Some(planner.active_route.filters.spirits),
        winged_lights: Some(planner.active_route.filters.winged_lights),
    };
    let pins = area_guid
        .map(|guid| data.mini_map_pins(guid, &route_filters))
        .unwrap_or_default();
    let has_map = active_area
        .as_ref()
        .and_then(|area| string_field(area, "imageUrl"))
        .is_some()
        && !pins.is_empty();

    let mini_map_width = if planner.active_route.mini_map_expanded {
        settings.overlay.mini_map.size as f32
    } else {
        220.0
    };
    let mini_map_height = mini_map_width * 0.75 + 136.0;

    let effective_mode = if settings.overlay.mode == OverlayMode::MiniMap && !has_map {
        OverlayMode::Route
    } else {
        settings.overlay.mode
    };

    let logical_height = match effective_mode {
        OverlayMode::Route => OVERLAY_HEADER_HEIGHT + OVERLAY_ROUTE_CARD_HEIGHT + 44.0,
        OverlayMode::MiniMap => OVERLAY_HEADER_HEIGHT + mini_map_height + 24.0,
        OverlayMode::ClockRoute => {
            let clock_limit = if has_map { 2.0_f32 } else { 3.0_f32 }.min(rows);
            let compact_clock =
                clock_limit * OVERLAY_ROW_HEIGHT + (clock_limit - 1.0).max(0.0) * OVERLAY_ROW_GAP;
            let route_part = if has_map {
                mini_map_height
            } else {
                OVERLAY_ROUTE_TEXT_HEIGHT + 56.0
            };
            OVERLAY_HEADER_HEIGHT + compact_clock + route_part + 28.0
        }
        OverlayMode::Clock => clock_rows_height + 24.0,
    };

    let scale = settings.overlay.scale.clamp(0.8, 1.4);
    size(
        px((OVERLAY_WIDTH * scale).ceil()),
        px((logical_height * scale).ceil()),
    )
}

pub fn overlay_window_bounds(
    settings: &AppSettings,
    planner: &PlannerState,
    cx: &App,
) -> Bounds<Pixels> {
    let win_size = overlay_window_size(settings, planner);
    let display_bounds = cx
        .primary_display()
        .map(|display| display.bounds())
        .unwrap_or_else(|| Bounds::new(point(px(0.), px(0.)), size(px(1440.), px(900.))));

    let left = match settings.overlay.position {
        OverlayPosition::TopLeft | OverlayPosition::BottomLeft => {
            display_bounds.origin.x + px(OVERLAY_MARGIN)
        }
        OverlayPosition::TopRight | OverlayPosition::BottomRight | OverlayPosition::Custom => {
            display_bounds.origin.x + display_bounds.size.width
                - win_size.width
                - px(OVERLAY_MARGIN)
        }
    };

    let top = match settings.overlay.position {
        OverlayPosition::BottomLeft | OverlayPosition::BottomRight => {
            display_bounds.origin.y + display_bounds.size.height
                - win_size.height
                - px(OVERLAY_MARGIN)
        }
        OverlayPosition::TopLeft | OverlayPosition::TopRight | OverlayPosition::Custom => {
            display_bounds.origin.y + px(OVERLAY_MARGIN)
        }
    };

    Bounds::new(point(left, top), win_size)
}

pub fn overlay_window_options(
    settings: &AppSettings,
    planner: &PlannerState,
    cx: &App,
) -> WindowOptions {
    let bounds = overlay_window_bounds(settings, planner, cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        focus: false,
        show: true,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    }
}
