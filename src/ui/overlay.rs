use gpui_kit::{
    App, IntoElement, ParentElement as _, Styled as _, StyledImage as _,
    assets::IconName,
    component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, label::Label, v_flex},
    div, img,
    prelude::FluentBuilder as _,
    px, relative,
};
use serde_json::Value;

use crate::{
    domain::{
        events::EventInstance,
        planner::PlannerState,
        settings::{AppSettings, OverlayMode},
        sky_time::format_duration,
        skygame::{SkyActiveRoute, SkyRouteFilters, SkyRouteProgress, sky_game_data, string_field},
    },
    theme::SemanticExtraColors,
};

use super::components::{card_container, card_header, pill_badge, status_badge};

pub fn render_overlay_preview_card(
    events: &[EventInstance],
    planner: &PlannerState,
    settings: &AppSettings,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let description = format!(
        "{} rows at {}% opacity, {}px radius.",
        settings.overlay.max_events,
        (settings.overlay.opacity * 100.0).round() as i32,
        settings.overlay.corner_radius
    );

    card_container(extra, cx)
        .child(card_header("Overlay Preview", Some(&description), cx))
        .child(
            div()
                .px_4()
                .pb_4()
                .child(render_overlay_surface(events, planner, settings, extra, cx)),
        )
}

pub fn render_overlay_surface(
    events: &[EventInstance],
    planner: &PlannerState,
    settings: &AppSettings,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let data = sky_game_data();
    let area_guid = planner.active_route.area_guid.as_deref();
    let active_area = area_guid.and_then(|guid| data.area_route(guid));
    let route_filters = SkyRouteFilters {
        spirits: Some(planner.active_route.filters.spirits),
        winged_lights: Some(planner.active_route.filters.winged_lights),
    };
    let active_route_query = SkyActiveRoute {
        area_guid: planner.active_route.area_guid.clone(),
        target_index: planner.active_route.target_index,
        filters: route_filters.clone(),
    };
    let progress_query = SkyRouteProgress {
        completed_targets: planner.route_progress.completed_targets.clone(),
    };
    let route_state = data.active_route_target(Some(&active_route_query), Some(&progress_query));
    let pins = area_guid
        .map(|guid| data.mini_map_pins(guid, &route_filters))
        .unwrap_or_default();

    let has_map = active_area
        .as_ref()
        .and_then(|area| string_field(area, "imageUrl"))
        .is_some()
        && !pins.is_empty();

    let effective_mode = if settings.overlay.mode == OverlayMode::MiniMap && !has_map {
        OverlayMode::Route
    } else {
        settings.overlay.mode
    };

    let row_radius = settings.overlay.corner_radius.saturating_sub(6).min(18);
    let visible_events: Vec<&EventInstance> =
        events.iter().take(settings.overlay.max_events).collect();

    let shell_bg = theme.background.opacity(settings.overlay.opacity);

    v_flex()
        .w_full()
        .max_w(px(360.))
        .p_3()
        .gap_2()
        .rounded(px(settings.overlay.corner_radius as f32))
        .border_1()
        .border_color(gpui_kit::white().opacity(0.12))
        .bg(shell_bg)
        .text_color(theme.foreground)
        .child(match effective_mode {
            OverlayMode::Route => v_flex()
                .gap_2()
                .child(overlay_header(
                    "Route",
                    &settings.hotkeys.cycle_overlay_mode,
                    cx,
                ))
                .child(render_route_overlay_body(
                    route_state.as_ref(),
                    active_area.as_ref(),
                    visible_events.first().copied(),
                    row_radius,
                    extra,
                    cx,
                ))
                .into_any_element(),
            OverlayMode::MiniMap => v_flex()
                .gap_2()
                .child(overlay_header(
                    "Mini Map",
                    &settings.hotkeys.toggle_mini_map_expanded,
                    cx,
                ))
                .child(render_mini_map_body(
                    route_state.as_ref(),
                    active_area.as_ref(),
                    &pins,
                    planner,
                    settings,
                    row_radius,
                    extra,
                    cx,
                ))
                .into_any_element(),
            OverlayMode::ClockRoute => {
                let clock_limit = if has_map { 2 } else { 3 };
                let clock_events: Vec<&EventInstance> =
                    visible_events.iter().copied().take(clock_limit).collect();

                v_flex()
                    .gap_2()
                    .child(overlay_header(
                        "Clock + Route",
                        &settings.hotkeys.cycle_overlay_mode,
                        cx,
                    ))
                    .when(!clock_events.is_empty(), |this| {
                        this.child(v_flex().gap_1p5().children(clock_events.into_iter().map(
                            |event| {
                                render_overlay_event_card(event, settings, row_radius, extra, cx)
                            },
                        )))
                    })
                    .child(if has_map {
                        render_mini_map_body(
                            route_state.as_ref(),
                            active_area.as_ref(),
                            &pins,
                            planner,
                            settings,
                            row_radius,
                            extra,
                            cx,
                        )
                        .into_any_element()
                    } else {
                        render_route_overlay_body(
                            route_state.as_ref(),
                            active_area.as_ref(),
                            None,
                            row_radius,
                            extra,
                            cx,
                        )
                        .into_any_element()
                    })
                    .into_any_element()
            }
            OverlayMode::Clock => v_flex()
                .gap_2()
                .child(overlay_header(
                    "Sky Clock",
                    &settings.hotkeys.toggle_overlay,
                    cx,
                ))
                .child(
                    v_flex()
                        .gap_2()
                        .children(visible_events.into_iter().map(|event| {
                            render_overlay_event_card(event, settings, row_radius, extra, cx)
                        })),
                )
                .into_any_element(),
        })
}

fn overlay_header(title: &str, shortcut: &str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            h_flex()
                .items_center()
                .gap_2()
                .child(
                    Icon::new(IconName::Clock)
                        .size_4()
                        .text_color(theme.primary),
                )
                .child(
                    Label::new(title.to_string())
                        .text_sm()
                        .font_semibold()
                        .text_color(theme.foreground),
                ),
        )
        .child(pill_badge(
            shortcut.to_string(),
            theme.secondary,
            theme.border,
            theme.secondary_foreground,
            true,
        ))
}

fn render_overlay_event_card(
    event: &EventInstance,
    settings: &AppSettings,
    row_radius: u32,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let time_parts = [
        settings
            .display
            .show_local_time
            .then_some(event.local_time_label.as_str()),
        settings
            .display
            .show_sky_time
            .then_some(event.sky_time_label.as_str()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" / ");

    v_flex()
        .w_full()
        .gap_1()
        .p_2()
        .rounded(px(row_radius as f32))
        .border_1()
        .border_color(theme.border.opacity(0.75))
        .bg(extra.card.opacity(0.8))
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    Label::new(event.title.clone())
                        .text_sm()
                        .font_medium()
                        .text_color(theme.foreground),
                )
                .child(status_badge(&event.status, cx)),
        )
        .child(
            h_flex()
                .w_full()
                .items_end()
                .justify_between()
                .gap_2()
                .child(
                    Label::new(format_duration(event.countdown_ms))
                        .text_lg()
                        .font_semibold()
                        .text_color(theme.foreground),
                )
                .when(!time_parts.is_empty(), |this| {
                    this.child(
                        Label::new(time_parts)
                            .text_xs()
                            .text_color(theme.muted_foreground),
                    )
                }),
        )
}

fn render_route_overlay_body(
    route_state: Option<&Value>,
    active_area: Option<&Value>,
    next_event: Option<&EventInstance>,
    row_radius: u32,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let target = route_state.and_then(|state| state.get("target"));
    let area_name = active_area
        .and_then(|area| string_field(area, "name"))
        .unwrap_or("No area selected");

    v_flex()
        .w_full()
        .gap_2()
        .child(if let (Some(state), Some(target)) = (route_state, target) {
            let kind = string_field(target, "kind").unwrap_or("spirit");
            let kind_label = if kind == "winged-light" {
                "WL"
            } else {
                "Spirit"
            };
            let target_name = string_field(target, "name").unwrap_or("Target");
            let description = string_field(target, "description").unwrap_or("");
            let completed_count = state["completedCount"].as_u64().unwrap_or(0);
            let total = state["total"].as_u64().unwrap_or(0);
            let target_index = state["targetIndex"].as_u64().unwrap_or(0);

            v_flex()
                .gap_1p5()
                .p_2p5()
                .rounded(px(row_radius as f32))
                .border_1()
                .border_color(theme.border.opacity(0.75))
                .bg(extra.card.opacity(0.8))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            Label::new(area_name.to_string())
                                .text_xs()
                                .font_medium()
                                .text_color(theme.muted_foreground),
                        )
                        .child(pill_badge(
                            kind_label,
                            gpui_kit::transparent_black(),
                            theme.border,
                            theme.foreground,
                            true,
                        )),
                )
                .child(
                    Label::new(target_name.to_string())
                        .text_sm()
                        .font_semibold()
                        .text_color(theme.foreground),
                )
                .when(!description.is_empty(), |this| {
                    this.child(
                        Label::new(description.to_string())
                            .text_xs()
                            .text_color(theme.muted_foreground),
                    )
                })
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            Label::new(format!("{completed_count}/{total} complete"))
                                .text_xs()
                                .text_color(theme.muted_foreground),
                        )
                        .child(
                            Label::new(format!("{}/{total}", target_index + 1))
                                .text_xs()
                                .font_semibold()
                                .text_color(theme.foreground),
                        ),
                )
                .into_any_element()
        } else {
            div()
                .p_2p5()
                .rounded(px(row_radius as f32))
                .border_1()
                .border_color(theme.border.opacity(0.75))
                .bg(extra.card.opacity(0.8))
                .child(
                    Label::new("Select an area on the Routes page to track targets here.")
                        .text_xs()
                        .text_color(theme.muted_foreground),
                )
                .into_any_element()
        })
        .when_some(next_event, |this, event| {
            this.child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2p5()
                    .py_1p5()
                    .rounded(px(row_radius as f32))
                    .border_1()
                    .border_color(theme.border.opacity(0.6))
                    .bg(theme.muted.opacity(0.35))
                    .child(
                        Label::new(event.title.clone())
                            .text_xs()
                            .font_medium()
                            .text_color(theme.foreground),
                    )
                    .child(
                        Label::new(format_duration(event.countdown_ms))
                            .text_xs()
                            .font_semibold()
                            .text_color(theme.primary),
                    ),
            )
        })
}

#[allow(clippy::too_many_arguments)]
fn render_mini_map_body(
    route_state: Option<&Value>,
    active_area: Option<&Value>,
    pins: &[Value],
    planner: &PlannerState,
    settings: &AppSettings,
    row_radius: u32,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let expanded = planner.active_route.mini_map_expanded;
    let map_width = if expanded {
        settings.overlay.mini_map.size as f32
    } else {
        220.0
    };
    let map_height = map_width * 0.75;
    let image_url = active_area
        .and_then(|area| string_field(area, "imageUrl"))
        .unwrap_or("");
    let area_name = active_area
        .and_then(|area| string_field(area, "name"))
        .unwrap_or("Mini Map");
    let active_target_guid = route_state
        .and_then(|state| string_field(&state["target"], "guid"))
        .unwrap_or("");
    let target_name = route_state
        .and_then(|state| string_field(&state["target"], "name"))
        .unwrap_or("No target selected");
    let target_desc = route_state
        .and_then(|state| string_field(&state["target"], "description"))
        .unwrap_or("");
    let completed_count = route_state
        .and_then(|s| s["completedCount"].as_u64())
        .unwrap_or(0);
    let total = route_state.and_then(|s| s["total"].as_u64()).unwrap_or(0);
    let target_index = route_state
        .and_then(|s| s["targetIndex"].as_u64())
        .unwrap_or(0);

    v_flex()
        .w_full()
        .gap_2()
        .child(
            div()
                .relative()
                .w(px(map_width))
                .h(px(map_height))
                .overflow_hidden()
                .rounded(px(row_radius as f32))
                .border_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.4))
                .when(!image_url.is_empty(), |this| {
                    this.child(
                        img(image_url.to_string())
                            .w_full()
                            .h_full()
                            .object_fit(gpui_kit::ObjectFit::Cover),
                    )
                })
                .children(pins.iter().filter_map(|pin| {
                    let x = pin["x"].as_f64()? as f32;
                    let y = pin["y"].as_f64()? as f32;
                    let target_guid = string_field(pin, "targetGuid").unwrap_or("");
                    let complete = planner
                        .route_progress
                        .completed_targets
                        .get(target_guid)
                        .copied()
                        == Some(true);
                    let active = target_guid == active_target_guid;
                    let is_wl = string_field(pin, "kind") == Some("winged-light");
                    let size_px = if active { 14.0 } else { 10.0 };
                    let color = if active {
                        theme.primary
                    } else if is_wl {
                        extra.calendar_poppy
                    } else {
                        extra.calendar_teal
                    };

                    Some(
                        div()
                            .absolute()
                            .left(relative(x / 100.0))
                            .top(relative(y / 100.0))
                            .ml(px(-size_px / 2.0))
                            .mt(px(-size_px / 2.0))
                            .size(px(size_px))
                            .rounded_full()
                            .border_1()
                            .border_color(gpui_kit::white())
                            .bg(if complete { color.opacity(0.35) } else { color }),
                    )
                }))
                .child(
                    v_flex()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .p_2()
                        .bg(theme.background.opacity(0.82))
                        .child(
                            Label::new(area_name.to_string())
                                .text_xs()
                                .font_semibold()
                                .text_color(theme.foreground),
                        )
                        .child(
                            Label::new(target_name.to_string())
                                .text_xs()
                                .text_color(theme.muted_foreground),
                        ),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .px_2()
                .py_1()
                .rounded(px(6.))
                .border_1()
                .border_color(theme.border.opacity(0.6))
                .bg(theme.muted.opacity(0.3))
                .child(
                    Label::new(format!("{completed_count} / {total} complete"))
                        .text_xs()
                        .text_color(theme.foreground),
                )
                .child(
                    Label::new(if expanded { "expanded" } else { "compact" })
                        .text_xs()
                        .text_color(theme.muted_foreground),
                ),
        )
        .when(route_state.is_some(), |this| {
            this.child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .p_2()
                    .rounded(px(row_radius as f32))
                    .border_1()
                    .border_color(theme.border.opacity(0.6))
                    .bg(extra.card.opacity(0.8))
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                Label::new(target_name.to_string())
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(theme.foreground),
                            )
                            .child(pill_badge(
                                format!("{}/{total}", target_index + 1),
                                gpui_kit::transparent_black(),
                                theme.border,
                                theme.foreground,
                                true,
                            )),
                    )
                    .when(!target_desc.is_empty(), |this| {
                        this.child(
                            Label::new(target_desc.to_string())
                                .text_xs()
                                .text_color(theme.muted_foreground),
                        )
                    }),
            )
        })
}
