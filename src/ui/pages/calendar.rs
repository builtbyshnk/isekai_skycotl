use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use gpui_kit::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    component::{ActiveTheme as _, StyledExt as _, h_flex, label::Label, v_flex},
    div, px,
};

use crate::{
    domain::{
        planner::PlannerState,
        skygame::{SkyCalendarQuery, sky_game_data, string_field},
    },
    theme::SemanticExtraColors,
    ui::{
        app::render_page_header_with_action,
        components::{card_container, card_header, pill_badge, render_calendar_entry_row},
    },
};

pub fn render_calendar_page(
    selected_date: NaiveDate,
    planner: &PlannerState,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let month_start = NaiveDate::from_ymd_opt(selected_date.year(), selected_date.month(), 1)
        .unwrap_or(selected_date);
    let end_date = month_start + Duration::days(41);
    let start_iso = month_start.format("%Y-%m-%d").to_string();
    let end_iso = end_date.format("%Y-%m-%d").to_string();

    let mut kinds = Vec::new();
    if planner.calendar_filters.events {
        kinds.push("event".to_string());
    }
    if planner.calendar_filters.seasons {
        kinds.push("season".to_string());
    }
    if planner.calendar_filters.traveling_spirits {
        kinds.push("traveling-spirit".to_string());
    }

    let entries = if kinds.is_empty() {
        Vec::new()
    } else {
        sky_game_data().calendar_entries(&SkyCalendarQuery {
            start_date: start_iso.clone(),
            end_date: end_iso.clone(),
            kinds: Some(kinds),
        })
    };

    let mut grouped: HashMap<String, Vec<String>> = HashMap::new();
    for entry in &entries {
        let Some(entry_start) =
            string_field(entry, "date").and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        else {
            continue;
        };
        let Some(entry_end) = string_field(entry, "endDate")
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        else {
            continue;
        };
        let label = string_field(entry, "name").unwrap_or("Entry").to_string();
        let mut cursor = entry_start.max(month_start);
        let limit = entry_end.min(end_date);
        while cursor <= limit {
            grouped
                .entry(cursor.format("%Y-%m-%d").to_string())
                .or_default()
                .push(label.clone());
            cursor += Duration::days(1);
        }
    }

    if planner.calendar_filters.goals {
        for goal in &planner.goals {
            if let Some(due) = &goal.due_date
                && due.as_str() >= start_iso.as_str()
                && due.as_str() <= end_iso.as_str()
            {
                grouped
                    .entry(due.clone())
                    .or_default()
                    .push(format!("Goal: {}", goal.title));
            }
        }
    }

    let days: Vec<String> = (0..42)
        .map(|offset| {
            (month_start + Duration::days(offset))
                .format("%Y-%m-%d")
                .to_string()
        })
        .collect();

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            "Calendar",
            "Sky event ranges, traveling spirits, seasons, and your goal due dates.",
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
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_2p5()
                        .children(days.chunks(3).map(|row| {
                            h_flex()
                                .w_full()
                                .gap_2p5()
                                .children(row.iter().map(|date_iso| {
                                    let day_items =
                                        grouped.get(date_iso).cloned().unwrap_or_default();
                                    div().flex_1().min_w_0().child(
                                        v_flex()
                                            .w_full()
                                            .min_h(px(112.))
                                            .p_2p5()
                                            .gap_1p5()
                                            .rounded(px(8.))
                                            .border_1()
                                            .border_color(theme.border)
                                            .bg(extra.card.opacity(0.8))
                                            .hover(|this| this.bg(theme.muted.opacity(0.25)))
                                            .child(
                                                h_flex()
                                                    .w_full()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        Label::new(date_iso.clone())
                                                            .text_sm()
                                                            .font_medium()
                                                            .text_color(theme.foreground),
                                                    )
                                                    .child(pill_badge(
                                                        day_items.len().to_string(),
                                                        theme.secondary,
                                                        theme.border,
                                                        theme.secondary_foreground,
                                                        true,
                                                    )),
                                            )
                                            .child(v_flex().gap_1().children(
                                                day_items.into_iter().take(4).map(|label| {
                                                    Label::new(label)
                                                        .text_xs()
                                                        .text_color(theme.muted_foreground)
                                                }),
                                            )),
                                    )
                                }))
                        })),
                )
                .child(
                    div().w(px(300.)).flex_shrink_0().child(
                        card_container(extra, cx)
                            .child(card_header(
                                "Selected Month",
                                Some(&format!("{start_iso} through {end_iso}")),
                                cx,
                            ))
                            .child(
                                v_flex().gap_2().px_4().pb_4().children(
                                    entries
                                        .iter()
                                        .take(12)
                                        .map(|entry| render_calendar_entry_row(entry, extra, cx)),
                                ),
                            ),
                    ),
                ),
        )
}
