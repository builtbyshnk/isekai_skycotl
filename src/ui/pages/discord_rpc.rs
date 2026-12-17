use chrono::Utc;
use gpui_kit::{
    Entity, IntoElement, ParentElement as _, Styled as _, StyledImage as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputState},
        label::Label,
        separator::Separator,
        v_flex,
    },
    div, img,
    prelude::FluentBuilder as _,
    px,
};

use crate::{
    domain::{
        discord_rpc::{
            DiscordRpcPresencePayload, DiscordRpcStatus, ISEKAI_DISCORD_URL, format_discord_elapsed,
        },
        i18n::translate,
        settings::{AppSettings, DiscordRpcMode, DiscordRpcSafePreset},
    },
    theme::SemanticExtraColors,
    ui::{
        SettingsMutator, UiAction, UiCallback,
        app::render_page_header_with_action,
        components::{card_container, card_header, choice_button, pill_badge},
        pages::overlay_settings::setting_switch_row,
    },
};

const SKY_POSTER_URL: &str = "https://is1-ssl.mzstatic.com/image/thumb/Purple211/v4/8e/db/0e/8edb0e02-f701-cd7c-1303-770b12405dcb/AppIcon-0-0-1x_U007emarketing-0-5-0-85-220.png/512x512bb.jpg";

#[allow(clippy::too_many_arguments)]
pub fn render_discord_rpc_page(
    settings: &AppSettings,
    sky_process_running: bool,
    status: &DiscordRpcStatus,
    presence: Option<&DiscordRpcPresencePayload>,
    client_id_input: &Entity<InputState>,
    extra: SemanticExtraColors,
    on_update_settings: UiCallback<SettingsMutator>,
    on_test_without_sky: UiAction,
    cx: &gpui_kit::App,
) -> impl IntoElement {
    let theme = cx.theme();
    let lang = settings.language;
    let now_secs = Utc::now().timestamp();

    let availability = if !status.configured {
        translate(lang, "discordRpc.status.missingClientId")
    } else if !settings.discord_rpc.enabled {
        translate(lang, "discordRpc.status.disabled")
    } else if settings.discord_rpc.require_sky_detection && !sky_process_running {
        translate(lang, "discordRpc.status.waitingForSky")
    } else if status.active {
        translate(lang, "discordRpc.status.active")
    } else {
        translate(lang, "discordRpc.status.ready")
    };

    let availability_desc = if !settings.discord_rpc.enabled {
        translate(lang, "discordRpc.status.disabled.description")
    } else if settings.discord_rpc.require_sky_detection && !sky_process_running {
        translate(lang, "discordRpc.status.waitingForSky.description")
    } else if status.active {
        translate(lang, "discordRpc.status.active.description")
    } else {
        translate(lang, "discordRpc.status.ready.description")
    };

    let mode_options = [
        (
            DiscordRpcMode::Auto,
            "discordRpc.mode.auto",
            "discordRpc.mode.auto.description",
        ),
        (
            DiscordRpcMode::Events,
            "discordRpc.mode.events",
            "discordRpc.mode.events.description",
        ),
        (
            DiscordRpcMode::CandleRun,
            "discordRpc.mode.candleRun",
            "discordRpc.mode.candleRun.description",
        ),
        (
            DiscordRpcMode::Route,
            "discordRpc.mode.route",
            "discordRpc.mode.route.description",
        ),
        (
            DiscordRpcMode::Goals,
            "discordRpc.mode.goals",
            "discordRpc.mode.goals.description",
        ),
        (
            DiscordRpcMode::Overlay,
            "discordRpc.mode.overlay",
            "discordRpc.mode.overlay.description",
        ),
    ];

    let preset_options = [
        (
            DiscordRpcSafePreset::Planning,
            "discordRpc.preset.planning",
            "discordRpc.preset.planning.description",
        ),
        (
            DiscordRpcSafePreset::FarmingWax,
            "discordRpc.preset.farmingWax",
            "discordRpc.preset.farmingWax.description",
        ),
        (
            DiscordRpcSafePreset::TrackingGoals,
            "discordRpc.preset.trackingGoals",
            "discordRpc.preset.trackingGoals.description",
        ),
        (
            DiscordRpcSafePreset::WatchingTimers,
            "discordRpc.preset.watchingTimers",
            "discordRpc.preset.watchingTimers.description",
        ),
    ];

    let header_badge = pill_badge(
        availability.clone(),
        if status.active {
            theme.primary
        } else {
            theme.secondary
        },
        theme.border,
        if status.active {
            theme.primary_foreground
        } else {
            theme.secondary_foreground
        },
        true,
    );

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            &translate(lang, "nav.discordRpc"),
            &translate(lang, "discordRpc.description"),
            Some(header_badge.into_any_element()),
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
                        .gap_4()
                        .child(
                            card_container(extra, cx)
                                .child(card_header(
                                    &translate(lang, "discordRpc.preview.title"),
                                    Some(&translate(lang, "discordRpc.preview.description")),
                                    cx,
                                ))
                                .child(
                                    v_flex()
                                        .gap_3()
                                        .px_4()
                                        .pb_4()
                                        .child(
                                            v_flex()
                                                .max_w(px(440.))
                                                .gap_3()
                                                .p_3()
                                                .rounded(px(8.))
                                                .border_1()
                                                .border_color(theme.border)
                                                .bg(theme.muted.opacity(0.22))
                                                .child(
                                                    Label::new(translate(
                                                        lang,
                                                        "discordRpc.preview.playing",
                                                    ))
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground),
                                                )
                                                .child(
                                                    h_flex()
                                                        .gap_3()
                                                        .items_center()
                                                        .child(
                                                            div()
                                                                .relative()
                                                                .size(px(88.))
                                                                .flex_shrink_0()
                                                                .child(
                                                                    img(SKY_POSTER_URL)
                                                                        .size_full()
                                                                        .rounded(px(8.))
                                                                        .object_fit(
                                                                            gpui_kit::ObjectFit::Cover,
                                                                        ),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .absolute()
                                                                        .right(px(-4.))
                                                                        .bottom(px(-4.))
                                                                        .size_7()
                                                                        .rounded_full()
                                                                        .overflow_hidden()
                                                                        .border_2()
                                                                        .border_color(extra.card)
                                                                        .bg(extra.card)
                                                                        .child(
                                                                            img(
                                                                                "images/sky-avatar-icon.png",
                                                                            )
                                                                            .size_full()
                                                                            .object_fit(
                                                                                gpui_kit::ObjectFit::Cover,
                                                                            ),
                                                                        ),
                                                                ),
                                                        )
                                                        .child(
                                                            v_flex()
                                                                .flex_1()
                                                                .min_w_0()
                                                                .gap_0p5()
                                                                .child(
                                                                    Label::new("Sky: COTL w/ Isekai")
                                                                        .text_sm()
                                                                        .font_semibold()
                                                                        .text_color(theme.foreground),
                                                                )
                                                                .child(
                                                                    Label::new(
                                                                        presence
                                                                            .map(|p| p.details.clone())
                                                                            .unwrap_or_else(|| {
                                                                                translate(
                                                                                    lang,
                                                                                    "discordRpc.preview.emptyDetails",
                                                                                )
                                                                            }),
                                                                    )
                                                                    .text_xs()
                                                                    .text_color(
                                                                        theme.muted_foreground,
                                                                    ),
                                                                )
                                                                .child(
                                                                    Label::new(
                                                                        presence
                                                                            .map(|p| p.state.clone())
                                                                            .unwrap_or_else(|| {
                                                                                translate(
                                                                                    lang,
                                                                                    "discordRpc.preview.emptyState",
                                                                                )
                                                                            }),
                                                                    )
                                                                    .text_xs()
                                                                    .text_color(
                                                                        theme.muted_foreground,
                                                                    ),
                                                                )
                                                                .child(
                                                                    h_flex()
                                                                        .mt_1()
                                                                        .items_center()
                                                                        .gap_1()
                                                                        .child(
                                                                            Icon::new(IconName::Clock)
                                                                                .size_3p5()
                                                                                .text_color(
                                                                                    theme.primary,
                                                                                ),
                                                                        )
                                                                        .child(
                                                                            Label::new(
                                                                                format_discord_elapsed(
                                                                                    presence.and_then(|p| {
                                                                                        p.start_timestamp
                                                                                    }),
                                                                                    now_secs,
                                                                                ),
                                                                            )
                                                                            .text_xs()
                                                                            .font_semibold()
                                                                            .text_color(
                                                                                theme.primary,
                                                                            ),
                                                                        ),
                                                                ),
                                                        ),
                                                )
                                                .when(settings.discord_rpc.show_buttons, |this| {
                                                    this.child(
                                                        Button::new("discord-preview-btn")
                                                            .primary()
                                                            .small()
                                                            .icon(
                                                                Icon::new(IconName::ExternalLink)
                                                                    .size_3p5(),
                                                            )
                                                            .label("Get Isekai ✨")
                                                            .on_click(|_, _, cx| {
                                                                cx.open_url(ISEKAI_DISCORD_URL);
                                                            }),
                                                    )
                                                }),
                                        )
                                        .child(
                                            h_flex()
                                                .flex_wrap()
                                                .gap_2()
                                                .child(pill_badge(
                                                    if sky_process_running {
                                                        translate(lang, "discordRpc.skyDetected")
                                                    } else {
                                                        translate(lang, "discordRpc.skyNotDetected")
                                                    },
                                                    theme.secondary,
                                                    theme.border,
                                                    theme.secondary_foreground,
                                                    true,
                                                ))
                                                .child(pill_badge(
                                                    if status.connected {
                                                        translate(
                                                            lang,
                                                            "discordRpc.discordConnected",
                                                        )
                                                    } else {
                                                        translate(
                                                            lang,
                                                            "discordRpc.discordDisconnected",
                                                        )
                                                    },
                                                    theme.secondary,
                                                    theme.border,
                                                    theme.secondary_foreground,
                                                    true,
                                                ))
                                                .child(pill_badge(
                                                    if status.configured {
                                                        translate(
                                                            lang,
                                                            "discordRpc.clientConfigured",
                                                        )
                                                    } else {
                                                        translate(lang, "discordRpc.clientMissing")
                                                    },
                                                    gpui_kit::transparent_black(),
                                                    theme.border,
                                                    theme.muted_foreground,
                                                    true,
                                                )),
                                        )
                                        .child(
                                            Label::new(availability_desc)
                                                .text_xs()
                                                .text_color(theme.muted_foreground),
                                        )
                                        .when_some(status.last_error.as_ref(), |this, err| {
                                            this.child(
                                                div()
                                                    .p_2p5()
                                                    .rounded(px(6.))
                                                    .border_1()
                                                    .border_color(theme.danger.opacity(0.4))
                                                    .bg(theme.danger.opacity(0.1))
                                                    .child(
                                                        Label::new(err.clone())
                                                            .text_xs()
                                                            .text_color(theme.danger),
                                                    ),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            card_container(extra, cx)
                                .child(card_header(
                                    &translate(lang, "discordRpc.controls.title"),
                                    Some(&translate(lang, "discordRpc.controls.description")),
                                    cx,
                                ))
                                .child(
                                    v_flex()
                                        .gap_4()
                                        .px_4()
                                        .pb_4()
                                        .child(setting_switch_row(
                                            "discord-rpc-enable",
                                            &translate(lang, "discordRpc.enable"),
                                            Some(&translate(lang, "discordRpc.enable.description")),
                                            settings.discord_rpc.enabled,
                                            false,
                                            {
                                                let cb = on_update_settings.clone();
                                                move |checked, window, cx| {
                                                    let val = *checked;
                                                    cb(
                                                        Box::new(move |s| {
                                                            s.discord_rpc.enabled = val;
                                                        }),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            },
                                            cx,
                                        ))
                                        .child(
                                            Button::new("discord-test-btn")
                                                .secondary()
                                                .label(translate(lang, "discordRpc.testWithoutSky"))
                                                .on_click(move |_, window, cx| {
                                                    on_test_without_sky(window, cx)
                                                }),
                                        )
                                        .child(Separator::horizontal())
                                        .child(
                                            v_flex()
                                                .gap_1p5()
                                                .child(
                                                    Label::new(translate(
                                                        lang,
                                                        "discordRpc.clientId",
                                                    ))
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                                )
                                                .child(Input::new(client_id_input))
                                                .child(
                                                    Label::new(translate(
                                                        lang,
                                                        "discordRpc.clientId.description",
                                                    ))
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground),
                                                ),
                                        ),
                                ),
                        ),
                )
                .child(
                    div().w(px(360.)).flex_shrink_0().child(
                        card_container(extra, cx)
                            .child(card_header(
                                &translate(lang, "discordRpc.activity.title"),
                                Some(&translate(lang, "discordRpc.activity.description")),
                                cx,
                            ))
                            .child(
                                v_flex()
                                    .gap_4()
                                    .px_4()
                                    .pb_4()
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                Label::new(translate(lang, "discordRpc.mode"))
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(v_flex().gap_1p5().children(
                                                mode_options.into_iter().enumerate().map(
                                                    |(idx, (mode, title_key, desc_key))| {
                                                        let cb = on_update_settings.clone();
                                                        choice_button(
                                                            ("rpc-mode", idx),
                                                            &translate(lang, title_key),
                                                            Some(&translate(lang, desc_key)),
                                                            settings.discord_rpc.mode == mode,
                                                            move |window, cx| {
                                                                cb(
                                                                    Box::new(move |s| {
                                                                        s.discord_rpc.mode = mode;
                                                                    }),
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                            cx,
                                                        )
                                                    },
                                                ),
                                            )),
                                    )
                                    .child(Separator::horizontal())
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                Label::new(translate(lang, "discordRpc.safePreset"))
                                                    .text_sm()
                                                    .font_medium()
                                                    .text_color(theme.foreground),
                                            )
                                            .child(v_flex().gap_1p5().children(
                                                preset_options.into_iter().enumerate().map(
                                                    |(idx, (preset, title_key, desc_key))| {
                                                        let cb = on_update_settings.clone();
                                                        choice_button(
                                                            ("rpc-preset", idx),
                                                            &translate(lang, title_key),
                                                            Some(&translate(lang, desc_key)),
                                                            settings.discord_rpc.safe_preset
                                                                == preset,
                                                            move |window, cx| {
                                                                cb(
                                                                    Box::new(move |s| {
                                                                        s.discord_rpc.safe_preset =
                                                                            preset;
                                                                    }),
                                                                    window,
                                                                    cx,
                                                                );
                                                            },
                                                            cx,
                                                        )
                                                    },
                                                ),
                                            )),
                                    )
                                    .child(Separator::horizontal())
                                    .child(setting_switch_row(
                                        "rpc-show-buttons",
                                        &translate(lang, "discordRpc.showButtons"),
                                        Some(&translate(lang, "discordRpc.showButtons.description")),
                                        settings.discord_rpc.show_buttons,
                                        false,
                                        {
                                            let cb = on_update_settings.clone();
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |s| {
                                                        s.discord_rpc.show_buttons = val;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    ))
                                    .child(setting_switch_row(
                                        "rpc-require-sky",
                                        &translate(lang, "discordRpc.requireSkyDetection"),
                                        Some(&translate(
                                            lang,
                                            "discordRpc.requireSkyDetection.description",
                                        )),
                                        settings.discord_rpc.require_sky_detection,
                                        false,
                                        {
                                            let cb = on_update_settings;
                                            move |checked, window, cx| {
                                                let val = *checked;
                                                cb(
                                                    Box::new(move |s| {
                                                        s.discord_rpc.require_sky_detection = val;
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        },
                                        cx,
                                    )),
                            ),
                    ),
                ),
        )
}
