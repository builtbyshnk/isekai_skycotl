use gpui_kit::{
    App, IntoElement, ParentElement as _, Styled as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Icon, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        label::Label,
        separator::Separator,
        text::TextView,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};
use serde::Deserialize;

use crate::{
    domain::{i18n::translate, settings::AppSettings},
    http::blocking_client,
    theme::SemanticExtraColors,
    ui::{
        UiAction,
        app::render_page_header_with_action,
        components::{card_container, card_header, pill_badge},
    },
};

const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/builtbyshnk/isekai_skycotl/releases/latest";
const GITHUB_RELEASES_PAGE: &str = "https://github.com/builtbyshnk/isekai_skycotl/releases";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    Current,
    Available,
    Error,
}

#[derive(Debug, Clone)]
pub struct AppUpdateState {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release_date: Option<String>,
    pub release_notes: String,
    pub release_url: String,
    pub status: UpdateStatus,
    pub error: Option<String>,
}

impl Default for AppUpdateState {
    fn default() -> Self {
        Self {
            current_version: env!("CARGO_PKG_VERSION").to_string(),
            latest_version: None,
            release_date: None,
            release_notes: String::new(),
            release_url: GITHUB_RELEASES_PAGE.to_string(),
            status: UpdateStatus::Idle,
            error: None,
        }
    }
}

#[derive(Deserialize)]
struct GithubReleasePayload {
    tag_name: Option<String>,
    published_at: Option<String>,
    body: Option<String>,
    html_url: Option<String>,
}

pub fn fetch_latest_release() -> Result<(String, Option<String>, String, String), String> {
    let resp = blocking_client()
        .get(GITHUB_RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|err| format!("Failed to reach GitHub Releases: {err}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub Releases returned {}", resp.status()));
    }

    let payload: GithubReleasePayload = resp
        .json()
        .map_err(|err| format!("Invalid GitHub release payload: {err}"))?;

    let raw_tag = payload.tag_name.unwrap_or_default();
    let version = raw_tag.strip_prefix('v').unwrap_or(&raw_tag).to_string();
    let notes = payload.body.unwrap_or_default();
    let url = payload
        .html_url
        .unwrap_or_else(|| GITHUB_RELEASES_PAGE.to_string());
    Ok((version, payload.published_at, notes, url))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        v.trim()
            .strip_prefix('v')
            .unwrap_or(v.trim())
            .split('.')
            .filter_map(|p| p.parse::<u64>().ok())
            .collect()
    };
    let c = parse(current);
    let l = parse(latest);
    l > c
}

pub fn render_updates_page(
    settings: &AppSettings,
    update_state: &AppUpdateState,
    extra: SemanticExtraColors,
    on_check_updates: UiAction,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let lang = settings.language;
    let checking = update_state.status == UpdateStatus::Checking;

    let check_btn = Button::new("updates-check")
        .secondary()
        .disabled(checking)
        .icon(Icon::new(IconName::RefreshCw).size_4())
        .label(if checking {
            "Checking...".to_string()
        } else {
            translate(lang, "common.check")
        })
        .on_click(move |_, window, cx| on_check_updates(window, cx));

    let release_url = update_state.release_url.clone();
    let open_btn = Button::new("updates-open-release")
        .primary()
        .icon(Icon::new(IconName::ExternalLink).size_4())
        .label("View release")
        .on_click(move |_, _, cx| cx.open_url(&release_url));

    let header_actions = h_flex().gap_2().child(check_btn).child(open_btn);

    let status_title = match update_state.status {
        UpdateStatus::Available => format!(
            "Update available: v{}",
            update_state.latest_version.as_deref().unwrap_or("")
        ),
        UpdateStatus::Current => "You're up to date".to_string(),
        UpdateStatus::Checking => "Checking for updates...".to_string(),
        UpdateStatus::Error => "Update check failed".to_string(),
        UpdateStatus::Idle => "Check for updates".to_string(),
    };

    let changelog_title = update_state
        .latest_version
        .as_deref()
        .map(|v| format!("Release notes for v{v}"))
        .unwrap_or_else(|| "Release notes".to_string());

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            &translate(lang, "nav.updates"),
            "Check GitHub Releases for new desktop builds and release notes.",
            Some(header_actions.into_any_element()),
            cx,
        ))
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_4()
                .p_5()
                .child(
                    div().flex_1().min_w_0().child(
                        card_container(extra, cx)
                            .child(card_header(&status_title, None, cx))
                            .child(
                                v_flex()
                                    .gap_4()
                                    .px_4()
                                    .pb_4()
                                    .when(update_state.status == UpdateStatus::Available, |this| {
                                        let ver = update_state
                                            .latest_version
                                            .as_deref()
                                            .unwrap_or("");
                                        this.child(
                                            div()
                                                .p_3()
                                                .rounded(px(8.))
                                                .border_1()
                                                .border_color(theme.primary.opacity(0.3))
                                                .bg(theme.primary.opacity(0.1))
                                                .child(
                                                    Label::new(format!(
                                                        "Version {ver} is available on GitHub Releases."
                                                    ))
                                                    .text_sm()
                                                    .text_color(theme.primary),
                                                ),
                                        )
                                    })
                                    .when_some(update_state.error.as_ref(), |this, err| {
                                        this.child(
                                            div()
                                                .p_3()
                                                .rounded(px(8.))
                                                .border_1()
                                                .border_color(theme.danger.opacity(0.4))
                                                .bg(theme.danger.opacity(0.1))
                                                .child(
                                                    Label::new(err.clone())
                                                        .text_sm()
                                                        .text_color(theme.danger),
                                                ),
                                        )
                                    })
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        Label::new(changelog_title)
                                                            .text_sm()
                                                            .font_semibold()
                                                            .text_color(theme.foreground),
                                                    )
                                                    .when(
                                                        update_state.status == UpdateStatus::Current,
                                                        |this| {
                                                            this.child(pill_badge(
                                                                "Installed",
                                                                theme.secondary,
                                                                theme.border,
                                                                theme.secondary_foreground,
                                                                true,
                                                            ))
                                                        },
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .w_full()
                                                    .max_h(px(420.))
                                                    .overflow_hidden()
                                                    .p_3()
                                                    .rounded(px(8.))
                                                    .border_1()
                                                    .border_color(theme.border)
                                                    .bg(extra.card.opacity(0.7))
                                                    .child(
                                                        if update_state.release_notes.is_empty() {
                                                            Label::new("No release notes loaded yet.")
                                                                .text_sm()
                                                                .text_color(theme.muted_foreground)
                                                                .into_any_element()
                                                        } else {
                                                            TextView::markdown(
                                                                "updates-changelog",
                                                                update_state.release_notes.clone(),
                                                            )
                                                            .into_any_element()
                                                        },
                                                    ),
                                            ),
                                    ),
                            ),
                    ),
                )
                .child(
                    div().w(px(340.)).flex_shrink_0().child(
                        card_container(extra, cx)
                            .child(card_header(
                                "Update Details",
                                Some("Simple status for this installed app."),
                                cx,
                            ))
                            .child(
                                v_flex()
                                    .gap_3()
                                    .px_4()
                                    .pb_4()
                                    .child(detail_row(
                                        "Installed version",
                                        &update_state.current_version,
                                        cx,
                                    ))
                                    .child(detail_row(
                                        "Newest version",
                                        update_state
                                            .latest_version
                                            .as_deref()
                                            .unwrap_or(&update_state.current_version),
                                        cx,
                                    ))
                                    .child(detail_row(
                                        "Release date",
                                        update_state
                                            .release_date
                                            .as_deref()
                                            .and_then(|s| s.split('T').next())
                                            .unwrap_or("Unknown"),
                                        cx,
                                    ))
                                    .child(Separator::horizontal())
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .p_3()
                                            .rounded(px(8.))
                                            .border_1()
                                            .border_color(theme.border)
                                            .bg(theme.muted.opacity(0.2))
                                            .child(
                                                Label::new(
                                                    if update_state.status
                                                        == UpdateStatus::Available
                                                    {
                                                        "Ready when you are"
                                                    } else {
                                                        "Nothing to do right now"
                                                    },
                                                )
                                                .text_sm()
                                                .font_semibold()
                                                .text_color(theme.foreground),
                                            )
                                            .child(
                                                Label::new(
                                                    if update_state.status
                                                        == UpdateStatus::Available
                                                    {
                                                        "Open the GitHub release page to download the latest build for your platform."
                                                    } else {
                                                        "The app checks for updates when it opens. You can also check again manually."
                                                    },
                                                )
                                                .text_xs()
                                                .text_color(theme.muted_foreground),
                                            ),
                                    ),
                            ),
                    ),
                ),
        )
}

fn detail_row(label: &str, value: &str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(px(6.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.muted.opacity(0.25))
        .child(
            Label::new(label.to_string())
                .text_xs()
                .text_color(theme.muted_foreground),
        )
        .child(
            Label::new(value.to_string())
                .text_xs()
                .font_semibold()
                .text_color(theme.foreground),
        )
}
