use gpui_kit::{
    App, Entity, IntoElement, ParentElement as _, Styled as _, StyledImage as _,
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        input::{Input, InputState},
        label::Label,
        v_flex,
    },
    div, img,
    prelude::FluentBuilder as _,
    px,
};
use serde_json::Value;

use crate::{
    domain::{
        planner::PlannerState,
        skygame::{SkyItemSearchQuery, sky_game_data, string_field},
    },
    theme::SemanticExtraColors,
    ui::{
        PlannerMutator, UiCallback, app::render_page_header_with_action, components::card_container,
    },
};

pub fn render_collection_page(
    planner: &PlannerState,
    search_input: &Entity<InputState>,
    extra: SemanticExtraColors,
    on_update_planner: UiCallback<PlannerMutator>,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let query = search_input.read(cx).value().to_string();
    let items = sky_game_data().search_items(&SkyItemSearchQuery {
        query,
        ..SkyItemSearchQuery::default()
    });

    v_flex()
        .w_full()
        .child(render_page_header_with_action(
            "Collection",
            "Searchable wishlist for cosmetics and planner targets.",
            None,
            cx,
        ))
        .child(
            v_flex()
                .w_full()
                .gap_4()
                .p_5()
                .child(
                    div().w_full().max_w(px(576.)).child(
                        Input::new(search_input).prefix(Icon::new(IconName::Search).size_4()),
                    ),
                )
                .when(items.is_empty(), |this| {
                    this.child(
                        card_container(extra, cx).p_3().child(
                            Label::new("No items match this search.")
                                .text_sm()
                                .text_color(theme.muted_foreground),
                        ),
                    )
                })
                .children(items.chunks(3).enumerate().map(|(row_idx, chunk)| {
                    h_flex()
                        .w_full()
                        .gap_3()
                        .children(chunk.iter().enumerate().map(|(col_idx, item)| {
                            let guid = string_field(item, "guid").unwrap_or("").to_string();
                            let wished = planner.wishlist.get(&guid).copied() == Some(true);
                            let cb = on_update_planner.clone();
                            div().flex_1().min_w_0().child(render_item_card(
                                row_idx * 3 + col_idx,
                                item,
                                wished,
                                extra,
                                move |window, cx| {
                                    let item_guid = guid.clone();
                                    cb(
                                        Box::new(move |p| {
                                            let next =
                                                p.wishlist.get(&item_guid).copied() != Some(true);
                                            p.wishlist.insert(item_guid, next);
                                        }),
                                        window,
                                        cx,
                                    );
                                },
                                cx,
                            ))
                        }))
                })),
        )
}

fn render_item_card(
    idx: usize,
    item: &Value,
    wished: bool,
    extra: SemanticExtraColors,
    on_toggle_wishlist: impl Fn(&mut gpui_kit::Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let name = string_field(item, "name").unwrap_or("Item").to_string();
    let item_type = string_field(item, "type").unwrap_or("").to_string();
    let icon_url = string_field(item, "icon").unwrap_or("").to_string();
    let origins: Vec<String> = item["origins"]
        .as_array()
        .into_iter()
        .flatten()
        .take(2)
        .filter_map(|origin| {
            let kind = string_field(origin, "kind")?;
            let o_name = string_field(origin, "name")?;
            Some(format!("{kind}: {o_name}"))
        })
        .collect();

    let mut wish_btn = Button::new(("item-wish", idx))
        .small()
        .icon(Icon::new(IconName::Star).size_4())
        .on_click(move |_, window, cx| on_toggle_wishlist(window, cx));
    wish_btn = if wished {
        wish_btn.primary()
    } else {
        wish_btn.secondary()
    };

    v_flex()
        .w_full()
        .gap_2p5()
        .p_3()
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border)
        .bg(extra.card.opacity(0.8))
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap_3()
                .child(
                    div()
                        .size_10()
                        .flex_shrink_0()
                        .overflow_hidden()
                        .rounded(px(6.))
                        .bg(theme.muted)
                        .border_1()
                        .border_color(theme.border)
                        .when(!icon_url.is_empty(), |this| {
                            this.child(
                                img(icon_url)
                                    .w_full()
                                    .h_full()
                                    .object_fit(gpui_kit::ObjectFit::Contain),
                            )
                        }),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            Label::new(name)
                                .text_sm()
                                .font_medium()
                                .text_color(theme.foreground),
                        )
                        .child(
                            Label::new(item_type)
                                .text_xs()
                                .text_color(theme.muted_foreground),
                        ),
                )
                .child(wish_btn),
        )
        .when(!origins.is_empty(), |this| {
            this.child(v_flex().gap_0p5().children(origins.into_iter().map(|line| {
                Label::new(line)
                    .text_xs()
                    .text_color(theme.muted_foreground)
            })))
        })
}
