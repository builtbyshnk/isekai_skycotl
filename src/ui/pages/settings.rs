use gpui_kit::{
    App, Entity, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _,
    component::{
        ActiveTheme as _, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        label::Label,
        select::{SearchableVec, Select, SelectState},
        separator::Separator,
        tab::{Tab, TabBar},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    domain::{
        events::EVENT_DEFINITIONS,
        i18n::{locale_info, translate},
        settings::{AccentColor, AppSettings, AppThemeMode, FontFamily},
        sky_time::detect_local_time_zone,
    },
    theme::{SemanticExtraColors, accent_palette},
    ui::{
        SettingsMutator, UiCallback,
        app::{SettingsTab, render_page_header_with_action},
        components::{LabeledOption, card_container, card_header, choice_button, pill_badge},
        pages::overlay_settings::setting_switch_row,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyField {
    ToggleOverlay,
    ShowMainWindow,
    CycleOverlayMode,
    NextRouteTarget,
    PreviousRouteTarget,
    ToggleRouteTargetComplete,
    ToggleMiniMapExpanded,
}

impl HotkeyField {
    pub fn label_key(self) -> &'static str {
        match self {
            Self::ToggleOverlay => "hotkeys.toggleOverlay.label",
            Self::ShowMainWindow => "hotkeys.showMainWindow.label",
            Self::CycleOverlayMode => "hotkeys.cycleOverlayMode.label",
            Self::NextRouteTarget => "hotkeys.nextRouteTarget.label",
            Self::PreviousRouteTarget => "hotkeys.previousRouteTarget.label",
            Self::ToggleRouteTargetComplete => "hotkeys.toggleRouteTargetComplete.label",
            Self::ToggleMiniMapExpanded => "hotkeys.toggleMiniMapExpanded.label",
        }
    }

    pub fn desc_key(self) -> &'static str {
        match self {
            Self::ToggleOverlay => "hotkeys.toggleOverlay.description",
            Self::ShowMainWindow => "hotkeys.showMainWindow.description",
            Self::CycleOverlayMode => "hotkeys.cycleOverlayMode.description",
            Self::NextRouteTarget => "hotkeys.nextRouteTarget.description",
            Self::PreviousRouteTarget => "hotkeys.previousRouteTarget.description",
            Self::ToggleRouteTargetComplete => "hotkeys.toggleRouteTargetComplete.description",
            Self::ToggleMiniMapExpanded => "hotkeys.toggleMiniMapExpanded.description",
        }
    }

    pub fn get(self, settings: &AppSettings) -> &str {
        match self {
            Self::ToggleOverlay => &settings.hotkeys.toggle_overlay,
            Self::ShowMainWindow => &settings.hotkeys.show_main_window,
            Self::CycleOverlayMode => &settings.hotkeys.cycle_overlay_mode,
            Self::NextRouteTarget => &settings.hotkeys.next_route_target,
            Self::PreviousRouteTarget => &settings.hotkeys.previous_route_target,
            Self::ToggleRouteTargetComplete => &settings.hotkeys.toggle_route_target_complete,
            Self::ToggleMiniMapExpanded => &settings.hotkeys.toggle_mini_map_expanded,
        }
    }

    pub fn set(self, settings: &mut AppSettings, value: String) {
        match self {
            Self::ToggleOverlay => settings.hotkeys.toggle_overlay = value,
            Self::ShowMainWindow => settings.hotkeys.show_main_window = value,
            Self::CycleOverlayMode => settings.hotkeys.cycle_overlay_mode = value,
            Self::NextRouteTarget => settings.hotkeys.next_route_target = value,
            Self::PreviousRouteTarget => settings.hotkeys.previous_route_target = value,
            Self::ToggleRouteTargetComplete => {
                settings.hotkeys.toggle_route_target_complete = value
            }
            Self::ToggleMiniMapExpanded => settings.hotkeys.toggle_mini_map_expanded = value,
        }
    }
}

pub struct SettingsSelectEntities {
    pub language: Entity<SelectState<SearchableVec<LabeledOption>>>,
    pub timezone: Entity<SelectState<SearchableVec<LabeledOption>>>,
}

pub fn build_language_options() -> Vec<LabeledOption> {
    crate::domain::i18n::SUPPORTED_LOCALES
        .iter()
        .map(|loc| {
            LabeledOption::new(
                loc.tag,
                format!("{} ({})", loc.native_name, loc.english_name),
            )
        })
        .collect()
}

pub fn build_timezone_options(selected: &str) -> Vec<LabeledOption> {
    let mut zones = vec![
        detect_local_time_zone(),
        "UTC".to_string(),
        "America/Los_Angeles".to_string(),
        "America/Denver".to_string(),
        "America/Chicago".to_string(),
        "America/New_York".to_string(),
        "America/Sao_Paulo".to_string(),
        "Europe/London".to_string(),
        "Europe/Paris".to_string(),
        "Europe/Berlin".to_string(),
        "Europe/Moscow".to_string(),
        "Asia/Dubai".to_string(),
        "Asia/Kolkata".to_string(),
        "Asia/Jakarta".to_string(),
        "Asia/Shanghai".to_string(),
        "Asia/Tokyo".to_string(),
        "Asia/Seoul".to_string(),
        "Australia/Sydney".to_string(),
    ];
    if !zones.iter().any(|z| z == selected) {
        zones.insert(0, selected.to_string());
    }
    zones.sort();
    zones.dedup();
    zones
        .into_iter()
        .map(|tz| LabeledOption::new(tz.clone(), tz))
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn render_settings_page(
    settings: &AppSettings,
    active_tab: SettingsTab,
    hotkey_error: &str,
    capturing_hotkey: Option<HotkeyField>,
    selects: &SettingsSelectEntities,
    extra: SemanticExtraColors,
    on_tab_change: UiCallback<SettingsTab>,
    on_update_settings: UiCallback<SettingsMutator>,
    on_start_capture: UiCallback<Option<HotkeyField>>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let lang = settings.language;
    let enabled_events = EVENT_DEFINITIONS
        .iter()
        .filter(|def| settings.events.get(def.id).copied() != Some(false))
        .count();

    let header_badges = h_flex()
        .gap_2()
        .child(pill_badge(
            settings.appearance.accent_color.label(),
            theme.secondary,
            theme.border,
            theme.secondary_foreground,
            true,
        ))
        .child(pill_badge(
            format!("{enabled_events}/{} events", EVENT_DEFINITIONS.len()),
            gpui_kit::transparent_black(),
            theme.border,
            theme.muted_foreground,
            true,
        ));

    let tabs = [
        SettingsTab::Appearance,
        SettingsTab::Events,
        SettingsTab::Hotkeys,
        SettingsTab::Time,
    ];
    let selected_tab_idx = tabs.iter().position(|t| *t == active_tab).unwrap_or(0);

    div()
        .relative()
        .w_full()
        .child(
            v_flex()
                .w_full()
                .child(render_page_header_with_action(
                    &translate(lang, "nav.settings"),
                    &translate(lang, "settings.actionDescription"),
                    Some(header_badges.into_any_element()),
                    cx,
                ))
                .child(
                    v_flex()
                        .gap_4()
                        .p_5()
                        .child(
                            v_flex()
                                .gap_3()
                                .pb_4()
                                .border_b_1()
                                .border_color(theme.border)
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .child(
                                            Label::new(translate(lang, "settings.preferences"))
                                                .text_sm()
                                                .font_semibold()
                                                .text_color(theme.foreground),
                                        )
                                        .child(
                                            Label::new(format!(
                                                "{} / {}",
                                                settings.display.local_time_zone,
                                                settings.display.time_format
                                            ))
                                            .text_xs()
                                            .text_color(theme.muted_foreground),
                                        ),
                                )
                                .child(
                                    TabBar::new("settings-tabs")
                                        .selected_index(selected_tab_idx)
                                        .on_click(move |idx, window, cx| {
                                            if let Some(tab) = tabs.get(*idx) {
                                                on_tab_change(*tab, window, cx);
                                            }
                                        })
                                        .child(Tab::new().label(translate(
                                            lang,
                                            "settings.appearance.title",
                                        )))
                                        .child(Tab::new().label(translate(
                                            lang,
                                            "settings.tab.events",
                                        )))
                                        .child(Tab::new().label(translate(
                                            lang,
                                            "settings.tab.hotkeys",
                                        )))
                                        .child(Tab::new().label(translate(
                                            lang,
                                            "settings.tab.time",
                                        ))),
                                ),
                        )
                        .child(match active_tab {
                            SettingsTab::Appearance => render_appearance_tab(
                                settings,
                                selects,
                                extra,
                                on_update_settings,
                                cx,
                            )
                            .into_any_element(),
                            SettingsTab::Events => {
                                render_events_tab(settings, extra, on_update_settings, cx)
                                    .into_any_element()
                            }
                            SettingsTab::Hotkeys => render_hotkeys_tab(
                                settings,
                                hotkey_error,
                                extra,
                                on_start_capture.clone(),
                                cx,
                            )
                            .into_any_element(),
                            SettingsTab::Time => {
                                render_time_tab(settings, selects, extra, on_update_settings, cx)
                                    .into_any_element()
                            }
                        }),
                ),
        )
        .when_some(capturing_hotkey, |this, field| {
            let cancel_cb = on_start_capture;
            let current = field.get(settings).to_string();
            let label = translate(lang, field.label_key());

            this.child(
                div()
                    .id("hotkey-capture-backdrop")
                    .absolute()
                    .inset_0()
                    .bg(gpui_kit::black().opacity(0.6))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        card_container(extra, cx)
                            .max_w(px(420.))
                            .p_5()
                            .gap_3()
                            .child(
                                Label::new(format!("Set hotkey: {label}"))
                                    .text_base()
                                    .font_semibold()
                                    .text_color(theme.foreground),
                            )
                            .child(
                                Label::new(
                                    "Press any key combination (e.g. Shift+F8, Ctrl+Alt+K). Press Escape to cancel.",
                                )
                                .text_xs()
                                .text_color(theme.muted_foreground),
                            )
                            .child(
                                h_flex()
                                    .items_center()
                                    .justify_between()
                                    .p_3()
                                    .rounded(px(8.))
                                    .border_1()
                                    .border_color(theme.border)
                                    .bg(theme.muted.opacity(0.3))
                                    .child(
                                        Label::new("Current shortcut")
                                            .text_xs()
                                            .text_color(theme.muted_foreground),
                                    )
                                    .child(pill_badge(
                                        current,
                                        theme.secondary,
                                        theme.border,
                                        theme.secondary_foreground,
                                        true,
                                    )),
                            )
                            .child(
                                h_flex().justify_end().child(
                                    Button::new("hotkey-cancel")
                                        .secondary()
                                        .label("Cancel")
                                        .on_click(move |_, window, cx| {
                                            cancel_cb(None, window, cx);
                                        }),
                                ),
                            ),
                    ),
            )
        })
}

fn render_appearance_tab(
    settings: &AppSettings,
    selects: &SettingsSelectEntities,
    extra: SemanticExtraColors,
    on_update_settings: UiCallback<SettingsMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let lang = settings.language;

    let theme_modes = [
        (
            AppThemeMode::Dark,
            "settings.theme.dark.label",
            "settings.theme.dark.description",
        ),
        (
            AppThemeMode::Light,
            "settings.theme.light.label",
            "settings.theme.light.description",
        ),
        (
            AppThemeMode::System,
            "common.system",
            "settings.theme.system.description",
        ),
    ];

    h_flex()
        .w_full()
        .items_start()
        .gap_4()
        .child(
            div().flex_1().min_w_0().child(
                card_container(extra, cx)
                    .child(card_header(
                        &translate(lang, "settings.appearance.title"),
                        Some(&translate(lang, "settings.appearance.description")),
                        cx,
                    ))
                    .child(
                        v_flex()
                            .gap_4()
                            .px_4()
                            .pb_4()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        Label::new(translate(lang, "settings.info.theme"))
                                            .text_sm()
                                            .font_medium()
                                            .text_color(theme.foreground),
                                    )
                                    .child(h_flex().flex_wrap().gap_2().children(
                                        theme_modes.into_iter().enumerate().map(
                                            |(idx, (mode, label_key, desc_key))| {
                                                let cb = on_update_settings.clone();
                                                choice_button(
                                                    ("set-theme", idx),
                                                    &translate(lang, label_key),
                                                    Some(&translate(lang, desc_key)),
                                                    settings.theme == mode,
                                                    move |window, cx| {
                                                        cb(
                                                            Box::new(move |s| s.theme = mode),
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
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        Label::new(translate(lang, "settings.accentColor"))
                                            .text_sm()
                                            .font_medium()
                                            .text_color(theme.foreground),
                                    )
                                    .child(h_flex().flex_wrap().gap_2().children(
                                        AccentColor::ALL.into_iter().enumerate().map(
                                            |(idx, accent)| {
                                                let selected =
                                                    settings.appearance.accent_color == accent;
                                                let swatch = accent_palette(accent).swatch;
                                                let cb = on_update_settings.clone();
                                                div()
                                                    .id(("set-accent", idx))
                                                    .px_3()
                                                    .py_2()
                                                    .rounded(px(8.))
                                                    .border_1()
                                                    .cursor_pointer()
                                                    .border_color(if selected {
                                                        theme.primary
                                                    } else {
                                                        theme.border
                                                    })
                                                    .bg(if selected {
                                                        theme.primary.opacity(0.14)
                                                    } else {
                                                        theme.muted.opacity(0.35)
                                                    })
                                                    .on_click(move |_, window, cx| {
                                                        cb(
                                                            Box::new(move |s| {
                                                                s.appearance.accent_color = accent;
                                                            }),
                                                            window,
                                                            cx,
                                                        );
                                                    })
                                                    .child(
                                                        h_flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .child(
                                                                div()
                                                                    .size_3()
                                                                    .rounded_full()
                                                                    .bg(swatch),
                                                            )
                                                            .child(
                                                                Label::new(accent.label())
                                                                    .text_xs()
                                                                    .font_semibold()
                                                                    .text_color(theme.foreground),
                                                            ),
                                                    )
                                            },
                                        ),
                                    )),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        Label::new(translate(lang, "settings.interfaceFont"))
                                            .text_sm()
                                            .font_medium()
                                            .text_color(theme.foreground),
                                    )
                                    .child(h_flex().flex_wrap().gap_2().children(
                                        FontFamily::ALL.into_iter().enumerate().map(
                                            |(idx, font)| {
                                                let cb = on_update_settings.clone();
                                                choice_button(
                                                    ("set-font", idx),
                                                    font.label(),
                                                    None,
                                                    settings.appearance.font_family == font,
                                                    move |window, cx| {
                                                        cb(
                                                            Box::new(move |s| {
                                                                s.appearance.font_family = font;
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
                            .child(Separator::horizontal())
                            .child(
                                v_flex()
                                    .gap_1p5()
                                    .child(
                                        Label::new(translate(lang, "common.language"))
                                            .text_sm()
                                            .font_medium()
                                            .text_color(theme.foreground),
                                    )
                                    .child(Select::new(&selects.language))
                                    .child(
                                        Label::new(translate(
                                            lang,
                                            "settings.language.description",
                                        ))
                                        .text_xs()
                                        .text_color(theme.muted_foreground),
                                    ),
                            ),
                    ),
            ),
        )
        .child(
            div().w(px(320.)).flex_shrink_0().child(
                card_container(extra, cx)
                    .child(card_header(
                        &translate(lang, "settings.currentStyle.title"),
                        Some(&translate(lang, "settings.currentStyle.description")),
                        cx,
                    ))
                    .child(
                        v_flex()
                            .gap_2p5()
                            .px_4()
                            .pb_4()
                            .child(style_info_row(
                                &translate(lang, "settings.info.theme"),
                                match settings.theme {
                                    AppThemeMode::Dark => "Dark",
                                    AppThemeMode::Light => "Light",
                                    AppThemeMode::System => "System",
                                },
                                cx,
                            ))
                            .child(style_info_row(
                                &translate(lang, "settings.info.accent"),
                                settings.appearance.accent_color.label(),
                                cx,
                            ))
                            .child(style_info_row(
                                &translate(lang, "settings.info.font"),
                                settings.appearance.font_family.label(),
                                cx,
                            ))
                            .child(style_info_row(
                                &translate(lang, "common.language"),
                                locale_info(lang).native_name,
                                cx,
                            )),
                    ),
            ),
        )
}

fn render_events_tab(
    settings: &AppSettings,
    extra: SemanticExtraColors,
    on_update_settings: UiCallback<SettingsMutator>,
    cx: &App,
) -> impl IntoElement {
    let lang = settings.language;

    card_container(extra, cx)
        .child(card_header(
            &translate(lang, "settings.events.title"),
            Some(&translate(lang, "settings.events.description")),
            cx,
        ))
        .child(
            v_flex()
                .gap_3()
                .px_4()
                .pb_4()
                .children(EVENT_DEFINITIONS.iter().enumerate().map(|(idx, def)| {
                    let checked = settings.events.get(def.id).copied() != Some(false);
                    let cb = on_update_settings.clone();
                    let id_str = def.id;
                    setting_switch_row(
                        match idx {
                            0 => "evt-0",
                            1 => "evt-1",
                            2 => "evt-2",
                            3 => "evt-3",
                            4 => "evt-4",
                            5 => "evt-5",
                            6 => "evt-6",
                            _ => "evt-7",
                        },
                        def.title,
                        def.location,
                        checked,
                        false,
                        move |val, window, cx| {
                            let next = *val;
                            cb(
                                Box::new(move |s| {
                                    s.events.insert(id_str.to_string(), next);
                                }),
                                window,
                                cx,
                            );
                        },
                        cx,
                    )
                })),
        )
}

fn render_hotkeys_tab(
    settings: &AppSettings,
    hotkey_error: &str,
    extra: SemanticExtraColors,
    on_start_capture: UiCallback<Option<HotkeyField>>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let lang = settings.language;
    let fields = [
        HotkeyField::ToggleOverlay,
        HotkeyField::ShowMainWindow,
        HotkeyField::CycleOverlayMode,
        HotkeyField::NextRouteTarget,
        HotkeyField::PreviousRouteTarget,
        HotkeyField::ToggleRouteTargetComplete,
        HotkeyField::ToggleMiniMapExpanded,
    ];

    card_container(extra, cx)
        .child(card_header(
            &translate(lang, "settings.hotkeys.title"),
            Some(&translate(lang, "settings.hotkeys.description")),
            cx,
        ))
        .child(
            v_flex()
                .gap_3()
                .px_4()
                .pb_4()
                .when(!hotkey_error.is_empty(), |this| {
                    this.child(
                        div()
                            .p_3()
                            .rounded(px(8.))
                            .border_1()
                            .border_color(theme.danger.opacity(0.4))
                            .bg(theme.danger.opacity(0.1))
                            .child(
                                Label::new(hotkey_error.to_string())
                                    .text_xs()
                                    .text_color(theme.danger),
                            ),
                    )
                })
                .children(fields.into_iter().enumerate().map(|(idx, field)| {
                    let cb = on_start_capture.clone();
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .p_3()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.muted.opacity(0.2))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    Label::new(translate(lang, field.label_key()))
                                        .text_sm()
                                        .font_medium()
                                        .text_color(theme.foreground),
                                )
                                .child(
                                    Label::new(translate(lang, field.desc_key()))
                                        .text_xs()
                                        .text_color(theme.muted_foreground),
                                ),
                        )
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(pill_badge(
                                    field.get(settings).to_string(),
                                    theme.secondary,
                                    theme.border,
                                    theme.secondary_foreground,
                                    true,
                                ))
                                .child(
                                    Button::new(("hotkey-edit", idx))
                                        .secondary()
                                        .small()
                                        .label("Edit")
                                        .on_click(move |_, window, cx| {
                                            cb(Some(field), window, cx);
                                        }),
                                ),
                        )
                })),
        )
}

fn render_time_tab(
    settings: &AppSettings,
    selects: &SettingsSelectEntities,
    extra: SemanticExtraColors,
    on_update_settings: UiCallback<SettingsMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let lang = settings.language;

    let formats = [
        (
            "system",
            "common.system",
            "settings.time.formatSystem.description",
        ),
        (
            "12h",
            "settings.time.format12",
            "settings.time.format12.description",
        ),
        (
            "24h",
            "settings.time.format24",
            "settings.time.format24.description",
        ),
    ];

    h_flex()
        .w_full()
        .items_start()
        .gap_4()
        .child(
            div().flex_1().min_w_0().child(
                card_container(extra, cx)
                    .child(card_header(
                        &translate(lang, "settings.time.title"),
                        Some(&translate(lang, "settings.time.description")),
                        cx,
                    ))
                    .child(
                        v_flex()
                            .gap_4()
                            .px_4()
                            .pb_4()
                            .child(setting_switch_row(
                                "time-show-sky",
                                &translate(lang, "settings.time.showSky"),
                                Some(&translate(lang, "settings.time.showSky.description")),
                                settings.display.show_sky_time,
                                false,
                                {
                                    let cb = on_update_settings.clone();
                                    move |val, window, cx| {
                                        let next = *val;
                                        cb(
                                            Box::new(move |s| s.display.show_sky_time = next),
                                            window,
                                            cx,
                                        );
                                    }
                                },
                                cx,
                            ))
                            .child(setting_switch_row(
                                "time-show-local",
                                &translate(lang, "settings.time.showLocal"),
                                Some(&translate(lang, "settings.time.showLocal.description")),
                                settings.display.show_local_time,
                                false,
                                {
                                    let cb = on_update_settings.clone();
                                    move |val, window, cx| {
                                        let next = *val;
                                        cb(
                                            Box::new(move |s| s.display.show_local_time = next),
                                            window,
                                            cx,
                                        );
                                    }
                                },
                                cx,
                            ))
                            .child(Separator::horizontal())
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(
                                        Label::new(translate(lang, "settings.time.format"))
                                            .text_sm()
                                            .font_medium()
                                            .text_color(theme.foreground),
                                    )
                                    .child(h_flex().flex_wrap().gap_2().children(
                                        formats.into_iter().enumerate().map(
                                            |(idx, (fmt, label_key, desc_key))| {
                                                let cb = on_update_settings.clone();
                                                choice_button(
                                                    ("time-fmt", idx),
                                                    &translate(lang, label_key),
                                                    Some(&translate(lang, desc_key)),
                                                    settings.display.time_format == fmt,
                                                    move |window, cx| {
                                                        cb(
                                                            Box::new(move |s| {
                                                                s.display.time_format =
                                                                    fmt.to_string();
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
                            .child(
                                v_flex()
                                    .gap_1p5()
                                    .child(
                                        Label::new(translate(lang, "settings.time.localTimezone"))
                                            .text_sm()
                                            .font_medium()
                                            .text_color(theme.foreground),
                                    )
                                    .child(Select::new(&selects.timezone)),
                            ),
                    ),
            ),
        )
        .child(
            div().w(px(320.)).flex_shrink_0().child(
                card_container(extra, cx)
                    .child(card_header(
                        &translate(lang, "common.about"),
                        Some(&translate(lang, "settings.time.aboutDescription")),
                        cx,
                    ))
                    .child(
                        v_flex()
                            .gap_2p5()
                            .px_4()
                            .pb_4()
                            .child(style_info_row(
                                &translate(lang, "settings.info.timezone"),
                                &settings.display.local_time_zone,
                                cx,
                            ))
                            .child(style_info_row(
                                &translate(lang, "settings.info.format"),
                                &settings.display.time_format,
                                cx,
                            )),
                    ),
            ),
        )
}

fn style_info_row(label: &str, value: &str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_2()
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
        )
}

pub fn shortcut_from_key_event(event: &KeyDownEvent) -> Option<String> {
    let ks = &event.keystroke;
    let key = ks.key.as_str();
    if matches!(key, "shift" | "control" | "alt" | "platform") {
        return None;
    }

    let mut parts = Vec::new();
    if ks.modifiers.control {
        parts.push("Ctrl".to_string());
    }
    if ks.modifiers.alt {
        parts.push("Alt".to_string());
    }
    if ks.modifiers.shift {
        parts.push("Shift".to_string());
    }
    if ks.modifiers.platform {
        parts.push("Super".to_string());
    }

    let normalized_key = if key.len() == 1
        || (key.starts_with('f') && key[1..].chars().all(|c| c.is_ascii_digit()))
    {
        key.to_ascii_uppercase()
    } else {
        let mut chars = key.chars();
        let first = chars.next()?;
        format!("{}{}", first.to_ascii_uppercase(), chars.as_str())
    };

    if crate::desktop::parse_hotkey(&{
        let mut all = parts.clone();
        all.push(normalized_key.clone());
        all.join("+")
    })
    .is_some()
    {
        parts.push(normalized_key);
        Some(parts.join("+"))
    } else {
        None
    }
}
