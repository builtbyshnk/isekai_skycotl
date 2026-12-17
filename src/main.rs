#[allow(dead_code)]
mod domain;

use gpui_kit::{
    component::{ActiveTheme as _, StyledExt as _, TitleBar, h_flex, label::Label, v_flex},
    *,
};

actions!(isekai, [Quit]);

struct IsekaiShell;

impl Render for IsekaiShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                TitleBar::new().child(
                    h_flex()
                        .items_center()
                        .gap_3()
                        .px_2()
                        .child(Label::new("Isekai").text_xs().font_semibold())
                        .child(div().h_4().w_px().bg(theme.border))
                        .child(
                            Label::new("Clock > Overview")
                                .text_xs()
                                .text_color(theme.muted_foreground),
                        ),
                ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .p_6()
                    .child(Label::new("Isekai GPUI").text_xl().font_semibold())
                    .child(
                        Label::new("Bootstrapped with gpui and gpui-kit.")
                            .text_sm()
                            .text_color(theme.muted_foreground),
                    ),
            )
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.on_action(|_: &Quit, cx| cx.quit());

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1280.), px(860.)),
                    cx,
                ))),
                window_min_size: Some(size(px(980.), px(640.))),
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| IsekaiShell))
                .detach_and_log_err(cx);
        });
}
