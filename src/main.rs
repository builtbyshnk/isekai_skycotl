#![allow(dead_code)]

mod assets;
mod desktop;
mod domain;
mod http;
mod theme;
mod ui;

use std::sync::Arc;

use gpui_kit::*;

use assets::{IsekaiAssets, register_bundled_fonts};
use domain::settings::load_settings;
use http::ReqwestHttpClient;
use theme::apply_appearance;
use ui::app::IsekaiApp;

actions!(isekai, [Quit]);

fn main() {
    gpui_kit::application()
        .with_assets(IsekaiAssets)
        .with_http_client(Arc::new(ReqwestHttpClient::new()))
        .run(|cx| {
            gpui_kit::init(cx);
            register_bundled_fonts(cx);
            let initial_settings = load_settings();
            apply_appearance(&initial_settings, cx);

            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.on_action(|_: &Quit, cx| cx.quit());

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1280.), px(860.)),
                    cx,
                ))),
                window_min_size: Some(size(px(980.), px(640.))),
                window_decorations: Some(WindowDecorations::Client),
                titlebar: None,
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| IsekaiApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
