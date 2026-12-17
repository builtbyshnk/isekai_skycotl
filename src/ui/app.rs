use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use chrono::{Datelike, Local, NaiveDate, Utc};
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Styled as _, Window,
    component::{
        ActiveTheme as _, StyledExt as _, TitleBar, h_flex, label::Label,
        scroll::ScrollableElement as _, v_flex,
    },
    div,
    prelude::FluentBuilder as _,
};

use crate::{
    domain::{
        discord_rpc::{
            DiscordRpcManager, DiscordRpcPresencePayload, DiscordRpcStatus,
            build_discord_rpc_presence,
        },
        events::{EventGenerationSettings, EventInstance, generate_event_instances},
        i18n::translate,
        planner::{PlannerState, load_planner, load_reminders, save_planner, save_reminders},
        process::is_process_running,
        settings::{AppSettings, AppThemeMode, load_settings, save_settings},
    },
    theme::{apply_appearance, extra_colors},
};

use super::UiAction;
use super::UiCallback;
use super::components::event_reminder_key;
use super::pages::{calendar::render_calendar_page, overview::render_overview_page};
use super::sidebar::{AppPage, SidebarParams, render_app_sidebar};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Appearance,
    Events,
    Hotkeys,
    Time,
}

impl SettingsTab {
    pub fn title_key(self) -> &'static str {
        match self {
            Self::Appearance => "settings.appearance.title",
            Self::Events => "settings.tab.events",
            Self::Hotkeys => "settings.tab.hotkeys",
            Self::Time => "settings.tab.time",
        }
    }
}

pub struct IsekaiApp {
    pub settings: AppSettings,
    pub planner: PlannerState,
    pub reminders: HashMap<String, bool>,
    pub active_page: AppPage,
    pub settings_tab: SettingsTab,
    pub selected_date: NaiveDate,
    pub visible_month: NaiveDate,
    pub events: Vec<EventInstance>,
    pub sky_process_running: bool,
    pub discord_rpc_manager: DiscordRpcManager,
    pub discord_rpc_status: DiscordRpcStatus,
    pub discord_rpc_presence: Option<DiscordRpcPresencePayload>,
    pub session_started_at_secs: i64,
    pub update_available_version: Option<String>,
}

impl IsekaiApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let settings = load_settings();
        let planner = load_planner();
        let reminders = load_reminders();
        let today = Local::now().date_naive();
        let visible_month =
            NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
        let session_started_at_secs = Utc::now().timestamp();
        let events = compute_events(&settings);

        let app = Self {
            discord_rpc_status: DiscordRpcStatus {
                configured: !crate::domain::discord_rpc::resolve_discord_client_id(
                    &settings.discord_rpc.client_id,
                )
                .is_none(),
                ..DiscordRpcStatus::default()
            },
            settings,
            planner,
            reminders,
            active_page: AppPage::Overview,
            settings_tab: SettingsTab::Appearance,
            selected_date: today,
            visible_month,
            events,
            sky_process_running: false,
            discord_rpc_manager: DiscordRpcManager::default(),
            discord_rpc_presence: None,
            session_started_at_secs,
            update_available_version: None,
        };

        cx.spawn(async move |this, cx| {
            let mut tick: u64 = 0;
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                tick = tick.wrapping_add(1);
                let ok = this
                    .update(cx, |app, cx| {
                        app.on_tick(tick, cx);
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        })
        .detach();

        app
    }

    fn on_tick(&mut self, tick: u64, cx: &mut Context<Self>) {
        self.events = compute_events(&self.settings);

        if tick.is_multiple_of(5)
            && (self.settings.overlay.game_detection.enabled
                || self.settings.discord_rpc.require_sky_detection)
        {
            self.sky_process_running =
                is_process_running(&self.settings.overlay.game_detection.process_names)
                    .unwrap_or(false);
        }

        self.discord_rpc_presence = build_discord_rpc_presence(
            &self.settings,
            &self.events,
            &self.planner,
            self.sky_process_running,
            self.session_started_at_secs,
        );

        cx.notify();
    }

    fn set_page(&mut self, page: AppPage, cx: &mut Context<Self>) {
        self.active_page = page;
        cx.notify();
    }

    fn set_selected_date(&mut self, date: NaiveDate, cx: &mut Context<Self>) {
        self.selected_date = date;
        self.visible_month = NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or(date);
        cx.notify();
    }

    fn set_visible_month(&mut self, month_first: NaiveDate, cx: &mut Context<Self>) {
        self.visible_month = month_first;
        cx.notify();
    }

    fn set_theme(&mut self, mode: AppThemeMode, cx: &mut Context<Self>) {
        self.settings.theme = mode;
        save_settings(&self.settings);
        apply_appearance(&self.settings, cx);
        cx.notify();
    }

    pub fn update_planner(
        &mut self,
        mutate: impl FnOnce(&mut PlannerState),
        cx: &mut Context<Self>,
    ) {
        mutate(&mut self.planner);
        save_planner(&self.planner);
        cx.notify();
    }

    pub fn toggle_reminder(&mut self, event: &EventInstance, cx: &mut Context<Self>) {
        let key = event_reminder_key(event);
        if self.reminders.get(&key).copied() == Some(true) {
            self.reminders.remove(&key);
        } else {
            self.reminders.insert(key, true);
        }
        save_reminders(&self.reminders);
        cx.notify();
    }

    pub fn toggle_overlay_enabled(&mut self, cx: &mut Context<Self>) {
        self.settings.overlay.enabled = !self.settings.overlay.enabled;
        save_settings(&self.settings);
        cx.notify();
    }

    fn titlebar_breadcrumb(&self) -> String {
        let lang = self.settings.language;
        let page_label = translate(lang, self.active_page.title_key());
        if self.active_page == AppPage::Settings {
            format!(
                "{page_label} > {}",
                translate(lang, self.settings_tab.title_key())
            )
        } else {
            format!(
                "{} > {page_label}",
                translate(lang, self.active_page.section_key())
            )
        }
    }
}

impl Render for IsekaiApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let extra = extra_colors(&self.settings, cx);
        let today = Local::now().date_naive();

        let on_page_change: UiCallback<AppPage> = Rc::new({
            let entity = cx.entity();
            move |page, _, cx| {
                entity.update(cx, |this, cx| this.set_page(page, cx));
            }
        });
        let on_select_date: UiCallback<NaiveDate> = Rc::new({
            let entity = cx.entity();
            move |date, _, cx| {
                entity.update(cx, |this, cx| this.set_selected_date(date, cx));
            }
        });
        let on_month_change: UiCallback<NaiveDate> = Rc::new({
            let entity = cx.entity();
            move |month, _, cx| {
                entity.update(cx, |this, cx| this.set_visible_month(month, cx));
            }
        });
        let on_theme_change: UiCallback<AppThemeMode> = Rc::new({
            let entity = cx.entity();
            move |mode, _, cx| {
                entity.update(cx, |this, cx| this.set_theme(mode, cx));
            }
        });

        let on_toggle_overlay: UiAction = Rc::new({
            let entity = cx.entity();
            move |_, cx| {
                entity.update(cx, |this, cx| this.toggle_overlay_enabled(cx));
            }
        });
        let on_toggle_reminder: UiCallback<EventInstance> = Rc::new({
            let entity = cx.entity();
            move |event, _, cx| {
                entity.update(cx, |this, cx| this.toggle_reminder(&event, cx));
            }
        });

        let page_title = translate(self.settings.language, self.active_page.title_key());
        let page_content: AnyElement = match self.active_page {
            AppPage::Overview => render_overview_page(
                &self.events,
                &self.planner,
                &self.settings,
                &self.reminders,
                extra,
                on_toggle_overlay,
                on_toggle_reminder,
                cx,
            )
            .into_any_element(),
            AppPage::Calendar => render_calendar_page(self.selected_date, &self.planner, extra, cx)
                .into_any_element(),
            _ => v_flex()
                .w_full()
                .child(render_page_header_with_action(
                    &page_title,
                    page_description(self.active_page),
                    None,
                    cx,
                ))
                .child(
                    v_flex().p_5().gap_4().child(
                        Label::new(format!(
                            "{page_title} — porting in progress ({} upcoming events loaded)",
                            self.events.len()
                        ))
                        .text_sm()
                        .text_color(theme.muted_foreground),
                    ),
                )
                .into_any_element(),
        };

        v_flex()
            .size_full()
            .bg(extra.page_background)
            .text_color(theme.foreground)
            .child(
                TitleBar::new().child(
                    h_flex()
                        .items_center()
                        .gap_3()
                        .px_2()
                        .child(Label::new("Isekai").text_xs().font_semibold())
                        .child(div().h_4().w_px().bg(theme.sidebar_border))
                        .child(
                            Label::new(self.titlebar_breadcrumb())
                                .text_xs()
                                .font_medium()
                                .text_color(theme.muted_foreground),
                        ),
                ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(render_app_sidebar(
                        SidebarParams {
                            active_page: self.active_page,
                            selected_date: self.selected_date,
                            visible_month: self.visible_month,
                            today,
                            settings: self.settings.clone(),
                            planner: self.planner.clone(),
                            extra,
                            update_available_version: self.update_available_version.clone(),
                            on_page_change,
                            on_select_date,
                            on_month_change,
                            on_theme_change,
                        },
                        cx,
                    ))
                    .child(
                        v_flex()
                            .id("main-scroll-pane")
                            .flex_1()
                            .h_full()
                            .min_w_0()
                            .overflow_y_scrollbar()
                            .child(page_content),
                    ),
            )
    }
}

pub fn render_page_header_with_action(
    title: &str,
    description: &str,
    action: Option<AnyElement>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_2()
        .px_5()
        .py_4()
        .border_b_1()
        .border_color(theme.border)
        .bg(theme.background.opacity(0.85))
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    Label::new(title.to_string())
                        .text_xl()
                        .font_semibold()
                        .text_color(theme.foreground),
                )
                .child(
                    Label::new(description.to_string())
                        .text_xs()
                        .font_medium()
                        .text_color(theme.muted_foreground),
                ),
        )
        .when_some(action, |this, action| this.child(action))
}

fn page_description(page: AppPage) -> &'static str {
    match page {
        AppPage::Overview => "A compact command center for Sky time, timers, and personal goals.",
        AppPage::Overlay => "Passive click-through overlay controls for in-game use.",
        AppPage::Calendar => "Sky seasons, events, traveling spirits, and personal due dates.",
        AppPage::Routes => "Select a realm and area route to send to your overlay.",
        AppPage::CandleRuns => "Track candle run maps, wax totals, and group progress locally.",
        AppPage::Goals => "Manage local Sky goals and track currency targets.",
        AppPage::Collection => "Search Sky items and manage your local wishlist.",
        AppPage::DiscordRpc => "Show what you are doing in Sky on your Discord profile.",
        AppPage::Settings => "Appearance, event filters, hotkeys, and time display preferences.",
        AppPage::Updates => "Check release details and manage app updates.",
    }
}

fn compute_events(settings: &AppSettings) -> Vec<EventInstance> {
    generate_event_instances(
        Utc::now(),
        &EventGenerationSettings {
            events: settings.events.clone(),
            time_format: settings.display.time_format.clone(),
            local_time_zone: Some(settings.display.local_time_zone.clone()),
            overlay_max_events: settings.overlay.max_events,
        },
    )
}
