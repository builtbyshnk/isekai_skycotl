use gpui_kit::{
    App, IntoElement, ParentElement as _, Styled as _, Window,
    component::{
        ActiveTheme as _, Disableable as _, StyledExt as _, h_flex,
        label::Label,
        separator::Separator,
        slider::{Slider, SliderState},
        switch::Switch,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    domain::{
        events::EventInstance,
        i18n::translate,
        planner::PlannerState,
        settings::{AppSettings, OverlayMode, OverlayPosition},
    },
    theme::SemanticExtraColors,
    ui::{
        SettingsMutator, UiCallback,
        app::render_page_header_with_action,
        components::{card_container, card_header, choice_button},
        overlay::render_overlay_preview_card,
    },
};

pub struct OverlaySliderEntities {
    pub launch_delay: gpui_kit::Entity<SliderState>,
    pub opacity: gpui_kit::Entity<SliderState>,
    pub scale: gpui_kit::Entity<SliderState>,
    pub max_events: gpui_kit::Entity<SliderState>,
    pub corner_radius: gpui_kit::Entity<SliderState>,
    pub mini_map_size: gpui_kit::Entity<SliderState>,
}

pub fn render_overlay_settings_page(
    settings: &AppSettings,
    events: &[EventInstance],
    planner: &PlannerState,
    sliders: &OverlaySliderEntities,
    extra: SemanticExtraColors,
    on_update_settings: UiCallback<SettingsMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let lang = settings.language;

    let mode_options = [
        (
            OverlayMode::Clock,
            "overlay.mode.clock",
            "overlay.mode.clock.description",
        ),
        (
            OverlayMode::Route,
            "overlay.mode.route",
            "overlay.mode.route.description",
        ),
        (
            OverlayMode::MiniMap,
            "overlay.mode.miniMap",
            "overlay.mode.miniMap.description",
        ),
        (
            OverlayMode::ClockRoute,
            "overlay.mode.clockRoute",
            "overlay.mode.clockRoute.description",
        ),
    ];

    let position_options = [
        (OverlayPosition::TopRight, "overlay.position.topRight"),
        (OverlayPosition::TopLeft, "overlay.position.topLeft"),
        (OverlayPosition::BottomRight, "overlay.position.bottomRight"),
        (OverlayPosition::BottomLeft, "overlay.position.bottomLeft"),
    ];

    let detection_note = format!(
        "Detection checks process names only: {}. It does not read game memory, inspect network traffic, modify files, inject code, or automate input. Turn game detection off for no presence behavior.",
        settings.overlay.game_detection.process_names.join(", ")
    );

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            &translate(lang, "nav.overlay"),
            &translate(lang, "overlay.settings.description"),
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
                    div().flex_1().min_w_0().child(
                        card_container(extra, cx)
                            .child(card_header(
                                &translate(lang, "overlay.settings.behavior.title"),
                                Some(&translate(lang, "overlay.settings.behavior.description")),
                                cx,
                            ))
                            .child(
                                v_flex()
                                    .gap_4()
                                    .px_4()
                                    .pb_4()
                                    .child(
                                        div()
                                            .p_3()
                                            .rounded(px(8.))
                                            .border_1()
                                            .border_color(theme.border)
                                            .bg(theme.muted.opacity(0.25))
                                            .child(
                                                Label::new(translate(
                                                    lang,
                                                    "overlay.settings.note",
                                                ))
                                                .text_sm()
                                                .text_color(theme.muted_foreground),
                                            ),
                                    )
                                    .child(setting_switch_row(
                                        "overlay-enable",
                                        &translate(lang, "overlay.enable"),
                                        None,
                                        settings.overlay.enabled,
                                        false,
                                        {
                                            let cb = on_update_settings.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |s| s.overlay.enabled = val),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(Separator::horizontal())
                                    .child(setting_switch_row(
                                        "overlay-game-detect",
                                        &translate(lang, "overlay.enableGameDetection"),
                                        Some(&translate(lang, "overlay.gameDetection.description")),
                                        settings.overlay.game_detection.enabled,
                                        false,
                                        {
                                            let cb = on_update_settings.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |s| {
                                                        s.overlay.game_detection.enabled = val;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(setting_switch_row(
                                        "overlay-show-on-start",
                                        &translate(lang, "overlay.showOnStart"),
                                        Some(&translate(lang, "overlay.showOnStart.description")),
                                        settings.overlay.game_detection.show_overlay_on_start,
                                        !settings.overlay.game_detection.enabled,
                                        {
                                            let cb = on_update_settings.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |s| {
                                                        s.overlay
                                                            .game_detection
                                                            .show_overlay_on_start = val;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(slider_row(
                                        &translate(lang, "overlay.launchDelay"),
                                        &format!(
                                            "{}s",
                                            settings.overlay.game_detection.startup_delay_ms
                                                / 1_000
                                        ),
                                        &sliders.launch_delay,
                                        cx,
                                    ))
                                    .child(setting_switch_row(
                                        "overlay-hide-on-exit",
                                        &translate(lang, "overlay.hideOnExit"),
                                        Some(&translate(lang, "overlay.hideOnExit.description")),
                                        settings.overlay.game_detection.hide_overlay_on_exit,
                                        !settings.overlay.game_detection.enabled,
                                        {
                                            let cb = on_update_settings.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |s| {
                                                        s.overlay
                                                            .game_detection
                                                            .hide_overlay_on_exit = val;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(
                                        div()
                                            .p_3()
                                            .rounded(px(8.))
                                            .border_1()
                                            .border_color(theme.border)
                                            .bg(theme.muted.opacity(0.25))
                                            .child(
                                                Label::new(detection_note)
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground),
                                            ),
                                    )
                                    .child(Separator::horizontal())
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                Label::new(translate(lang, "overlay.layout"))
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(h_flex().flex_wrap().gap_2().children(
                                                mode_options.into_iter().enumerate().map(
                                                    |(idx, (mode, label_key, desc_key))| {
                                                        let cb = on_update_settings.clone();
                                                        choice_button(
                                                            ("overlay-mode", idx),
                                                            &translate(lang, label_key),
                                                            Some(&translate(lang, desc_key)),
                                                            settings.overlay.mode == mode,
                                                            move |window, cx| {
                                                                cb(
                                                                    Box::new(move |s| {
                                                                        s.overlay.mode = mode;
                                                                    }),
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                            cx,
                                                        )
                                                    },
                                                ),
                                            ))
                                            .child(
                                                Label::new(translate(
                                                    lang,
                                                    "overlay.settings.modeCycleHelp",
                                                ))
                                                .text_xs()
                                                .text_color(theme.muted_foreground),
                                            ),
                                    )
                                    .child(setting_switch_row(
                                        "overlay-click-through",
                                        &translate(lang, "overlay.clickThrough"),
                                        None,
                                        settings.overlay.click_through,
                                        false,
                                        {
                                            let cb = on_update_settings.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |s| {
                                                        s.overlay.click_through = val;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                Label::new(translate(lang, "overlay.position"))
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(h_flex().flex_wrap().gap_2().children(
                                                position_options.into_iter().enumerate().map(
                                                    |(idx, (pos, label_key))| {
                                                        let cb = on_update_settings.clone();
                                                        choice_button(
                                                            ("overlay-pos", idx),
                                                            &translate(lang, label_key),
                                                            None,
                                                            settings.overlay.position == pos,
                                                            move |window, cx| {
                                                                cb(
                                                                    Box::new(move |s| {
                                                                        s.overlay.position = pos;
                                                                    }),
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                            cx,
                                                        )
                                                    },
                                                ),
                                            )),
                                    )
                                    .child(slider_row(
                                        &translate(lang, "overlay.opacity"),
                                        &format!(
                                            "{}%",
                                            (settings.overlay.opacity * 100.0).round() as i32
                                        ),
                                        &sliders.opacity,
                                        cx,
                                    ))
                                    .child(slider_row(
                                        &translate(lang, "overlay.scale"),
                                        &format!(
                                            "{}%",
                                            (settings.overlay.scale * 100.0).round() as i32
                                        ),
                                        &sliders.scale,
                                        cx,
                                    ))
                                    .child(slider_row(
                                        &translate(lang, "overlay.clockRows"),
                                        &settings.overlay.max_events.to_string(),
                                        &sliders.max_events,
                                        cx,
                                    ))
                                    .child(slider_row(
                                        &translate(lang, "overlay.cornerRadius"),
                                        &format!("{}px", settings.overlay.corner_radius),
                                        &sliders.corner_radius,
                                        cx,
                                    ))
                                    .child(Separator::horizontal())
                                    .child(slider_row(
                                        &translate(lang, "overlay.miniMapSize"),
                                        &format!("{}px", settings.overlay.mini_map.size),
                                        &sliders.mini_map_size,
                                        cx,
                                    )),
                            ),
                    ),
                )
                .child(div().flex_1().min_w_0().child(render_overlay_preview_card(
                    events, planner, settings, extra, cx,
                ))),
        )
}

pub fn setting_switch_row(
    id: &'static str,
    label: &str,
    description: Option<&str>,
    checked: bool,
    disabled: bool,
    on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let mut sw = Switch::new(id).checked(checked).disabled(disabled);
    if !disabled {
        sw = sw.on_change(on_change);
    }

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    Label::new(label.to_string())
                        .text_sm()
                        .font_medium()
                        .text_color(theme.foreground),
                )
                .when_some(description, |this, desc| {
                    this.child(
                        Label::new(desc.to_string())
                            .text_xs()
                            .text_color(theme.muted_foreground),
                    )
                }),
        )
        .child(sw)
}

fn slider_row(
    label: &str,
    display: &str,
    state: &gpui_kit::Entity<SliderState>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .gap_2()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    Label::new(label.to_string())
                        .text_sm()
                        .font_medium()
                        .text_color(theme.foreground),
                )
                .child(
                    Label::new(display.to_string())
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.muted_foreground),
                ),
        )
        .child(Slider::new(state))
}
