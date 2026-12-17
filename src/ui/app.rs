use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use chrono::{Datelike, Local, NaiveDate, Utc};
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Styled as _, Subscription, Window,
    component::{
        ActiveTheme as _, IndexPath, StyledExt as _, TitleBar, h_flex,
        input::{InputEvent, InputState},
        label::Label,
        scroll::ScrollableElement as _,
        select::{SearchableVec, SelectEvent, SelectState},
        slider::{SliderEvent, SliderState},
        v_flex,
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
        planner::{
            PlannerState, create_goal, load_planner, load_reminders, save_planner, save_reminders,
        },
        process::is_process_running,
        settings::{AppSettings, AppThemeMode, load_settings, save_settings},
    },
    theme::{apply_appearance, extra_colors},
};

use super::components::{LabeledOption, event_reminder_key};
use super::overlay_window::{OverlayWindowView, overlay_window_bounds, overlay_window_options};
use super::pages::{
    calendar::render_calendar_page,
    candle_runs::{CandleMapViewerState, CandleViewerMutator, render_candle_runs_page},
    collection::render_collection_page,
    goals::{GoalInputEntities, render_goals_page},
    overlay_settings::{OverlaySliderEntities, render_overlay_settings_page},
    overview::render_overview_page,
    routes::{
        RouteSelectEntities, build_area_options, build_realm_options, render_routes_page,
        resolve_selected_realm_and_area,
    },
};
use super::sidebar::{AppPage, SidebarParams, render_app_sidebar};
use super::{PlannerMutator, SettingsMutator, UiAction, UiCallback};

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
    pub overlay_sliders: OverlaySliderEntities,
    pub route_selects: RouteSelectEntities,
    pub goal_inputs: GoalInputEntities,
    pub collection_search: Entity<InputState>,
    pub candle_map_viewer: CandleMapViewerState,
    pub overlay_window: Option<(AnyWindowHandle, Entity<OverlayWindowView>)>,
    pub overlay_opening: bool,
    pub game_was_running: bool,
    pub game_started_at_ms: Option<i64>,
    pub game_shown_for_launch: bool,
    _subscriptions: Vec<Subscription>,
}

impl IsekaiApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = load_settings();
        let planner = load_planner();
        let reminders = load_reminders();
        let today = Local::now().date_naive();
        let visible_month =
            NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
        let session_started_at_secs = Utc::now().timestamp();
        let events = compute_events(&settings);

        let realm_options = build_realm_options();
        let (init_realm, init_area) = resolve_selected_realm_and_area(&planner);
        let realm_idx = init_realm
            .as_deref()
            .and_then(|guid| realm_options.iter().position(|opt| opt.value == guid))
            .map(IndexPath::new);
        let route_realm =
            cx.new(|cx| SelectState::new(SearchableVec::new(realm_options), realm_idx, window, cx));

        let area_options = init_realm
            .as_deref()
            .map(build_area_options)
            .unwrap_or_default();
        let area_idx = init_area
            .as_deref()
            .and_then(|guid| area_options.iter().position(|opt| opt.value == guid))
            .map(IndexPath::new);
        let route_area =
            cx.new(|cx| SelectState::new(SearchableVec::new(area_options), area_idx, window, cx));

        let goal_title = cx.new(|cx| InputState::new(window, cx).placeholder("e.g. Black Cape"));
        let goal_currency = cx.new(|cx| InputState::new(window, cx).placeholder("e.g. 50"));
        let goal_due_date = cx.new(|cx| InputState::new(window, cx).placeholder("YYYY-MM-DD"));
        let collection_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search items, types, or origins"));

        let launch_delay = cx.new(|_| {
            SliderState::new()
                .min(2.0)
                .max(5.0)
                .step(1.0)
                .default_value((settings.overlay.game_detection.startup_delay_ms / 1_000) as f32)
        });
        let opacity = cx.new(|_| {
            SliderState::new()
                .min(0.2)
                .max(1.0)
                .step(0.01)
                .default_value(settings.overlay.opacity)
        });
        let scale = cx.new(|_| {
            SliderState::new()
                .min(0.8)
                .max(1.4)
                .step(0.05)
                .default_value(settings.overlay.scale)
        });
        let max_events = cx.new(|_| {
            SliderState::new()
                .min(3.0)
                .max(8.0)
                .step(1.0)
                .default_value(settings.overlay.max_events as f32)
        });
        let corner_radius = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(32.0)
                .step(1.0)
                .default_value(settings.overlay.corner_radius as f32)
        });
        let mini_map_size = cx.new(|_| {
            SliderState::new()
                .min(220.0)
                .max(420.0)
                .step(10.0)
                .default_value(settings.overlay.mini_map.size as f32)
        });

        let subscriptions = vec![
            cx.subscribe(&launch_delay, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    let ms = (val.end().round() as u32).clamp(2, 5) * 1_000;
                    this.update_settings(|s| s.overlay.game_detection.startup_delay_ms = ms, cx);
                }
            }),
            cx.subscribe(&opacity, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    let v = val.end().clamp(0.2, 1.0);
                    this.update_settings(|s| s.overlay.opacity = v, cx);
                }
            }),
            cx.subscribe(&scale, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    let v = val.end().clamp(0.8, 1.4);
                    this.update_settings(|s| s.overlay.scale = v, cx);
                }
            }),
            cx.subscribe(&max_events, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    let v = (val.end().round() as usize).clamp(3, 8);
                    this.update_settings(|s| s.overlay.max_events = v, cx);
                }
            }),
            cx.subscribe(&corner_radius, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    let v = (val.end().round() as u32).min(32);
                    this.update_settings(|s| s.overlay.corner_radius = v, cx);
                }
            }),
            cx.subscribe(&mini_map_size, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    let v = (val.end().round() as u32).clamp(220, 420);
                    this.update_settings(|s| s.overlay.mini_map.size = v, cx);
                }
            }),
            cx.subscribe_in(
                &route_realm,
                window,
                |this, _, event: &SelectEvent<SearchableVec<LabeledOption>>, window, cx| {
                    if let SelectEvent::Confirm(Some(realm_guid)) = event {
                        let realm_guid = realm_guid.clone();
                        let next_areas = build_area_options(&realm_guid);
                        let first_area = next_areas.first().map(|opt| opt.value.clone());
                        this.route_selects.area.update(cx, |state, cx| {
                            state.set_items(SearchableVec::new(next_areas), window, cx);
                            if let Some(ref area_guid) = first_area {
                                state.set_selected_value(area_guid, window, cx);
                            } else {
                                state.set_selected_index(None, window, cx);
                            }
                        });
                        this.update_planner(
                            move |p| {
                                p.active_route.realm_guid = Some(realm_guid);
                                p.active_route.area_guid = first_area;
                                p.active_route.target_index = 0;
                            },
                            cx,
                        );
                    }
                },
            ),
            cx.subscribe_in(
                &route_area,
                window,
                |this, _, event: &SelectEvent<SearchableVec<LabeledOption>>, _, cx| {
                    if let SelectEvent::Confirm(Some(area_guid)) = event {
                        let area_guid = area_guid.clone();
                        this.update_planner(
                            move |p| {
                                p.active_route.area_guid = Some(area_guid);
                                p.active_route.target_index = 0;
                            },
                            cx,
                        );
                    }
                },
            ),
            cx.subscribe(&collection_search, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];

        let overlay_sliders = OverlaySliderEntities {
            launch_delay,
            opacity,
            scale,
            max_events,
            corner_radius,
            mini_map_size,
        };
        let route_selects = RouteSelectEntities {
            realm: route_realm,
            area: route_area,
        };
        let goal_inputs = GoalInputEntities {
            title: goal_title,
            currency: goal_currency,
            due_date: goal_due_date,
        };

        let mut app = Self {
            discord_rpc_status: DiscordRpcStatus {
                configured: crate::domain::discord_rpc::resolve_discord_client_id(
                    &settings.discord_rpc.client_id,
                )
                .is_some(),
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
            overlay_sliders,
            route_selects,
            goal_inputs,
            collection_search,
            candle_map_viewer: CandleMapViewerState::default(),
            overlay_window: None,
            overlay_opening: false,
            game_was_running: false,
            game_started_at_ms: None,
            game_shown_for_launch: false,
            _subscriptions: subscriptions,
        };

        app.sync_overlay_window(cx);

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

        if self.settings.overlay.game_detection.enabled {
            let now_ms = Utc::now().timestamp_millis();
            if self.sky_process_running && !self.game_was_running {
                self.game_started_at_ms = Some(now_ms);
                self.game_shown_for_launch = false;
            } else if !self.sky_process_running && self.game_was_running {
                self.game_started_at_ms = None;
                self.game_shown_for_launch = false;
                if self.settings.overlay.game_detection.hide_overlay_on_exit
                    && self.settings.overlay.enabled
                {
                    self.settings.overlay.enabled = false;
                    save_settings(&self.settings);
                }
            }
            self.game_was_running = self.sky_process_running;

            if self.sky_process_running
                && self.settings.overlay.game_detection.show_overlay_on_start
                && !self.game_shown_for_launch
                && let Some(started_at) = self.game_started_at_ms
                && now_ms - started_at
                    >= i64::from(self.settings.overlay.game_detection.startup_delay_ms)
            {
                self.game_shown_for_launch = true;
                if !self.settings.overlay.enabled {
                    self.settings.overlay.enabled = true;
                    save_settings(&self.settings);
                }
            }
        }

        self.discord_rpc_presence = build_discord_rpc_presence(
            &self.settings,
            &self.events,
            &self.planner,
            self.sky_process_running,
            self.session_started_at_secs,
        );

        self.sync_overlay_window(cx);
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

    pub fn update_settings(
        &mut self,
        mutate: impl FnOnce(&mut AppSettings),
        cx: &mut Context<Self>,
    ) {
        mutate(&mut self.settings);
        self.settings = self.settings.clone().sanitize();
        save_settings(&self.settings);
        apply_appearance(&self.settings, cx);
        self.events = compute_events(&self.settings);
        self.sync_overlay_window(cx);
        cx.notify();
    }

    pub fn add_goal_from_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.goal_inputs.title.read(cx).value().to_string();
        if title.trim().is_empty() {
            return;
        }
        let currency_str = self.goal_inputs.currency.read(cx).value().to_string();
        let currency_needed = currency_str.trim().parse::<u32>().ok();
        let due_date_str = self.goal_inputs.due_date.read(cx).value().to_string();
        let due_date = if due_date_str.trim().is_empty() {
            None
        } else {
            Some(due_date_str.trim().to_string())
        };

        let goal = create_goal(&title, None, currency_needed, due_date, None);
        self.update_planner(
            move |p| {
                p.goals.insert(0, goal);
            },
            cx,
        );

        self.goal_inputs
            .title
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.goal_inputs
            .currency
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.goal_inputs
            .due_date
            .update(cx, |state, cx| state.set_value("", window, cx));
    }

    pub fn update_planner_boxed(&mut self, mutate: PlannerMutator, cx: &mut Context<Self>) {
        mutate(&mut self.planner);
        save_planner(&self.planner);
        self.sync_overlay_window(cx);
        cx.notify();
    }

    pub fn update_planner(
        &mut self,
        mutate: impl FnOnce(&mut PlannerState),
        cx: &mut Context<Self>,
    ) {
        mutate(&mut self.planner);
        save_planner(&self.planner);
        self.sync_overlay_window(cx);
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
        self.sync_overlay_window(cx);
        cx.notify();
    }

    pub fn sync_overlay_window(&mut self, cx: &mut Context<Self>) {
        if self.settings.overlay.enabled {
            if let Some((handle, view)) = &self.overlay_window {
                let events = self.events.clone();
                let settings = self.settings.clone();
                let planner = self.planner.clone();
                let bounds = overlay_window_bounds(&settings, &planner, cx);
                let alive = handle.update(cx, |_, window, cx| {
                    window.resize(bounds.size);
                    view.update(cx, |overlay, cx| {
                        overlay.events = events;
                        overlay.settings = settings;
                        overlay.planner = planner;
                        cx.notify();
                    });
                });
                if alive.is_err() {
                    self.overlay_window = None;
                } else {
                    return;
                }
            }

            if self.overlay_opening {
                return;
            }
            self.overlay_opening = true;
            let options = overlay_window_options(&self.settings, &self.planner, cx);
            let events = self.events.clone();
            let settings = self.settings.clone();
            let planner = self.planner.clone();
            let task = gpui_kit::open_window(options, cx, move |_, cx| {
                cx.new(|_| OverlayWindowView {
                    events,
                    settings,
                    planner,
                })
            });

            cx.spawn(async move |this, cx| {
                let opened = task.await;
                let _ = this.update(cx, |app, cx| {
                    app.overlay_opening = false;
                    if let Ok((handle, view)) = opened {
                        if app.settings.overlay.enabled {
                            app.overlay_window = Some((handle, view));
                        } else {
                            let _ = handle.update(cx, |_, window, _| window.remove_window());
                        }
                    }
                });
            })
            .detach();
        } else if let Some((handle, _)) = self.overlay_window.take() {
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }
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

        let on_update_settings: UiCallback<SettingsMutator> = Rc::new({
            let entity = cx.entity();
            move |mutate, _, cx| {
                entity.update(cx, |this, cx| this.update_settings(mutate, cx));
            }
        });
        let on_update_planner: UiCallback<PlannerMutator> = Rc::new({
            let entity = cx.entity();
            move |mutate, _, cx| {
                entity.update(cx, |this, cx| this.update_planner_boxed(mutate, cx));
            }
        });
        let on_candle_viewer: UiCallback<CandleViewerMutator> = Rc::new({
            let entity = cx.entity();
            move |mutate, _, cx| {
                entity.update(cx, |this, cx| {
                    mutate(&mut this.candle_map_viewer);
                    cx.notify();
                });
            }
        });
        let on_add_goal: UiAction = Rc::new({
            let entity = cx.entity();
            move |window, cx| {
                entity.update(cx, |this, cx| this.add_goal_from_inputs(window, cx));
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
            AppPage::Overlay => render_overlay_settings_page(
                &self.settings,
                &self.events,
                &self.planner,
                &self.overlay_sliders,
                extra,
                on_update_settings,
                cx,
            )
            .into_any_element(),
            AppPage::Calendar => render_calendar_page(self.selected_date, &self.planner, extra, cx)
                .into_any_element(),
            AppPage::Routes => render_routes_page(
                &self.planner,
                &self.route_selects,
                extra,
                on_update_planner,
                cx,
            )
            .into_any_element(),
            AppPage::CandleRuns => render_candle_runs_page(
                &self.planner,
                &self.candle_map_viewer,
                extra,
                on_update_planner,
                on_candle_viewer,
                cx,
            )
            .into_any_element(),
            AppPage::Goals => render_goals_page(
                &self.planner,
                &self.goal_inputs,
                extra,
                on_add_goal,
                on_update_planner,
                cx,
            )
            .into_any_element(),
            AppPage::Collection => render_collection_page(
                &self.planner,
                &self.collection_search,
                extra,
                on_update_planner,
                cx,
            )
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
