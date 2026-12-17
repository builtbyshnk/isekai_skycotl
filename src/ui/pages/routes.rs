use gpui_kit::{
    App, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Icon, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        label::Label,
        select::{SearchableVec, Select, SelectState},
        separator::Separator,
        v_flex,
    },
    div, img,
    prelude::FluentBuilder as _,
    px,
};
use serde_json::Value;

use crate::{
    domain::{
        planner::{
            PlannerState, reset_all_route_progress, reset_current_area_route,
            toggle_route_target_complete,
        },
        skygame::{SkyActiveRoute, SkyRouteFilters, SkyRouteProgress, sky_game_data, string_field},
    },
    theme::SemanticExtraColors,
    ui::{
        PlannerMutator, UiCallback,
        app::render_page_header_with_action,
        components::{LabeledOption, card_container, card_header, pill_badge},
        pages::overlay_settings::setting_switch_row,
    },
};

pub struct RouteSelectEntities {
    pub realm: Entity<SelectState<SearchableVec<LabeledOption>>>,
    pub area: Entity<SelectState<SearchableVec<LabeledOption>>>,
}

pub fn build_realm_options() -> Vec<LabeledOption> {
    sky_game_data()
        .realms()
        .into_iter()
        .filter_map(|realm| {
            let guid = string_field(&realm, "guid")?.to_string();
            let label = string_field(&realm, "shortName")
                .or_else(|| string_field(&realm, "name"))
                .unwrap_or("Realm")
                .to_string();
            Some(LabeledOption::new(guid, label))
        })
        .collect()
}

pub fn build_area_options(realm_guid: &str) -> Vec<LabeledOption> {
    sky_game_data()
        .areas_for_realm(realm_guid)
        .into_iter()
        .filter_map(|area| {
            let guid = string_field(&area, "guid")?.to_string();
            let name = string_field(&area, "name").unwrap_or("Area");
            let count = area["spiritGuids"].as_array().map_or(0, Vec::len)
                + area["wingedLightGuids"].as_array().map_or(0, Vec::len);
            Some(LabeledOption::new(guid, format!("{name} ({count})")))
        })
        .collect()
}

pub fn resolve_selected_realm_and_area(planner: &PlannerState) -> (Option<String>, Option<String>) {
    let data = sky_game_data();
    let realms = data.realms();
    let realm_guid = planner.active_route.realm_guid.clone().or_else(|| {
        realms
            .iter()
            .find(|realm| !realm["areaGuids"].as_array().is_none_or(Vec::is_empty))
            .and_then(|realm| string_field(realm, "guid").map(str::to_string))
    });

    let area_guid = planner.active_route.area_guid.clone().or_else(|| {
        realm_guid.as_deref().and_then(|r_guid| {
            data.areas_for_realm(r_guid)
                .into_iter()
                .find(|area| {
                    area["spiritGuids"].as_array().map_or(0, Vec::len)
                        + area["wingedLightGuids"].as_array().map_or(0, Vec::len)
                        > 0
                })
                .and_then(|area| string_field(&area, "guid").map(str::to_string))
        })
    });

    (realm_guid, area_guid)
}

pub fn render_routes_page(
    planner: &PlannerState,
    selects: &RouteSelectEntities,
    extra: SemanticExtraColors,
    on_update_planner: UiCallback<PlannerMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let data = sky_game_data();
    let (selected_realm_guid, selected_area_guid) = resolve_selected_realm_and_area(planner);

    let area_route = selected_area_guid
        .as_deref()
        .and_then(|guid| data.area_route(guid));
    let route_filters = SkyRouteFilters {
        spirits: Some(planner.active_route.filters.spirits),
        winged_lights: Some(planner.active_route.filters.winged_lights),
    };
    let route_targets = selected_area_guid
        .as_deref()
        .map(|guid| data.route_targets(guid, &route_filters))
        .unwrap_or_default();
    let active_route_query = SkyActiveRoute {
        area_guid: selected_area_guid.clone(),
        target_index: planner.active_route.target_index,
        filters: route_filters,
    };
    let progress_query = SkyRouteProgress {
        completed_targets: planner.route_progress.completed_targets.clone(),
    };
    let route_state = data.active_route_target(Some(&active_route_query), Some(&progress_query));
    let active_target = route_state
        .as_ref()
        .map(|state| state["target"].clone())
        .or_else(|| route_targets.first().cloned());

    let completed_count = route_targets
        .iter()
        .filter(|target| {
            string_field(target, "guid").is_some_and(|guid| {
                planner.route_progress.completed_targets.get(guid) == Some(&true)
            })
        })
        .count();

    let connections: Vec<String> = area_route
        .as_ref()
        .and_then(|route| route["connectionGuids"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
        .filter_map(|guid| data.area(guid))
        .filter_map(|area| string_field(&area, "name").map(str::to_string))
        .collect();

    let target_guids: Vec<String> = route_targets
        .iter()
        .filter_map(|target| string_field(target, "guid").map(str::to_string))
        .collect();

    let send_realm = selected_realm_guid.clone();
    let send_area = selected_area_guid.clone();
    let can_send = send_realm.is_some() && send_area.is_some();

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            "Routes",
            "Choose an area route and send spirit or winged light targets to the overlay.",
            None,
            cx,
        ))
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_4()
                .p_5()
                .child(
                    div().w(px(360.)).flex_shrink_0().child(
                        card_container(extra, cx)
                            .child(card_header(
                                "Route Builder",
                                Some("Manual in-game reference, not live tracking."),
                                cx,
                            ))
                            .child(
                                v_flex()
                                    .gap_4()
                                    .px_4()
                                    .pb_4()
                                    .child(
                                        v_flex()
                                            .gap_1p5()
                                            .child(
                                                Label::new("Realm")
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(Select::new(&selects.realm)),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1p5()
                                            .child(
                                                Label::new("Area")
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(Select::new(&selects.area)),
                                    )
                                    .child(Separator::horizontal())
                                    .child(setting_switch_row(
                                        "route-filter-spirits",
                                        "Spirits",
                                        None,
                                        planner.active_route.filters.spirits,
                                        false,
                                        {
                                            let cb = on_update_planner.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |p| {
                                                        p.active_route.filters.spirits = val;
                                                        p.active_route.target_index = 0;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(setting_switch_row(
                                        "route-filter-wl",
                                        "Winged lights",
                                        None,
                                        planner.active_route.filters.winged_lights,
                                        false,
                                        {
                                            let cb = on_update_planner.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |p| {
                                                        p.active_route.filters.winged_lights = val;
                                                        p.active_route.target_index = 0;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(
                                        Button::new("route-send-overlay")
                                            .primary()
                                            .disabled(!can_send)
                                            .icon(Icon::new(IconName::Upload).size_4())
                                            .label("Send to overlay")
                                            .on_click({
                                                let cb = on_update_planner.clone();
                                                move |_, window, cx| {
                                                    let r = send_realm.clone();
                                                    let a = send_area.clone();
                                                    cb(
                                                        Box::new(move |p| {
                                                            p.active_route.realm_guid = r;
                                                            p.active_route.area_guid = a;
                                                        }),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            }),
                                    )
                                    .child(
                                        h_flex()
                                            .w_full()
                                            .gap_2()
                                            .child(
                                                div().flex_1().child(
                                                    Button::new("route-reset-area")
                                                        .secondary()
                                                        .label("Reset area")
                                                        .on_click({
                                                            let cb = on_update_planner.clone();
                                                            move |_, window, cx| {
                                                                let guids = target_guids.clone();
                                                                cb(
                                                                    Box::new(move |p| {
                                                                        reset_current_area_route(
                                                                            p, &guids,
                                                                        );
                                                                    }),
                                                                    window,
                                                                    cx,
                                                                );
                                                            }
                                                        }),
                                                ),
                                            )
                                            .child(
                                                div().flex_1().child(
                                                    Button::new("route-reset-all")
                                                        .secondary()
                                                        .label("Reset all")
                                                        .on_click({
                                                            let cb = on_update_planner.clone();
                                                            move |_, window, cx| {
                                                                cb(
                                                                    Box::new(
                                                                        reset_all_route_progress,
                                                                    ),
                                                                    window,
                                                                    cx,
                                                                );
                                                            }
                                                        }),
                                                ),
                                            ),
                                    ),
                            ),
                    ),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_4()
                        .child(render_area_route_card(
                            area_route.as_ref(),
                            active_target.as_ref(),
                            completed_count,
                            route_targets.len(),
                            &connections,
                            extra,
                            cx,
                        ))
                        .child(
                            card_container(extra, cx)
                                .child(card_header(
                                    "Route Targets",
                                    Some(&format!(
                                        "{completed_count} of {} complete in this area.",
                                        route_targets.len()
                                    )),
                                    cx,
                                ))
                                .child(
                                    v_flex()
                                        .gap_2()
                                        .px_4()
                                        .pb_4()
                                        .when(route_targets.is_empty(), |this| {
                                            this.child(
                                                Label::new(if selected_area_guid.is_some() {
                                                    "No route targets match these filters."
                                                } else {
                                                    "Loading route data..."
                                                })
                                                .text_sm()
                                                .text_color(theme.muted_foreground),
                                            )
                                        })
                                        .children(route_targets.iter().enumerate().map(
                                            |(index, target)| {
                                                let guid = string_field(target, "guid")
                                                    .unwrap_or("")
                                                    .to_string();
                                                let is_active = active_target
                                                    .as_ref()
                                                    .and_then(|t| string_field(t, "guid"))
                                                    == Some(guid.as_str());
                                                let complete = planner
                                                    .route_progress
                                                    .completed_targets
                                                    .get(&guid)
                                                    .copied()
                                                    == Some(true);
                                                let cb = on_update_planner.clone();
                                                render_route_target_row(
                                                    index,
                                                    target,
                                                    is_active,
                                                    complete,
                                                    extra,
                                                    move |window, cx| {
                                                        let target_guid = guid.clone();
                                                        cb(
                                                            Box::new(move |p| {
                                                                p.active_route.target_index = index;
                                                                toggle_route_target_complete(
                                                                    p,
                                                                    &target_guid,
                                                                );
                                                            }),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                    cx,
                                                )
                                            },
                                        )),
                                ),
                        ),
                ),
        )
}

fn render_area_route_card(
    area_route: Option<&Value>,
    active_target: Option<&Value>,
    completed_count: usize,
    total_count: usize,
    connections: &[String],
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let Some(area) = area_route else {
        return card_container(extra, cx)
            .p_4()
            .child(
                Label::new("Choose a realm and area to preview route targets.")
                    .text_sm()
                    .text_color(theme.muted_foreground),
            )
            .into_any_element();
    };

    let area_name = string_field(area, "name").unwrap_or("Area").to_string();
    let realm_name = string_field(area, "realmName").unwrap_or("").to_string();
    let image_url = string_field(area, "imageUrl").unwrap_or("").to_string();
    let spirits_count = area["counts"]["spirits"].as_u64().unwrap_or(0);
    let wl_count = area["counts"]["wingedLights"].as_u64().unwrap_or(0);
    let total_counts = area["counts"]["total"].as_u64().unwrap_or(0);

    card_container(extra, cx)
        .overflow_hidden()
        .when(!image_url.is_empty(), |this| {
            this.child(
                div()
                    .relative()
                    .w_full()
                    .h(px(210.))
                    .bg(theme.muted)
                    .child(
                        img(image_url.clone())
                            .w_full()
                            .h_full()
                            .object_fit(gpui_kit::ObjectFit::Cover),
                    )
                    .child(
                        v_flex()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .p_4()
                            .bg(theme.background.opacity(0.84))
                            .child(
                                Label::new(area_name.clone())
                                    .text_lg()
                                    .font_semibold()
                                    .text_color(theme.foreground),
                            )
                            .child(
                                Label::new(realm_name)
                                    .text_sm()
                                    .text_color(theme.muted_foreground),
                            ),
                    ),
            )
        })
        .child(card_header(
            &area_name,
            Some(&format!(
                "{completed_count} of {total_count} route targets complete."
            )),
            cx,
        ))
        .child(
            v_flex()
                .gap_3()
                .px_4()
                .pb_4()
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .child(info_box("Spirits", &spirits_count.to_string(), cx))
                        .child(info_box("Winged lights", &wl_count.to_string(), cx))
                        .child(info_box("Total", &total_counts.to_string(), cx)),
                )
                .when_some(active_target, |this, target| {
                    let t_name = string_field(target, "name").unwrap_or("Target");
                    let t_desc = string_field(target, "description").unwrap_or("");
                    this.child(
                        v_flex()
                            .gap_1()
                            .p_3()
                            .rounded(px(8.))
                            .border_1()
                            .border_color(theme.primary.opacity(0.3))
                            .bg(theme.primary.opacity(0.1))
                            .child(
                                Label::new("Active target")
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(theme.foreground),
                            )
                            .child(
                                Label::new(if t_desc.is_empty() {
                                    t_name.to_string()
                                } else {
                                    format!("{t_name} - {t_desc}")
                                })
                                .text_sm()
                                .text_color(theme.muted_foreground),
                            ),
                    )
                })
                .when(!connections.is_empty(), |this| {
                    this.child(
                        v_flex()
                            .gap_1p5()
                            .child(
                                Label::new("CONNECTED AREAS")
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(theme.muted_foreground),
                            )
                            .child(h_flex().flex_wrap().gap_1p5().children(
                                connections.iter().take(12).map(|name| {
                                    pill_badge(
                                        name.clone(),
                                        theme.secondary,
                                        theme.border,
                                        theme.secondary_foreground,
                                        true,
                                    )
                                }),
                            )),
                    )
                }),
        )
        .into_any_element()
}

fn info_box(label: &str, value: &str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div().flex_1().min_w_0().child(
        h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .rounded(px(6.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.muted.opacity(0.25))
            .child(
                Label::new(label.to_string())
                    .text_xs()
                    .text_color(theme.muted_foreground),
            )
            .child(
                Label::new(value.to_string())
                    .text_xs()
                    .font_semibold()
                    .text_color(theme.foreground),
            ),
    )
}

fn render_route_target_row(
    index: usize,
    target: &Value,
    active: bool,
    complete: bool,
    extra: SemanticExtraColors,
    on_click: impl Fn(&mut gpui_kit::Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let name = string_field(target, "name").unwrap_or("Target").to_string();
    let kind = string_field(target, "kind").unwrap_or("spirit");
    let kind_label = if kind == "winged-light" {
        "Winged Light"
    } else {
        "Spirit"
    };
    let subtitle = [
        string_field(target, "areaName"),
        string_field(target, "description"),
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" - ");

    h_flex()
        .id(("route-target-row", index))
        .w_full()
        .items_center()
        .justify_between()
        .gap_3()
        .p_3()
        .rounded(px(8.))
        .border_1()
        .cursor_pointer()
        .border_color(if active {
            theme.primary.opacity(0.45)
        } else {
            theme.border
        })
        .bg(if active {
            theme.primary.opacity(0.1)
        } else {
            extra.card.opacity(0.7)
        })
        .when(complete, |this| this.opacity(0.65))
        .hover(|this| this.bg(theme.muted.opacity(0.3)))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(pill_badge(
            (index + 1).to_string(),
            if kind == "winged-light" {
                theme.primary
            } else {
                theme.secondary
            },
            theme.border,
            if kind == "winged-light" {
                theme.primary_foreground
            } else {
                theme.secondary_foreground
            },
            true,
        ))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            Label::new(name)
                                .text_sm()
                                .font_medium()
                                .text_color(theme.foreground),
                        )
                        .child(pill_badge(
                            kind_label,
                            gpui_kit::transparent_black(),
                            theme.border,
                            theme.muted_foreground,
                            true,
                        ))
                        .when(active, |this| {
                            this.child(pill_badge(
                                "Active",
                                theme.primary,
                                theme.primary,
                                theme.primary_foreground,
                                true,
                            ))
                        }),
                )
                .when(!subtitle.is_empty(), |this| {
                    this.child(
                        Label::new(subtitle)
                            .text_xs()
                            .text_color(theme.muted_foreground),
                    )
                }),
        )
        .child(pill_badge(
            if complete { "Done" } else { "Open" },
            if complete {
                theme.primary
            } else {
                theme.secondary
            },
            theme.border,
            if complete {
                theme.primary_foreground
            } else {
                theme.secondary_foreground
            },
            true,
        ))
}
