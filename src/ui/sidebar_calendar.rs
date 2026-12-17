use std::collections::{HashMap, HashSet};

use chrono::{Datelike, Duration, NaiveDate};
use gpui_kit::{
    App, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        label::Label,
        tooltip::Tooltip,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use serde_json::Value;

use crate::{
    domain::skygame::{SkyCalendarQuery, sky_game_data, string_field},
    theme::SemanticExtraColors,
    ui::UiCallback,
};

#[derive(Debug, Clone)]
struct CalendarEntry {
    guid: String,
    kind: String,
    name: String,
    date: String,
    end_date: String,
}

pub fn render_sidebar_calendar(
    selected_date: NaiveDate,
    visible_month: NaiveDate,
    today: NaiveDate,
    extra: SemanticExtraColors,
    on_select_date: UiCallback<NaiveDate>,
    on_month_change: UiCallback<NaiveDate>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let month_first = NaiveDate::from_ymd_opt(visible_month.year(), visible_month.month(), 1)
        .unwrap_or(selected_date);
    let offset_from_sunday = month_first.weekday().num_days_from_sunday() as i64;
    let grid_start = month_first - Duration::days(offset_from_sunday);
    let grid_end = grid_start + Duration::days(41);

    let raw_entries = sky_game_data().calendar_entries(&SkyCalendarQuery {
        start_date: grid_start.format("%Y-%m-%d").to_string(),
        end_date: grid_end.format("%Y-%m-%d").to_string(),
        kinds: Some(vec![
            "season".to_string(),
            "event".to_string(),
            "traveling-spirit".to_string(),
        ]),
    });

    let entries: Vec<CalendarEntry> = raw_entries
        .iter()
        .filter_map(|entry| {
            Some(CalendarEntry {
                guid: string_field(entry, "guid")?.to_string(),
                kind: string_field(entry, "kind")?.to_string(),
                name: string_field(entry, "shortName")
                    .or_else(|| string_field(entry, "name"))
                    .unwrap_or("Entry")
                    .to_string(),
                date: string_field(entry, "date")?.to_string(),
                end_date: string_field(entry, "endDate")?.to_string(),
            })
        })
        .collect();

    let mut entries_by_date: HashMap<NaiveDate, Vec<CalendarEntry>> = HashMap::new();
    for entry in &entries {
        let Ok(entry_start) = NaiveDate::parse_from_str(&entry.date, "%Y-%m-%d") else {
            continue;
        };
        let Ok(entry_end) = NaiveDate::parse_from_str(&entry.end_date, "%Y-%m-%d") else {
            continue;
        };
        let range_start = entry_start.max(grid_start);
        let range_end = entry_end.min(grid_end);
        let mut cursor = range_start;
        while cursor <= range_end {
            let day_list = entries_by_date.entry(cursor).or_default();
            if !day_list.iter().any(|existing| existing.guid == entry.guid) {
                day_list.push(entry.clone());
            }
            cursor += Duration::days(1);
        }
    }

    let selected_iso = selected_date.format("%Y-%m-%d").to_string();
    let focused_season = entries.iter().find(|entry| {
        entry.kind == "season"
            && entry.date.as_str() <= selected_iso.as_str()
            && entry.end_date.as_str() >= selected_iso.as_str()
    });

    let prev_month = shift_month(month_first, -1);
    let next_month = shift_month(month_first, 1);

    let on_prev = on_month_change.clone();
    let on_next = on_month_change;

    v_flex()
        .w_full()
        .items_center()
        .gap_2()
        .px_2()
        .pt_2()
        .pb_1()
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .px_1()
                .child(
                    Button::new("cal-prev")
                        .ghost()
                        .xsmall()
                        .icon(Icon::new(IconName::ChevronLeft).size_3p5())
                        .on_click(move |_, window, cx| on_prev(prev_month, window, cx)),
                )
                .child(
                    Label::new(month_first.format("%B %Y").to_string())
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.sidebar_foreground),
                )
                .child(
                    Button::new("cal-next")
                        .ghost()
                        .xsmall()
                        .icon(Icon::new(IconName::ChevronRight).size_3p5())
                        .on_click(move |_, window, cx| on_next(next_month, window, cx)),
                ),
        )
        .child(h_flex().w_full().justify_between().px_0p5().children(
            ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(|day| {
                div()
                    .w(px(33.))
                    .flex()
                    .justify_center()
                    .child(Label::new(day).text_xs().text_color(theme.muted_foreground))
            }),
        ))
        .child(v_flex().w_full().gap_0p5().children((0..6).map(|week| {
            h_flex()
                .w_full()
                .justify_between()
                .px_0p5()
                .children((0..7).map(|dow| {
                    let day = grid_start + Duration::days(week * 7 + dow);
                    let day_iso = day.format("%Y-%m-%d").to_string();
                    let in_month = day.month() == month_first.month();
                    let is_selected = day == selected_date;
                    let is_today = day == today;
                    let day_entries = entries_by_date.get(&day).cloned().unwrap_or_default();

                    let is_focused_season = focused_season.is_some_and(|season| {
                        season.date.as_str() <= day_iso.as_str()
                            && season.end_date.as_str() >= day_iso.as_str()
                    });
                    let is_season_endpoint = focused_season
                        .is_some_and(|season| season.date == day_iso || season.end_date == day_iso);
                    let is_other_season = !is_focused_season
                        && entries.iter().any(|entry| {
                            entry.kind == "season"
                                && entry.date.as_str() <= day_iso.as_str()
                                && entry.end_date.as_str() >= day_iso.as_str()
                        });

                    let mut seen_kinds = HashSet::new();
                    let dot_kinds: Vec<String> = day_entries
                        .iter()
                        .filter(|entry| seen_kinds.insert(entry.kind.clone()))
                        .map(|entry| entry.kind.clone())
                        .collect();

                    let cell_bg = if is_selected {
                        extra.sidebar_primary
                    } else if is_today {
                        theme.sidebar_accent
                    } else if is_season_endpoint {
                        extra.calendar_poppy.opacity(0.26)
                    } else if is_focused_season {
                        extra.calendar_poppy.opacity(0.18)
                    } else if is_other_season {
                        extra.calendar_poppy.opacity(0.12)
                    } else {
                        gpui_kit::transparent_black()
                    };

                    let text_color = if is_selected {
                        extra.sidebar_primary_fg
                    } else if !in_month {
                        theme.muted_foreground.opacity(0.45)
                    } else {
                        theme.sidebar_foreground
                    };

                    let on_click = on_select_date.clone();
                    let tooltip_lines: Vec<String> =
                        day_entries.iter().map(|entry| entry.name.clone()).collect();

                    div()
                        .id(("sidebar-cal-day", (week * 7 + dow) as usize))
                        .relative()
                        .w(px(33.))
                        .h(px(31.))
                        .rounded(px(10.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .bg(cell_bg)
                        .when(is_season_endpoint && !is_selected && !is_today, |this| {
                            this.border_1()
                                .border_color(extra.calendar_poppy.opacity(0.4))
                        })
                        .hover(|this| {
                            if is_selected {
                                this
                            } else {
                                this.bg(theme.sidebar_accent)
                            }
                        })
                        .on_click(move |_, window, cx| on_click(day, window, cx))
                        .when(!tooltip_lines.is_empty(), |this| {
                            this.tooltip(move |window, cx| {
                                let shown: Vec<String> =
                                    tooltip_lines.iter().take(4).cloned().collect();
                                let overflow = tooltip_lines.len().saturating_sub(4);
                                let mut text = shown.join("\n");
                                if overflow > 0 {
                                    text.push_str(&format!("\n+{overflow} more"));
                                }
                                Tooltip::new(text).build(window, cx)
                            })
                        })
                        .child(
                            Label::new(day.day().to_string())
                                .text_xs()
                                .font_medium()
                                .text_color(text_color),
                        )
                        .when(!dot_kinds.is_empty(), |this| {
                            this.child(h_flex().gap_0p5().mt_0p5().children(
                                dot_kinds.into_iter().map(|kind| {
                                    div()
                                        .size(px(4.))
                                        .rounded_full()
                                        .bg(kind_color(&kind, extra))
                                }),
                            ))
                        })
                }))
        })))
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap_1p5()
                .pt_1()
                .pb_2()
                .child(legend_pill(
                    "Season",
                    extra.calendar_poppy,
                    theme.sidebar_foreground,
                ))
                .child(legend_pill(
                    "Event",
                    extra.calendar_teal,
                    theme.sidebar_foreground,
                ))
                .child(legend_pill(
                    "Spirit",
                    extra.calendar_violet,
                    theme.sidebar_foreground,
                )),
        )
}

fn legend_pill(label: &str, dot: Hsla, fg: Hsla) -> impl IntoElement {
    h_flex()
        .h_5()
        .items_center()
        .gap_1p5()
        .px_2()
        .rounded_full()
        .border_1()
        .border_color(dot.opacity(0.45))
        .bg(dot.opacity(0.14))
        .child(div().size(px(6.)).rounded_full().bg(dot))
        .child(
            Label::new(label.to_string())
                .text_xs()
                .font_semibold()
                .text_color(fg),
        )
}

fn kind_color(kind: &str, extra: SemanticExtraColors) -> Hsla {
    match kind {
        "season" => extra.calendar_poppy,
        "event" => extra.calendar_teal,
        _ => extra.calendar_violet,
    }
}

fn shift_month(first: NaiveDate, delta: i32) -> NaiveDate {
    let total_months = first.year() * 12 + (first.month0() as i32) + delta;
    let year = total_months.div_euclid(12);
    let month0 = total_months.rem_euclid(12) as u32;
    NaiveDate::from_ymd_opt(year, month0 + 1, 1).unwrap_or(first)
}

pub fn _unused_value_ref(_: &Value) {}
