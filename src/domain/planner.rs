use std::{collections::HashMap, fs};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::settings::{config_dir, deep_merge_json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GoalStatus {
    Planned,
    Active,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannerGoal {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_guid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency_needed: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    pub status: GoalStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteFilterState {
    pub spirits: bool,
    pub winged_lights: bool,
}

impl Default for RouteFilterState {
    fn default() -> Self {
        Self {
            spirits: true,
            winged_lights: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveRouteState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realm_guid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area_guid: Option<String>,
    pub target_index: usize,
    pub filters: RouteFilterState,
    pub mini_map_expanded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteProgressState {
    pub completed_targets: HashMap<String, bool>,
    pub session_date: String,
}

impl Default for RouteProgressState {
    fn default() -> Self {
        Self {
            completed_targets: HashMap::new(),
            session_date: today_iso(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandleRunState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_run_guid: Option<String>,
    pub completed_groups: HashMap<String, bool>,
    pub session_date: String,
}

impl Default for CandleRunState {
    fn default() -> Self {
        Self {
            active_run_guid: None,
            completed_groups: HashMap::new(),
            session_date: today_iso(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarFilterState {
    pub events: bool,
    pub seasons: bool,
    pub traveling_spirits: bool,
    pub goals: bool,
}

impl Default for CalendarFilterState {
    fn default() -> Self {
        Self {
            events: true,
            seasons: true,
            traveling_spirits: true,
            goals: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannerState {
    pub goals: Vec<PlannerGoal>,
    pub wishlist: HashMap<String, bool>,
    pub completed_goals: HashMap<String, bool>,
    pub active_route: ActiveRouteState,
    pub route_progress: RouteProgressState,
    pub candle_run: CandleRunState,
    pub daily_route_sessions: HashMap<String, RouteProgressState>,
    pub calendar_filters: CalendarFilterState,
}

impl PlannerState {
    pub fn from_json_str(raw: &str) -> Self {
        serde_json::from_str::<serde_json::Value>(raw)
            .ok()
            .map(merge_planner_value)
            .unwrap_or_default()
    }
}

pub fn merge_planner_value(stored: serde_json::Value) -> PlannerState {
    let mut base = serde_json::to_value(PlannerState::default()).unwrap_or_default();
    deep_merge_json(&mut base, stored);
    serde_json::from_value::<PlannerState>(base).unwrap_or_default()
}

pub fn create_goal(
    title: &str,
    item_guid: Option<String>,
    currency_needed: Option<u32>,
    due_date: Option<String>,
    notes: Option<String>,
) -> PlannerGoal {
    PlannerGoal {
        id: Uuid::new_v4().to_string(),
        title: title.trim().to_string(),
        item_guid,
        currency_needed,
        due_date: due_date.filter(|s| !s.trim().is_empty()),
        status: GoalStatus::Planned,
        notes: notes.filter(|s| !s.trim().is_empty()),
        created_at: Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
    }
}

pub fn move_active_route_target(state: &mut PlannerState, direction: isize, target_count: usize) {
    if target_count == 0 {
        state.active_route.target_index = 0;
        return;
    }

    let len = target_count as isize;
    let current = state.active_route.target_index as isize;
    state.active_route.target_index = ((current + direction).rem_euclid(len)) as usize;
}

pub fn toggle_route_target_complete(state: &mut PlannerState, target_guid: &str) {
    if state
        .route_progress
        .completed_targets
        .get(target_guid)
        .copied()
        == Some(true)
    {
        state.route_progress.completed_targets.remove(target_guid);
    } else {
        state
            .route_progress
            .completed_targets
            .insert(target_guid.to_string(), true);
    }
    state.route_progress.session_date = today_iso();
}

pub fn reset_current_area_route(state: &mut PlannerState, target_guids: &[String]) {
    for guid in target_guids {
        state.route_progress.completed_targets.remove(guid);
    }
    state.route_progress.session_date = today_iso();
    state.active_route.target_index = 0;
}

pub fn reset_all_route_progress(state: &mut PlannerState) {
    state.route_progress.completed_targets.clear();
    state.route_progress.session_date = today_iso();
    state.active_route.target_index = 0;
    state.daily_route_sessions.clear();
}

pub fn set_active_candle_run(state: &mut PlannerState, run_guid: String) {
    state.candle_run.active_run_guid = Some(run_guid);
    state.candle_run.session_date = today_iso();
}

pub fn toggle_candle_group_complete(state: &mut PlannerState, group_key: &str) {
    if state.candle_run.completed_groups.get(group_key).copied() == Some(true) {
        state.candle_run.completed_groups.remove(group_key);
    } else {
        state
            .candle_run
            .completed_groups
            .insert(group_key.to_string(), true);
    }
    state.candle_run.session_date = today_iso();
}

pub fn reset_candle_run_progress(state: &mut PlannerState) {
    state.candle_run.completed_groups.clear();
    state.candle_run.session_date = today_iso();
}

pub fn candle_group_key(run_guid: &str, group_name: &str, index: usize) -> String {
    format!("{run_guid}:{index}:{group_name}")
}

pub fn today_iso() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

pub fn load_planner() -> PlannerState {
    let path = config_dir().join("planner.json");
    fs::read_to_string(path)
        .map(|raw| PlannerState::from_json_str(&raw))
        .unwrap_or_default()
}

pub fn save_planner(state: &PlannerState) {
    let dir = config_dir();
    if fs::create_dir_all(&dir).is_ok()
        && let Ok(json) = serde_json::to_string_pretty(state)
    {
        let _ = fs::write(dir.join("planner.json"), json);
    }
}

pub fn load_reminders() -> HashMap<String, bool> {
    let path = config_dir().join("reminders.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<HashMap<String, bool>>(&raw).ok())
        .map(|map| map.into_iter().filter(|(_, enabled)| *enabled).collect())
        .unwrap_or_default()
}

pub fn save_reminders(reminders: &HashMap<String, bool>) {
    let dir = config_dir();
    let filtered: HashMap<&String, &bool> = reminders.iter().filter(|(_, v)| **v).collect();
    if fs::create_dir_all(&dir).is_ok()
        && let Ok(json) = serde_json::to_string_pretty(&filtered)
    {
        let _ = fs::write(dir.join("reminders.json"), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_planner_state_safely() {
        let state = PlannerState::from_json_str(
            r#"{
                "goals": [{"id":"g1","title":"Wing Buff","status":"active","createdAt":"2026-01-01T00:00:00Z"}],
                "wishlist": {"item-1": true}
            }"#,
        );

        assert_eq!(state.goals.len(), 1);
        assert_eq!(state.wishlist.get("item-1"), Some(&true));
        assert!(state.active_route.filters.spirits);
        assert!(state.active_route.filters.winged_lights);
    }

    #[test]
    fn wraps_route_target_navigation_both_ways() {
        let mut state = PlannerState::default();
        move_active_route_target(&mut state, -1, 4);
        assert_eq!(state.active_route.target_index, 3);
        move_active_route_target(&mut state, 1, 4);
        assert_eq!(state.active_route.target_index, 0);
    }

    #[test]
    fn toggles_and_resets_route_progress() {
        let mut state = PlannerState::default();
        toggle_route_target_complete(&mut state, "t1");
        assert_eq!(
            state.route_progress.completed_targets.get("t1"),
            Some(&true)
        );

        toggle_route_target_complete(&mut state, "t1");
        assert!(!state.route_progress.completed_targets.contains_key("t1"));

        toggle_route_target_complete(&mut state, "t1");
        toggle_route_target_complete(&mut state, "t2");
        reset_current_area_route(&mut state, &["t1".to_string()]);
        assert!(!state.route_progress.completed_targets.contains_key("t1"));
        assert_eq!(
            state.route_progress.completed_targets.get("t2"),
            Some(&true)
        );
    }
}
