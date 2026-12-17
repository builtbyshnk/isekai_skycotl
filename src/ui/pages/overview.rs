use chrono::Utc;
use gpui_kit::{
    App, IntoElement, ParentElement as _, Styled as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        label::Label,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    domain::{
        events::EventInstance,
        planner::PlannerState,
        settings::AppSettings,
        sky_time::{format_duration, format_local_date_time, format_sky_clock},
        skygame::sky_game_data,
    },
    theme::SemanticExtraColors,
    ui::{
        UiAction, UiCallback,
        app::render_page_header_with_action,
        components::{
            card_container, card_header, event_reminder_key, metric_card,
            render_calendar_entry_row, render_event_row,
        },
        overlay::render_overlay_preview_card,
    },
};

#[allow(clippy::too_many_arguments)]
pub fn render_overview_page(
    events: &[EventInstance],
    planner: &PlannerState,
    settings: &AppSettings,
    reminders: &std::collections::HashMap<String, bool>,
    extra: SemanticExtraColors,
    on_toggle_overlay: UiAction,
    on_toggle_reminder: UiCallback<EventInstance>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let now = Utc::now();
    let sky_clock = format_sky_clock(now);
    let local_clock = format_local_date_time(
        now,
        &settings.display.time_format,
        Some(&settings.display.local_time_zone),
    );
    let daily_reset = events
        .iter()
        .find(|event| event.definition_id == "daily-reset");
    let eden_reset = events
        .iter()
        .find(|event| event.definition_id == "eden-reset");
    let upcoming = events.iter().find(|event| event.status == "upcoming");

    let today_iso = now.format("%Y-%m-%d").to_string();
    let seasonal_entries = sky_game_data().upcoming_seasonal_entries(&today_iso, 4);

    let toggle_btn = Button::new("overview-toggle-overlay")
        .primary()
        .icon(Icon::new(IconName::Eye).size_4())
        .label("Toggle overlay")
        .on_click(move |_, window, cx| on_toggle_overlay(window, cx));

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            "Overview",
            "A compact command center for Sky time, timers, and personal goals.",
            Some(toggle_btn.into_any_element()),
            cx,
        ))
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_4()
                .p_5()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_4()
                        .child(
                            h_flex()
                                .w_full()
                                .gap_3()
                                .child(div().flex_1().min_w_0().child(metric_card(
                                    "Sky Mean Time",
                                    &sky_clock,
                                    IconName::Clock,
                                    extra,
                                    cx,
                                )))
                                .child(div().flex_1().min_w_0().child(metric_card(
                                    "Local Time",
                                    &local_clock,
                                    IconName::Clock,
                                    extra,
                                    cx,
                                )))
                                .child(
                                    div().flex_1().min_w_0().child(metric_card(
                                        "Daily Candle Reset",
                                        &daily_reset
                                            .map(|e| format_duration(e.countdown_ms))
                                            .unwrap_or_else(|| "--".to_string()),
                                        IconName::Clock,
                                        extra,
                                        cx,
                                    )),
                                )
                                .child(
                                    div().flex_1().min_w_0().child(metric_card(
                                        "Weekly Eden Reset",
                                        &eden_reset
                                            .map(|e| format_duration(e.countdown_ms))
                                            .unwrap_or_else(|| "--".to_string()),
                                        IconName::Clock,
                                        extra,
                                        cx,
                                    )),
                                ),
                        )
                        .child(
                            card_container(extra, cx)
                                .child(card_header(
                                    "Now / Upcoming",
                                    Some("Countdowns are local and Sky-time aware."),
                                    cx,
                                ))
                                .child(v_flex().gap_2().px_4().pb_4().children(
                                    events.iter().take(10).enumerate().map(|(index, event)| {
                                        let key = event_reminder_key(event);
                                        let enabled = reminders.get(&key).copied() == Some(true);
                                        let event_clone = event.clone();
                                        let cb = on_toggle_reminder.clone();
                                        render_event_row(
                                            index,
                                            event,
                                            enabled,
                                            extra,
                                            move |window, cx| cb(event_clone.clone(), window, cx),
                                            cx,
                                        )
                                    }),
                                )),
                        ),
                )
                .child(
                    v_flex()
                        .w(px(360.))
                        .flex_shrink_0()
                        .gap_4()
                        .child(
                            card_container(extra, cx)
                                .child(card_header(
                                    "Next Event",
                                    Some(
                                        upcoming
                                            .map(|e| e.title.as_str())
                                            .unwrap_or("Nothing upcoming"),
                                    ),
                                    cx,
                                ))
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .px_4()
                                        .pb_4()
                                        .child(
                                            Label::new(
                                                upcoming
                                                    .map(|e| format_duration(e.countdown_ms))
                                                    .unwrap_or_else(|| "--".to_string()),
                                            )
                                            .text_2xl()
                                            .font_semibold()
                                            .text_color(theme.foreground),
                                        )
                                        .when_some(upcoming, |this, event| {
                                            this.child(
                                                Label::new(format!(
                                                    "{} local / {}",
                                                    event.local_time_label, event.sky_time_label
                                                ))
                                                .text_sm()
                                                .text_color(theme.muted_foreground),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            card_container(extra, cx)
                                .child(card_header(
                                    "Seasonal Calendar",
                                    Some("Upcoming seasonal and event date ranges."),
                                    cx,
                                ))
                                .child(
                                    v_flex().gap_2().px_4().pb_4().children(
                                        seasonal_entries.iter().map(|entry| {
                                            render_calendar_entry_row(entry, extra, cx)
                                        }),
                                    ),
                                ),
                        )
                        .child(render_overlay_preview_card(
                            events, planner, settings, extra, cx,
                        )),
                ),
        )
}
