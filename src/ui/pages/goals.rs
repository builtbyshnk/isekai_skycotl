use gpui_kit::{
    App, Entity, IntoElement, ParentElement as _, Styled as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputState},
        label::Label,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    domain::planner::{GoalStatus, PlannerGoal, PlannerState},
    theme::SemanticExtraColors,
    ui::{
        PlannerMutator, UiAction, UiCallback,
        app::render_page_header_with_action,
        components::{card_container, card_header, pill_badge},
    },
};

pub struct GoalInputEntities {
    pub title: Entity<InputState>,
    pub currency: Entity<InputState>,
    pub due_date: Entity<InputState>,
}

pub fn render_goals_page(
    planner: &PlannerState,
    inputs: &GoalInputEntities,
    extra: SemanticExtraColors,
    on_add_goal: UiAction,
    on_update_planner: UiCallback<PlannerMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            "Goals",
            "Personal planning for candles, cosmetics, and event targets.",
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
                    div().w(px(340.)).flex_shrink_0().child(
                        card_container(extra, cx)
                            .child(card_header(
                                "New Goal",
                                Some("Keep this lightweight: target, currency, date."),
                                cx,
                            ))
                            .child(
                                v_flex()
                                    .gap_3()
                                    .px_4()
                                    .pb_4()
                                    .child(
                                        v_flex()
                                            .gap_1p5()
                                            .child(
                                                Label::new("Title")
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(Input::new(&inputs.title)),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1p5()
                                            .child(
                                                Label::new("Currency needed")
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(Input::new(&inputs.currency)),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1p5()
                                            .child(
                                                Label::new("Due date")
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(Input::new(&inputs.due_date)),
                                    )
                                    .child(
                                        Button::new("goal-add")
                                            .primary()
                                            .icon(Icon::new(IconName::Plus).size_4())
                                            .label("Add goal")
                                            .on_click(move |_, window, cx| on_add_goal(window, cx)),
                                    ),
                            ),
                    ),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        .when(planner.goals.is_empty(), |this| {
                            this.child(
                                card_container(extra, cx).p_4().child(
                                    Label::new(
                                        "No goals yet. Add a goal on the left to track progress locally.",
                                    )
                                    .text_sm()
                                    .text_color(theme.muted_foreground),
                                ),
                            )
                        })
                        .children(planner.goals.iter().enumerate().map(|(idx, goal)| {
                            render_goal_row(idx, goal, extra, on_update_planner.clone(), cx)
                        })),
                ),
        )
}

fn render_goal_row(
    idx: usize,
    goal: &PlannerGoal,
    extra: SemanticExtraColors,
    on_update_planner: UiCallback<PlannerMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let status_label = match goal.status {
        GoalStatus::Planned => "planned",
        GoalStatus::Active => "active",
        GoalStatus::Done => "done",
    };
    let meta = [
        goal.currency_needed.map(|c| format!("{c} currency")),
        goal.due_date.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" - ");

    v_flex()
        .w_full()
        .gap_2()
        .p_3()
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border)
        .bg(extra.card.opacity(0.8))
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    Label::new(goal.title.clone())
                        .text_sm()
                        .font_medium()
                        .text_color(theme.foreground),
                )
                .child(pill_badge(
                    status_label,
                    if goal.status == GoalStatus::Done {
                        theme.primary
                    } else {
                        theme.secondary
                    },
                    theme.border,
                    if goal.status == GoalStatus::Done {
                        theme.primary_foreground
                    } else {
                        theme.secondary_foreground
                    },
                    true,
                )),
        )
        .when(!meta.is_empty(), |this| {
            this.child(
                Label::new(meta)
                    .text_sm()
                    .text_color(theme.muted_foreground),
            )
        })
        .child(
            h_flex().gap_2().children(
                [
                    (GoalStatus::Planned, "planned"),
                    (GoalStatus::Active, "active"),
                    (GoalStatus::Done, "done"),
                ]
                .into_iter()
                .enumerate()
                .map(|(s_idx, (status, label))| {
                    let goal_id = goal.id.clone();
                    let cb = on_update_planner.clone();
                    let mut btn = Button::new(("goal-status", idx * 10 + s_idx))
                        .xsmall()
                        .label(label)
                        .on_click(move |_, window, cx| {
                            let id = goal_id.clone();
                            cb(
                                Box::new(move |p| {
                                    if let Some(candidate) = p.goals.iter_mut().find(|g| g.id == id)
                                    {
                                        candidate.status = status;
                                    }
                                }),
                                window,
                                cx,
                            );
                        });
                    btn = if goal.status == status {
                        btn.primary()
                    } else {
                        btn.secondary()
                    };
                    btn
                }),
            ),
        )
}
