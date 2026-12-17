use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{Activity, ActivityType, Assets, Button, Timestamps},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    events::EventInstance,
    planner::{PlannerState, candle_group_key},
    settings::{AppSettings, DiscordRpcMode, DiscordRpcSafePreset, OverlayMode},
    skygame::{
        SkyActiveRoute, SkyRouteFilters, SkyRouteProgress, count_candle_group_wax, sky_game_data,
    },
};

const DISCORD_CLIENT_ID: Option<&str> = Some(match option_env!("ISEKAI_DISCORD_CLIENT_ID") {
    Some(client_id) => client_id,
    None => "1515376218478743613",
});
const DISCORD_ACTIVITY_NAME: &str = "Sky: COTL w/ Isekai";
pub const ISEKAI_DISCORD_URL: &str = "https://builtbyshnk.github.io/isekai_skycotl/";
const MAX_DISCORD_FIELD_LENGTH: usize = 128;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscordRpcButtonPayload {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscordRpcPresencePayload {
    pub details: String,
    pub state: String,
    pub large_image_key: String,
    pub large_image_text: String,
    pub small_image_key: String,
    pub small_image_text: String,
    pub start_timestamp: Option<i64>,
    pub end_timestamp: Option<i64>,
    pub buttons: Vec<DiscordRpcButtonPayload>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscordRpcStatus {
    pub configured: bool,
    pub connected: bool,
    pub active: bool,
    pub last_error: Option<String>,
}

#[derive(Default)]
pub struct DiscordRpcManager {
    client: Option<DiscordIpcClient>,
    client_id: Option<String>,
    connected: bool,
    active: bool,
    last_error: Option<String>,
}

impl DiscordRpcManager {
    pub fn status(&self, override_client_id: &str) -> DiscordRpcStatus {
        DiscordRpcStatus {
            configured: resolve_discord_client_id(override_client_id).is_some(),
            connected: self.connected,
            active: self.active,
            last_error: self.last_error.clone(),
        }
    }

    pub fn update(
        &mut self,
        payload: &DiscordRpcPresencePayload,
        override_client_id: &str,
    ) -> Result<DiscordRpcStatus, String> {
        let Some(client_id) = resolve_discord_client_id(override_client_id) else {
            let _ = self.clear();
            return Ok(self.status(override_client_id));
        };

        self.ensure_connected(&client_id)?;
        let activity = build_discord_activity(payload);

        if let Some(client) = self.client.as_mut() {
            match client.set_activity(activity.clone()) {
                Ok(()) => {
                    self.connected = true;
                    self.active = true;
                    self.last_error = None;
                    Ok(self.status(override_client_id))
                }
                Err(error) => {
                    self.connected = false;
                    self.client = None;
                    self.client_id = None;
                    self.last_error = Some(error.to_string());
                    self.ensure_connected(&client_id)?;
                    let client = self
                        .client
                        .as_mut()
                        .ok_or_else(|| "Discord RPC client unavailable".to_string())?;
                    client
                        .set_activity(activity)
                        .map_err(|retry_error| self.set_error(retry_error.to_string()))?;
                    self.connected = true;
                    self.active = true;
                    self.last_error = None;
                    Ok(self.status(override_client_id))
                }
            }
        } else {
            Err(self.set_error("Discord RPC client unavailable".to_string()))
        }
    }

    pub fn clear(&mut self) -> Result<(), String> {
        if let Some(client) = self.client.as_mut()
            && let Err(error) = client.clear_activity()
        {
            self.connected = false;
            self.client = None;
            self.client_id = None;
            self.active = false;
            return Err(self.set_error(error.to_string()));
        }

        self.active = false;
        self.last_error = None;
        Ok(())
    }

    fn ensure_connected(&mut self, client_id: &str) -> Result<(), String> {
        if self.connected && self.client.is_some() && self.client_id.as_deref() == Some(client_id) {
            return Ok(());
        }

        if self.client.is_some() {
            let _ = self.clear();
        }

        let mut client = DiscordIpcClient::new(client_id);
        client
            .connect()
            .map_err(|error| self.set_error(error.to_string()))?;

        self.client = Some(client);
        self.client_id = Some(client_id.to_string());
        self.connected = true;
        self.last_error = None;
        Ok(())
    }

    fn set_error(&mut self, error: String) -> String {
        self.last_error = Some(error.clone());
        error
    }
}

pub fn resolve_discord_client_id(override_client_id: &str) -> Option<String> {
    let trimmed = override_client_id.trim();
    if !trimmed.is_empty() {
        return Some(trimmed.to_string());
    }

    DISCORD_CLIENT_ID
        .map(str::trim)
        .filter(|client_id| !client_id.is_empty())
        .map(ToOwned::to_owned)
}

#[derive(Debug, Clone)]
struct PresenceSource {
    details: String,
    state: String,
    end_timestamp: Option<i64>,
}

pub fn build_discord_rpc_presence(
    settings: &AppSettings,
    events: &[EventInstance],
    planner: &PlannerState,
    sky_process_running: bool,
    session_started_at_secs: i64,
) -> Option<DiscordRpcPresencePayload> {
    if !settings.discord_rpc.enabled
        || (settings.discord_rpc.require_sky_detection && !sky_process_running)
    {
        return None;
    }

    let source = select_presence_source(settings, events, planner);
    let buttons = if settings.discord_rpc.show_buttons {
        vec![DiscordRpcButtonPayload {
            label: "Get Isekai ✨".to_string(),
            url: ISEKAI_DISCORD_URL.to_string(),
        }]
    } else {
        Vec::new()
    };

    Some(DiscordRpcPresencePayload {
        details: clamp_discord_field(&source.details),
        state: clamp_discord_field(&source.state),
        large_image_key: "sky_poster".to_string(),
        large_image_text: "Sky: Children of the Light".to_string(),
        small_image_key: "isekai_logo".to_string(),
        small_image_text: "Isekai".to_string(),
        start_timestamp: Some(session_started_at_secs),
        end_timestamp: source.end_timestamp,
        buttons,
    })
}

fn select_presence_source(
    settings: &AppSettings,
    events: &[EventInstance],
    planner: &PlannerState,
) -> PresenceSource {
    match settings.discord_rpc.mode {
        DiscordRpcMode::Events => event_presence(events)
            .unwrap_or_else(|| preset_presence(settings.discord_rpc.safe_preset)),
        DiscordRpcMode::CandleRun => candle_run_presence(planner)
            .unwrap_or_else(|| preset_presence(settings.discord_rpc.safe_preset)),
        DiscordRpcMode::Route => route_presence(planner)
            .unwrap_or_else(|| preset_presence(settings.discord_rpc.safe_preset)),
        DiscordRpcMode::Goals => goals_presence(planner)
            .unwrap_or_else(|| preset_presence(settings.discord_rpc.safe_preset)),
        DiscordRpcMode::Overlay => overlay_presence(settings),
        DiscordRpcMode::Auto => event_presence(events)
            .or_else(|| candle_run_presence(planner))
            .or_else(|| route_presence(planner))
            .or_else(|| goals_presence(planner))
            .unwrap_or_else(|| overlay_presence(settings)),
    }
}

fn event_presence(events: &[EventInstance]) -> Option<PresenceSource> {
    let event = events.iter().find(|candidate| {
        matches!(
            candidate.status.as_str(),
            "active" | "preparing" | "upcoming" | "endingSoon"
        )
    })?;

    let end_timestamp = if event.status == "upcoming" {
        timestamp_seconds(Some(event.starts_at_utc.as_str()))
    } else {
        timestamp_seconds(event.ends_at_utc.as_deref())
    };
    let state = [event.location.as_deref(), event.phase_label.as_deref()]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" - ");
    let details = if matches!(event.status.as_str(), "active" | "endingSoon") {
        format!("Tracking {}", event.title)
    } else {
        format!("Waiting for {}", event.title)
    };

    Some(PresenceSource {
        details,
        state: if state.is_empty() {
            "Playing Sky with Isekai".to_string()
        } else {
            state
        },
        end_timestamp,
    })
}

fn candle_run_presence(planner: &PlannerState) -> Option<PresenceSource> {
    let data = sky_game_data();
    let run_guid = planner.candle_run.active_run_guid.clone().or_else(|| {
        data.candle_runs()
            .first()
            .and_then(|run| run["guid"].as_str())
            .map(str::to_string)
    })?;
    let run = data.candle_run(&run_guid)?;
    let groups = run["groups"].as_array()?;
    let completed_group_count = groups
        .iter()
        .enumerate()
        .filter(|(index, group)| {
            let key = candle_group_key(&run_guid, group["name"].as_str().unwrap_or(""), *index);
            planner.candle_run.completed_groups.get(&key).copied() == Some(true)
        })
        .count();
    let total_wax = groups.iter().map(count_candle_group_wax).sum::<i64>();
    let completed_wax = groups
        .iter()
        .enumerate()
        .filter(|(index, group)| {
            let key = candle_group_key(&run_guid, group["name"].as_str().unwrap_or(""), *index);
            planner.candle_run.completed_groups.get(&key).copied() == Some(true)
        })
        .map(|(_, group)| count_candle_group_wax(group))
        .sum::<i64>();

    Some(PresenceSource {
        details: format!(
            "Candle run: {}",
            run["name"].as_str().unwrap_or("Sky route")
        ),
        state: format!(
            "{completed_group_count}/{} groups, {completed_wax}/{total_wax} wax",
            groups.len()
        ),
        end_timestamp: None,
    })
}

fn route_presence(planner: &PlannerState) -> Option<PresenceSource> {
    let data = sky_game_data();
    let area_guid = planner.active_route.area_guid.as_deref()?;
    let active_route = SkyActiveRoute {
        area_guid: Some(area_guid.to_string()),
        target_index: planner.active_route.target_index,
        filters: SkyRouteFilters {
            spirits: Some(planner.active_route.filters.spirits),
            winged_lights: Some(planner.active_route.filters.winged_lights),
        },
    };
    let progress = SkyRouteProgress {
        completed_targets: planner.route_progress.completed_targets.clone(),
    };
    let active = data.active_route_target(Some(&active_route), Some(&progress))?;
    let area = data.area(area_guid)?;
    let realm_name = area["realmName"].as_str().unwrap_or("");
    let area_name = area["name"].as_str().unwrap_or("Sky route");
    let details = if realm_name.is_empty() {
        format!("Route: {area_name}")
    } else {
        format!("Route: {realm_name} - {area_name}")
    };

    Some(PresenceSource {
        details,
        state: format!(
            "{}/{} targets complete",
            active["completedCount"].as_u64().unwrap_or(0),
            active["total"].as_u64().unwrap_or(0),
        ),
        end_timestamp: None,
    })
}

fn goals_presence(planner: &PlannerState) -> Option<PresenceSource> {
    let open_goals = planner
        .goals
        .iter()
        .filter(|goal| goal.status != super::planner::GoalStatus::Done)
        .collect::<Vec<_>>();
    if open_goals.is_empty() {
        return None;
    }

    let mut due_dates = open_goals
        .iter()
        .filter_map(|goal| goal.due_date.as_deref())
        .collect::<Vec<_>>();
    due_dates.sort_unstable();
    let state = if let Some(due_date) = due_dates.first() {
        format!("{} open goals, next due {due_date}", open_goals.len())
    } else {
        format!("{} open goals with Isekai", open_goals.len())
    };

    Some(PresenceSource {
        details: "Tracking Sky goals".to_string(),
        state,
        end_timestamp: None,
    })
}

fn overlay_presence(settings: &AppSettings) -> PresenceSource {
    let mode_label = match settings.overlay.mode {
        OverlayMode::Clock => "clock",
        OverlayMode::Route => "route",
        OverlayMode::MiniMap => "mini map",
        OverlayMode::ClockRoute => "clock + route",
    };

    PresenceSource {
        details: "Using Isekai overlay".to_string(),
        state: format!("{mode_label} mode for Sky"),
        end_timestamp: None,
    }
}

fn preset_presence(preset: DiscordRpcSafePreset) -> PresenceSource {
    match preset {
        DiscordRpcSafePreset::FarmingWax => PresenceSource {
            details: "Planning candle run".to_string(),
            state: "Playing Sky with Isekai".to_string(),
            end_timestamp: None,
        },
        DiscordRpcSafePreset::TrackingGoals => PresenceSource {
            details: "Tracking Sky goals".to_string(),
            state: "Using Isekai for Sky".to_string(),
            end_timestamp: None,
        },
        DiscordRpcSafePreset::WatchingTimers => PresenceSource {
            details: "Watching Sky timers".to_string(),
            state: "Using Isekai for Sky".to_string(),
            end_timestamp: None,
        },
        DiscordRpcSafePreset::Planning => PresenceSource {
            details: "Planning a Sky session".to_string(),
            state: "Using Isekai for Sky".to_string(),
            end_timestamp: None,
        },
    }
}

fn build_discord_activity(payload: &DiscordRpcPresencePayload) -> Activity<'_> {
    let mut activity = Activity::new()
        .activity_type(ActivityType::Playing)
        .name(DISCORD_ACTIVITY_NAME)
        .details(payload.details.as_str())
        .state(payload.state.as_str())
        .assets(
            Assets::new()
                .large_image(payload.large_image_key.as_str())
                .large_text(payload.large_image_text.as_str())
                .small_image(payload.small_image_key.as_str())
                .small_text(payload.small_image_text.as_str()),
        );

    let mut timestamps = Timestamps::new();
    let has_timestamps = payload.start_timestamp.is_some() || payload.end_timestamp.is_some();
    if let Some(start) = payload.start_timestamp {
        timestamps = timestamps.start(start);
    }
    if let Some(end) = payload.end_timestamp {
        timestamps = timestamps.end(end);
    }
    if has_timestamps {
        activity = activity.timestamps(timestamps);
    }

    if !payload.buttons.is_empty() {
        activity = activity.buttons(
            payload
                .buttons
                .iter()
                .take(2)
                .map(|button| Button::new(button.label.as_str(), button.url.as_str()))
                .collect(),
        );
    }

    activity
}

fn timestamp_seconds(value: Option<&str>) -> Option<i64> {
    let value = value?;
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|instant| instant.timestamp())
}

fn clamp_discord_field(value: &str) -> String {
    if value.chars().count() <= MAX_DISCORD_FIELD_LENGTH {
        return value.to_string();
    }

    let truncated: String = value.chars().take(MAX_DISCORD_FIELD_LENGTH - 3).collect();
    format!("{truncated}...")
}

pub fn format_discord_elapsed(start_timestamp: Option<i64>, now_secs: i64) -> String {
    let Some(start) = start_timestamp else {
        return "00:00 elapsed".to_string();
    };
    let elapsed = (now_secs - start).max(0);
    let hours = elapsed / 3600;
    let minutes = (elapsed % 3600) / 60;
    let seconds = elapsed % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02} elapsed")
    } else {
        format!("{minutes:02}:{seconds:02} elapsed")
    }
}

pub fn _unused_json_ref(_: &Value) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_presence_when_sky_detection_required_and_not_running() {
        let settings = AppSettings::default();
        let planner = PlannerState::default();
        let presence = build_discord_rpc_presence(&settings, &[], &planner, false, 1_700_000_000);
        assert!(presence.is_none());
    }

    #[test]
    fn builds_presence_when_sky_is_running() {
        let settings = AppSettings::default();
        let planner = PlannerState::default();
        let presence =
            build_discord_rpc_presence(&settings, &[], &planner, true, 1_700_000_000).unwrap();
        assert!(!presence.details.is_empty());
        assert_eq!(presence.buttons.len(), 1);
    }

    #[test]
    fn clamps_long_discord_fields() {
        let long = "x".repeat(200);
        let clamped = clamp_discord_field(&long);
        assert_eq!(clamped.len(), MAX_DISCORD_FIELD_LENGTH);
        assert!(clamped.ends_with("..."));
    }
}
