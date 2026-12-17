use gpui_kit::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, StyledImage as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        label::Label,
        v_flex,
    },
    div, img,
    prelude::FluentBuilder as _,
    px, relative,
};
use serde_json::Value;

use crate::{
    domain::{
        planner::{
            PlannerState, candle_group_key, reset_candle_run_progress, set_active_candle_run,
            toggle_candle_group_complete,
        },
        skygame::{count_candle_group_wax, sky_game_data, string_field},
    },
    theme::SemanticExtraColors,
    ui::{
        PlannerMutator, UiAction, UiCallback,
        app::render_page_header_with_action,
        components::{card_container, card_header, pill_badge},
    },
};

#[derive(Debug, Clone)]
pub struct CandleMapViewerState {
    pub open: bool,
    pub scale: f32,
}

pub type CandleViewerMutator = Box<dyn FnOnce(&mut CandleMapViewerState)>;

impl Default for CandleMapViewerState {
    fn default() -> Self {
        Self {
            open: false,
            scale: 1.0,
        }
    }
}

pub fn render_candle_runs_page(
    planner: &PlannerState,
    viewer: &CandleMapViewerState,
    extra: SemanticExtraColors,
    on_update_planner: UiCallback<PlannerMutator>,
    on_viewer_action: UiCallback<CandleViewerMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let data = sky_game_data();
    let runs = data.candle_runs();
    let selected_run_guid = planner.candle_run.active_run_guid.clone().or_else(|| {
        runs.first()
            .and_then(|run| string_field(run, "guid").map(str::to_string))
    });

    let selected_run = selected_run_guid
        .as_deref()
        .and_then(|guid| data.candle_run(guid));
    let groups = selected_run
        .as_ref()
        .and_then(|run| run["groups"].as_array())
        .cloned()
        .unwrap_or_default();

    let run_guid_str = selected_run_guid.as_deref().unwrap_or("");
    let total_wax: i64 = groups.iter().map(count_candle_group_wax).sum();
    let completed_groups = groups
        .iter()
        .enumerate()
        .filter(|(idx, group)| {
            let key = candle_group_key(
                run_guid_str,
                string_field(group, "name").unwrap_or(""),
                *idx,
            );
            planner.candle_run.completed_groups.get(&key).copied() == Some(true)
        })
        .count();
    let completed_wax: i64 = groups
        .iter()
        .enumerate()
        .filter(|(idx, group)| {
            let key = candle_group_key(
                run_guid_str,
                string_field(group, "name").unwrap_or(""),
                *idx,
            );
            planner.candle_run.completed_groups.get(&key).copied() == Some(true)
        })
        .map(|(_, group)| count_candle_group_wax(group))
        .sum();
    let ratio = if groups.is_empty() {
        0.0
    } else {
        completed_groups as f32 / groups.len() as f32
    };

    let reset_btn = Button::new("candle-reset-today")
        .secondary()
        .icon(Icon::new(IconName::RefreshCw).size_4())
        .label("Reset today")
        .on_click({
            let cb = on_update_planner.clone();
            move |_, window, cx| cb(Box::new(reset_candle_run_progress), window, cx)
        });

    let image_url = selected_run
        .as_ref()
        .and_then(|run| string_field(run, "imageUrl"))
        .unwrap_or("")
        .to_string();
    let run_name = selected_run
        .as_ref()
        .and_then(|run| string_field(run, "name"))
        .unwrap_or("No candle run selected")
        .to_string();

    div()
        .relative()
        .w_full()
        .child(
            v_flex()
                .w_full()
                .child(render_page_header_with_action(
                    "Candle Run",
                    "Daily wax route progress from bundled Sky candle map data.",
                    Some(reset_btn.into_any_element()),
                    cx,
                ))
                .child(
                    h_flex()
                        .w_full()
                        .items_start()
                        .gap_4()
                        .p_5()
                        .child(
                            div().w(px(340.)).flex_shrink_0().child(
                                card_container(extra, cx)
                                    .child(card_header(
                                        "Runs",
                                        Some(&format!("{} candle maps available.", runs.len())),
                                        cx,
                                    ))
                                    .child(v_flex().gap_2().px_4().pb_4().children(
                                        runs.iter().enumerate().map(|(idx, run)| {
                                            let guid = string_field(run, "guid")
                                                .unwrap_or("")
                                                .to_string();
                                            let name = string_field(run, "name")
                                                .unwrap_or("Run")
                                                .to_string();
                                            let group_count =
                                                run["groupCount"].as_u64().unwrap_or(0);
                                            let wax_count = run["waxCount"].as_i64().unwrap_or(0);
                                            let active = selected_run_guid.as_deref()
                                                == Some(guid.as_str());
                                            let done_groups = data
                                                .candle_run(&guid)
                                                .and_then(|full| full["groups"].as_array().cloned())
                                                .map(|gs| {
                                                    gs.iter()
                                                        .enumerate()
                                                        .filter(|(g_idx, g)| {
                                                            let k = candle_group_key(
                                                                &guid,
                                                                string_field(g, "name")
                                                                    .unwrap_or(""),
                                                                *g_idx,
                                                            );
                                                            planner
                                                                .candle_run
                                                                .completed_groups
                                                                .get(&k)
                                                                .copied()
                                                                == Some(true)
                                                        })
                                                        .count()
                                                })
                                                .unwrap_or(0);

                                            let cb = on_update_planner.clone();
                                            div()
                                                .id(("candle-run-btn", idx))
                                                .w_full()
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
                                                    extra.card.opacity(0.75)
                                                })
                                                .hover(|this| this.bg(theme.muted.opacity(0.3)))
                                                .on_click(move |_, window, cx| {
                                                    let run_id = guid.clone();
                                                    cb(
                                                        Box::new(move |p| {
                                                            set_active_candle_run(p, run_id);
                                                        }),
                                                        window,
                                                        cx,
                                                    );
                                                })
                                                .child(
                                                    v_flex()
                                                        .gap_1()
                                                        .child(
                                                            h_flex()
                                                                .w_full()
                                                                .items_center()
                                                                .justify_between()
                                                                .gap_2()
                                                                .child(
                                                                    Label::new(name)
                                                                        .text_sm()
                                                                        .font_medium()
                                                                        .text_color(theme.foreground),
                                                                )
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
                                                        .child(
                                                            h_flex()
                                                                .gap_2()
                                                                .child(
                                                                    Label::new(format!(
                                                                        "{done_groups}/{group_count} groups"
                                                                    ))
                                                                    .text_xs()
                                                                    .text_color(theme.muted_foreground),
                                                                )
                                                                .child(
                                                                    Label::new(format!(
                                                                        "{wax_count} wax"
                                                                    ))
                                                                    .text_xs()
                                                                    .text_color(theme.muted_foreground),
                                                                ),
                                                        ),
                                                )
                                        }),
                                    )),
                            ),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_4()
                                .child(
                                    card_container(extra, cx)
                                        .overflow_hidden()
                                        .when(!image_url.is_empty(), |this| {
                                            let open_viewer = on_viewer_action.clone();
                                            this.child(
                                                div()
                                                    .id("candle-map-preview")
                                                    .relative()
                                                    .w_full()
                                                    .h(px(260.))
                                                    .bg(theme.muted)
                                                    .cursor_pointer()
                                                    .on_click(move |_, window, cx| {
                                                        open_viewer(
                                                            Box::new(|v| {
                                                                v.open = true;
                                                                v.scale = 1.0;
                                                            }),
                                                            window,
                                                            cx,
                                                        );
                                                    })
                                                    .child(
                                                        img(image_url.clone())
                                                            .w_full()
                                                            .h_full()
                                                            .object_fit(gpui_kit::ObjectFit::Cover),
                                                    )
                                                    .child(
                                                        h_flex()
                                                            .absolute()
                                                            .right_3()
                                                            .bottom_3()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .px_2p5()
                                                            .py_1()
                                                            .rounded(px(6.))
                                                            .bg(theme.background.opacity(0.85))
                                                            .border_1()
                                                            .border_color(theme.border)
                                                            .child(
                                                                Icon::new(IconName::Maximize2)
                                                                    .size_3p5()
                                                                    .text_color(theme.foreground),
                                                            )
                                                            .child(
                                                                Label::new("View full map")
                                                                    .text_xs()
                                                                    .font_medium()
                                                                    .text_color(theme.foreground),
                                                            ),
                                                    ),
                                            )
                                        })
                                        .child(card_header(
                                            &run_name,
                                            Some(&format!(
                                                "{completed_groups} of {} groups complete today.",
                                                groups.len()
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
                                                        .child(stat_box(
                                                            "Groups",
                                                            &format!(
                                                                "{completed_groups}/{}",
                                                                groups.len()
                                                            ),
                                                            cx,
                                                        ))
                                                        .child(stat_box(
                                                            "Wax",
                                                            &format!("{completed_wax}/{total_wax}"),
                                                            cx,
                                                        ))
                                                        .child(stat_box(
                                                            "Session",
                                                            &planner.candle_run.session_date,
                                                            cx,
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .h_2()
                                                        .overflow_hidden()
                                                        .rounded_full()
                                                        .bg(theme.muted)
                                                        .child(
                                                            div()
                                                                .h_full()
                                                                .w(relative(ratio))
                                                                .bg(theme.primary),
                                                        ),
                                                ),
                                        ),
                                )
                                .child(
                                    card_container(extra, cx)
                                        .child(card_header(
                                            "Candle Groups",
                                            Some("Mark groups as you collect them during today's run."),
                                            cx,
                                        ))
                                        .child(v_flex().gap_2().px_4().pb_4().children(
                                            groups.iter().enumerate().map(|(idx, group)| {
                                                let g_name = string_field(group, "name")
                                                    .unwrap_or("Group")
                                                    .to_string();
                                                let key = candle_group_key(
                                                    run_guid_str,
                                                    &g_name,
                                                    idx,
                                                );
                                                let complete = planner
                                                    .candle_run
                                                    .completed_groups
                                                    .get(&key)
                                                    .copied()
                                                    == Some(true);
                                                let cb = on_update_planner.clone();
                                                render_candle_group_row(
                                                    idx,
                                                    group,
                                                    complete,
                                                    extra,
                                                    rc_action(move |window, cx| {
                                                        let k = key.clone();
                                                        cb(
                                                            Box::new(move |p| {
                                                                toggle_candle_group_complete(p, &k);
                                                            }),
                                                            window,
                                                            cx,
                                                        );
                                                    }),
                                                    cx,
                                                )
                                            }),
                                        )),
                                ),
                        ),
                ),
        )
        .when(viewer.open && !image_url.is_empty(), |this| {
            let zoom_in = on_viewer_action.clone();
            let zoom_out = on_viewer_action.clone();
            let reset_zoom = on_viewer_action.clone();
            let close_viewer = on_viewer_action.clone();
            let display_w = 840.0 * viewer.scale;
            let display_h = 560.0 * viewer.scale;

            this.child(
                v_flex()
                    .id("candle-map-lightbox")
                    .absolute()
                    .inset_0()
                    .bg(gpui_kit::black().opacity(0.85))
                    .p_6()
                    .gap_3()
                    .items_center()
                    .justify_center()
                    .child(
                        h_flex()
                            .w_full()
                            .max_w(px(1100.))
                            .items_center()
                            .justify_between()
                            .child(
                                Label::new(run_name.clone())
                                    .text_base()
                                    .font_semibold()
                                    .text_color(gpui_kit::white()),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        Button::new("map-zoom-out")
                                            .secondary()
                                            .icon(Icon::new(IconName::ZoomOut).size_4())
                                            .on_click(move |_, window, cx| {
                                                zoom_out(
                                                    Box::new(|v| {
                                                        v.scale = (v.scale - 0.5).clamp(1.0, 4.0);
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                                    .child(
                                        Button::new("map-zoom-reset")
                                            .secondary()
                                            .label(format!("{}%", (viewer.scale * 100.0).round() as i32))
                                            .on_click(move |_, window, cx| {
                                                reset_zoom(
                                                    Box::new(|v| v.scale = 1.0),
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                                    .child(
                                        Button::new("map-zoom-in")
                                            .secondary()
                                            .icon(Icon::new(IconName::ZoomIn).size_4())
                                            .on_click(move |_, window, cx| {
                                                zoom_in(
                                                    Box::new(|v| {
                                                        v.scale = (v.scale + 0.5).clamp(1.0, 4.0);
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                                    .child(
                                        Button::new("map-close")
                                            .secondary()
                                            .icon(Icon::new(IconName::X).size_4())
                                            .on_click(move |_, window, cx| {
                                                close_viewer(
                                                    Box::new(|v| v.open = false),
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .max_w(px(1100.))
                            .max_h(px(680.))
                            .overflow_hidden()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.background)
                            .child(
                                img(image_url)
                                    .w(px(display_w))
                                    .h(px(display_h))
                                    .object_fit(gpui_kit::ObjectFit::Contain),
                            ),
                    ),
            )
        })
}

fn rc_action(f: impl Fn(&mut gpui_kit::Window, &mut App) + 'static) -> UiAction {
    std::rc::Rc::new(f)
}

fn stat_box(label: &str, value: &str, cx: &App) -> impl IntoElement {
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

fn render_candle_group_row(
    index: usize,
    group: &Value,
    complete: bool,
    extra: SemanticExtraColors,
    on_toggle: UiAction,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let name = string_field(group, "name").unwrap_or("Group").to_string();
    let candles = group["candles"].as_array().map_or(0, Vec::len);
    let wax = count_candle_group_wax(group);
    let desc = group["candles"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|c| string_field(c, "description"))
                .filter(|s| !s.is_empty())
                .take(2)
                .collect::<Vec<_>>()
                .join(" - ")
        })
        .unwrap_or_default();
    let subtitle = if desc.is_empty() {
        "Standard candle group".to_string()
    } else {
        desc
    };

    let mut action_btn = Button::new(("candle-group-toggle", index))
        .icon(Icon::new(if complete {
            IconName::Check
        } else {
            IconName::Flame
        }))
        .label(if complete { "Done" } else { "Mark" })
        .on_click(move |_, window, cx| on_toggle(window, cx));
    action_btn = if complete {
        action_btn.primary()
    } else {
        action_btn.secondary()
    };

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_3()
        .p_3()
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border)
        .bg(extra.card.opacity(0.7))
        .when(complete, |this| this.opacity(0.65))
        .child(pill_badge(
            (index + 1).to_string(),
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
                            format!("{candles} spots"),
                            gpui_kit::transparent_black(),
                            theme.border,
                            theme.muted_foreground,
                            true,
                        ))
                        .child(pill_badge(
                            format!("{wax} wax"),
                            gpui_kit::transparent_black(),
                            theme.border,
                            theme.muted_foreground,
                            true,
                        )),
                )
                .child(
                    Label::new(subtitle)
                        .text_xs()
                        .text_color(theme.muted_foreground),
                ),
        )
        .child(action_btn)
}
