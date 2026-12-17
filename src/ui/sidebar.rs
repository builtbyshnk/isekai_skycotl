use std::rc::Rc;

use chrono::NaiveDate;
use gpui_kit::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, Window,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, StyledExt as _, h_flex,
        label::Label,
        separator::Separator,
        sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenu, SidebarMenuItem},
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    domain::{
        i18n::translate,
        planner::{GoalStatus, PlannerState},
        settings::{AppSettings, AppThemeMode},
    },
    theme::SemanticExtraColors,
    ui::{UiCallback, UiElementFactory},
};

use super::sidebar_calendar::render_sidebar_calendar;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppPage {
    Overview,
    Overlay,
    Calendar,
    Routes,
    CandleRuns,
    Goals,
    Collection,
    DiscordRpc,
    Settings,
    Updates,
}

impl AppPage {
    pub fn section_key(self) -> &'static str {
        match self {
            Self::Overview | Self::Overlay => "nav.clock",
            Self::Calendar | Self::Routes | Self::CandleRuns | Self::Goals | Self::Collection => {
                "nav.planner"
            }
            Self::DiscordRpc | Self::Settings | Self::Updates => "nav.system",
        }
    }

    pub fn title_key(self) -> &'static str {
        match self {
            Self::Overview => "nav.overview",
            Self::Overlay => "nav.overlay",
            Self::Calendar => "nav.calendar",
            Self::Routes => "nav.routes",
            Self::CandleRuns => "nav.candleRuns",
            Self::Goals => "nav.goals",
            Self::Collection => "nav.collection",
            Self::DiscordRpc => "nav.discordRpc",
            Self::Settings => "nav.settings",
            Self::Updates => "nav.updates",
        }
    }
}

pub struct SidebarParams {
    pub active_page: AppPage,
    pub selected_date: NaiveDate,
    pub visible_month: NaiveDate,
    pub today: NaiveDate,
    pub settings: AppSettings,
    pub planner: PlannerState,
    pub extra: SemanticExtraColors,
    pub update_available_version: Option<String>,
    pub on_page_change: UiCallback<AppPage>,
    pub on_select_date: UiCallback<NaiveDate>,
    pub on_month_change: UiCallback<NaiveDate>,
    pub on_theme_change: UiCallback<AppThemeMode>,
}

pub fn render_app_sidebar(params: SidebarParams, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let lang = params.settings.language;
    let open_goals_count = params
        .planner
        .goals
        .iter()
        .filter(|goal| goal.status != GoalStatus::Done)
        .count();

    let header = v_flex()
        .w_full()
        .child(render_sidebar_calendar(
            params.selected_date,
            params.visible_month,
            params.today,
            params.extra,
            params.on_select_date,
            params.on_month_change,
            cx,
        ))
        .child(Separator::horizontal());

    let clock_group = SidebarGroup::new(translate(lang, "nav.clock")).child(
        SidebarMenu::new()
            .child(nav_item(
                AppPage::Overview,
                "nav-overview",
                IconName::Sparkles,
                translate(lang, "nav.overview"),
                params.active_page,
                params.on_page_change.clone(),
                None,
            ))
            .child(nav_item(
                AppPage::Overlay,
                "nav-overlay",
                IconName::Eye,
                translate(lang, "nav.overlay"),
                params.active_page,
                params.on_page_change.clone(),
                None,
            )),
    );

    let planner_group = SidebarGroup::new(translate(lang, "nav.planner")).child(
        SidebarMenu::new()
            .child(nav_item(
                AppPage::Calendar,
                "nav-calendar",
                IconName::CalendarDays,
                translate(lang, "nav.calendar"),
                params.active_page,
                params.on_page_change.clone(),
                None,
            ))
            .child(nav_item(
                AppPage::Routes,
                "nav-routes",
                IconName::Map,
                translate(lang, "nav.routes"),
                params.active_page,
                params.on_page_change.clone(),
                None,
            ))
            .child(nav_item(
                AppPage::CandleRuns,
                "nav-candle-runs",
                IconName::Flame,
                translate(lang, "nav.candleRuns"),
                params.active_page,
                params.on_page_change.clone(),
                None,
            )),
    );

    let update_badge = params.update_available_version.as_ref().map(|_| {
        let label = translate(lang, "common.new");
        let bg = params.extra.sidebar_primary;
        let fg = params.extra.sidebar_primary_fg;
        Rc::new(move |_w: &mut Window, _cx: &mut App| {
            div()
                .px_1p5()
                .py_0p5()
                .rounded(px(4.))
                .bg(bg)
                .text_xs()
                .font_semibold()
                .text_color(fg)
                .child(label.clone())
                .into_any_element()
        }) as UiElementFactory
    });

    let system_group = SidebarGroup::new(translate(lang, "nav.system")).child(
        SidebarMenu::new()
            .child(nav_item(
                AppPage::DiscordRpc,
                "nav-discord-rpc",
                IconName::Gamepad2,
                translate(lang, "nav.discordRpc"),
                params.active_page,
                params.on_page_change.clone(),
                None,
            ))
            .child(nav_item(
                AppPage::Settings,
                "nav-settings",
                IconName::Settings,
                translate(lang, "nav.settings"),
                params.active_page,
                params.on_page_change.clone(),
                None,
            ))
            .child(nav_item(
                AppPage::Updates,
                "nav-updates",
                IconName::Upload,
                translate(lang, "nav.updates"),
                params.active_page,
                params.on_page_change.clone(),
                update_badge,
            )),
    );

    let on_goals = params.on_page_change.clone();
    let on_updates = params.on_page_change;
    let footer = v_flex()
        .w_full()
        .gap_2p5()
        .p_2()
        .border_t_1()
        .border_color(theme.sidebar_border)
        .child(
            div()
                .id("sidebar-open-goals")
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .px_2()
                .py_1p5()
                .rounded(px(6.))
                .border_1()
                .border_color(theme.sidebar_border)
                .bg(theme.sidebar_accent.opacity(0.35))
                .cursor_pointer()
                .hover(|this| this.bg(theme.sidebar_accent.opacity(0.6)))
                .on_click(move |_, window, cx| on_goals(AppPage::Goals, window, cx))
                .child(
                    Label::new("Open goals")
                        .text_xs()
                        .font_medium()
                        .text_color(theme.sidebar_foreground.opacity(0.8)),
                )
                .child(
                    div()
                        .h_5()
                        .px_1p5()
                        .flex()
                        .items_center()
                        .rounded(px(4.))
                        .bg(theme.secondary)
                        .child(
                            Label::new(open_goals_count.to_string())
                                .text_xs()
                                .font_semibold()
                                .text_color(theme.secondary_foreground),
                        ),
                ),
        )
        .when_some(params.update_available_version, |this, version| {
            let new_label = translate(lang, "common.new");
            this.child(
                div()
                    .id("sidebar-update-banner")
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1p5()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(params.extra.sidebar_primary.opacity(0.35))
                    .bg(params.extra.sidebar_primary.opacity(0.12))
                    .cursor_pointer()
                    .hover(|this| this.bg(params.extra.sidebar_primary.opacity(0.18)))
                    .on_click(move |_, window, cx| on_updates(AppPage::Updates, window, cx))
                    .child(
                        Label::new(format!("Update {version}"))
                            .text_xs()
                            .font_medium()
                            .text_color(theme.sidebar_foreground),
                    )
                    .child(
                        div()
                            .h_5()
                            .px_1p5()
                            .flex()
                            .items_center()
                            .rounded(px(4.))
                            .bg(params.extra.sidebar_primary)
                            .child(
                                Label::new(new_label)
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(params.extra.sidebar_primary_fg),
                            ),
                    ),
            )
        })
        .child(render_theme_tabs(
            params.settings.theme,
            params.extra,
            lang,
            params.on_theme_change,
            cx,
        ));

    Sidebar::new("app-sidebar")
        .w(px(280.))
        .collapsible(SidebarCollapsible::None)
        .border_r_1()
        .border_color(theme.sidebar_border)
        .header(header)
        .child(clock_group)
        .child(planner_group)
        .child(system_group)
        .footer(footer)
}

fn nav_item(
    page: AppPage,
    id: &'static str,
    icon: IconName,
    label: String,
    active_page: AppPage,
    on_page_change: UiCallback<AppPage>,
    suffix: Option<UiElementFactory>,
) -> SidebarMenuItem {
    let mut item = SidebarMenuItem::new(label)
        .id(id)
        .icon(Icon::new(icon).size_4())
        .active(active_page == page)
        .on_click(move |_, window, cx| on_page_change(page, window, cx));

    if let Some(suffix) = suffix {
        item = item.suffix(move |window, cx| suffix(window, cx));
    }

    item
}

fn render_theme_tabs(
    current: AppThemeMode,
    extra: SemanticExtraColors,
    lang: crate::domain::i18n::LocaleCode,
    on_theme_change: UiCallback<AppThemeMode>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let options = [
        (
            AppThemeMode::Dark,
            "theme-tab-dark",
            IconName::Moon,
            translate(lang, "settings.theme.dark.label"),
        ),
        (
            AppThemeMode::Light,
            "theme-tab-light",
            IconName::Sun,
            translate(lang, "settings.theme.light.label"),
        ),
        (
            AppThemeMode::System,
            "theme-tab-system",
            IconName::Monitor,
            translate(lang, "common.auto"),
        ),
    ];

    h_flex()
        .w_full()
        .gap_1()
        .p_1()
        .rounded(px(6.))
        .border_1()
        .border_color(theme.sidebar_border)
        .bg(theme.sidebar_accent.opacity(0.45))
        .children(options.into_iter().map(|(mode, id, icon, label)| {
            let selected = current == mode;
            let on_click = on_theme_change.clone();
            let fg = if selected {
                extra.sidebar_primary_fg
            } else {
                theme.sidebar_foreground.opacity(0.72)
            };

            div()
                .id(id)
                .flex_1()
                .min_w_0()
                .h_8()
                .px_1p5()
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .gap_1()
                .cursor_pointer()
                .when(selected, |this| this.bg(extra.sidebar_primary))
                .hover(|this| {
                    if selected {
                        this
                    } else {
                        this.bg(theme.sidebar_accent.opacity(0.6))
                    }
                })
                .on_click(move |_, window, cx| on_click(mode, window, cx))
                .child(Icon::new(icon).size_3p5().text_color(fg))
                .child(Label::new(label).text_xs().font_semibold().text_color(fg))
        }))
}
