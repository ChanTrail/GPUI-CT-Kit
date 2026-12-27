//! 杂项故事：分隔线、面板 / Misc story: separator, panel
//!
//! 小组件集合页。 / Small-component collection page.

use gpui::{App, Context, Render, Window, div, prelude::*};
use gpui_ct_kit::component::ActiveTheme;
use gpui_ct_kit::{Panel, Separator};

use super::{make_story, page, row, section};

/// 杂项故事视图（无状态）。 / Misc story view (stateless).
pub struct MiscStory;

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, _cx| MiscStory)
}

impl Render for MiscStory {
    /// 渲染杂项页。 / Render the misc page.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors: gpui_ct_kit::ThemeColor = **cx.theme();
        page()
            .child(section("Separator"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().child("above"))
                    .child(Separator::horizontal())
                    .child(div().text_sm().child("below")),
            )
            .child(
                row()
                    .child(div().text_sm().child("left"))
                    .child(div().h_6().child(Separator::vertical()))
                    .child(div().text_sm().child("right")),
            )
            .child(section("Panel"))
            .child(
                Panel::new()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(div().text_sm().child("Panels group related controls."))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(colors.muted_foreground)
                                    .child("Surface background with padding and radius."),
                            ),
                    )
                    .w_80(),
            )
    }
}
