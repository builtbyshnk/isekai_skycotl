use gpui_kit::{
    AnyElement, App, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        label::Label,
        select::SelectItem,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use serde_json::Value;

use crate::{
    domain::{events::EventInstance, sky_time::format_duration, skygame::string_field},
    theme::SemanticExtraColors,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabeledOption {
    pub value: String,
    pub label: SharedString,
}

impl LabeledOption {
    pub fn new(value: impl Into<String>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

impl SelectItem for LabeledOption {
    type Value = String;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }
}

pub fn card_container(extra: SemanticExtraColors, cx: &App) -> gpui_kit::Div {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .rounded(px(10.))
        .border_1()
        .border_color(theme.border)
        .bg(extra.card)
        .text_color(extra.card_foreground)
}

pub fn card_header(title: &str, description: Option<&str>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .gap_1()
        .px_4()
        .pt_4()
        .pb_3()
        .child(
            Label::new(title.to_string())
                .text_base()
                .font_semibold()
                .text_color(theme.foreground),
        )
        .when_some(description, |this, desc| {
            this.child(
                Label::new(desc.to_string())
                    .text_xs()
                    .text_color(theme.muted_foreground),
            )
        })
}

pub fn pill_badge(
    text: impl Into<String>,
    bg: Hsla,
    border: Hsla,
    fg: Hsla,
    rounded_sm: bool,
) -> impl IntoElement {
    div()
        .px_2()
        .py_0p5()
        .when(rounded_sm, |this| this.rounded(px(4.)))
        .when(!rounded_sm, |this| this.rounded_full())
        .border_1()
        .border_color(border)
        .bg(bg)
        .flex()
        .items_center()
        .child(
            Label::new(text.into())
                .text_xs()
                .font_medium()
                .text_color(fg),
        )
}

pub fn status_badge(status: &str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let label = match status {
        "endingSoon" => "Ending",
        "active" => "Active",
        "preparing" => "Preparing",
        "upcoming" => "Upcoming",
        _ => "Ended",
    };

    let (bg, border, fg) = match status {
        "active" => (
            theme.primary.opacity(0.14),
            theme.primary.opacity(0.3),
            theme.primary,
        ),
        "endingSoon" => (
            theme.danger.opacity(0.12),
            theme.danger.opacity(0.3),
            theme.danger,
        ),
        "preparing" => (
            theme.chart_2.opacity(0.14),
            theme.chart_2.opacity(0.3),
            theme.chart_2,
        ),
        "upcoming" => (theme.secondary, theme.border, theme.secondary_foreground),
        _ => (
            theme.muted.opacity(0.4),
            theme.border,
            theme.muted_foreground,
        ),
    };

    pill_badge(label, bg, border, fg, true)
}

pub fn event_reminder_key(event: &EventInstance) -> String {
    format!("{}:{}", event.definition_id, event.starts_at_utc)
}

pub fn render_event_row(
    id: usize,
    event: &EventInstance,
    reminder_enabled: bool,
    extra: SemanticExtraColors,
    on_toggle_reminder: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let subtitle = [
        event.location.as_deref(),
        event.phase_label.as_deref(),
        event.reward_label.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" - ");

    let mut bell_btn = Button::new(("event-reminder", id))
        .small()
        .icon(Icon::new(if reminder_enabled {
            IconName::Bell
        } else {
            IconName::BellOff
        }))
        .on_click(move |_, window, cx| on_toggle_reminder(window, cx));

    bell_btn = if reminder_enabled {
        bell_btn.secondary()
    } else {
        bell_btn.ghost()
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
        .hover(|this| this.bg(theme.muted.opacity(0.28)))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            Label::new(event.title.clone())
                                .text_sm()
                                .font_medium()
                                .text_color(theme.foreground),
                        )
                        .child(status_badge(&event.status, cx))
                        .when(event.source == "community", |this| {
                            this.child(pill_badge(
                                "predicted",
                                gpui_kit::transparent_black(),
                                theme.border,
                                theme.muted_foreground,
                                false,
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
        .child(
            v_flex()
                .items_end()
                .gap_0p5()
                .child(
                    Label::new(format_duration(event.countdown_ms))
                        .text_sm()
                        .font_semibold()
                        .text_color(theme.foreground),
                )
                .child(
                    Label::new(format!(
                        "{} local / {}",
                        event.local_time_label, event.sky_time_label
                    ))
                    .text_xs()
                    .text_color(theme.muted_foreground),
                ),
        )
        .child(bell_btn)
}

pub fn render_calendar_entry_row(
    entry: &Value,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let name = string_field(entry, "name").unwrap_or("Entry").to_string();
    let kind = string_field(entry, "kind").unwrap_or("event").to_string();
    let date = string_field(entry, "date").unwrap_or("").to_string();
    let end_date = string_field(entry, "endDate").unwrap_or("").to_string();

    v_flex()
        .w_full()
        .gap_1()
        .p_2p5()
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border)
        .bg(extra.card.opacity(0.7))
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
                .child(pill_badge(
                    kind,
                    gpui_kit::transparent_black(),
                    theme.border,
                    theme.muted_foreground,
                    false,
                )),
        )
        .child(
            Label::new(format!("{date} to {end_date}"))
                .text_xs()
                .text_color(theme.muted_foreground),
        )
}

pub fn metric_card(
    title: &str,
    value: &str,
    icon: IconName,
    extra: SemanticExtraColors,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();

    card_container(extra, cx).p_3p5().min_h(px(102.)).child(
        h_flex()
            .w_full()
            .h_full()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .justify_between()
                    .gap_2()
                    .child(
                        Label::new(title.to_string())
                            .text_sm()
                            .font_semibold()
                            .text_color(theme.muted_foreground),
                    )
                    .child(
                        Label::new(value.to_string())
                            .text_xl()
                            .font_semibold()
                            .text_color(theme.foreground),
                    ),
            )
            .child(
                div()
                    .size_9()
                    .rounded(px(8.))
                    .bg(theme.primary.opacity(0.12))
                    .border_1()
                    .border_color(theme.primary.opacity(0.2))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(icon).size_5().text_color(theme.primary)),
            ),
    )
}

pub fn choice_button(
    id: impl Into<gpui_kit::ElementId>,
    label: &str,
    description: Option<&str>,
    selected: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    div()
        .id(id)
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
        .hover(|this| {
            if selected {
                this
            } else {
                this.bg(theme.muted.opacity(0.6))
            }
        })
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    Label::new(label.to_string())
                        .text_xs()
                        .font_semibold()
                        .text_color(if selected {
                            theme.primary
                        } else {
                            theme.foreground
                        }),
                )
                .when_some(description, |this, desc| {
                    this.child(
                        Label::new(desc.to_string())
                            .text_xs()
                            .text_color(theme.muted_foreground),
                    )
                }),
        )
        .into_any_element()
}
