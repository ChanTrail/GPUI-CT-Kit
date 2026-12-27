//! 按钮故事 / Button story
//!
//! 变体 × 尺寸 × 状态矩阵，外加图标按钮与禁用态。
//! The variant × size × state matrix, plus icon buttons and disabled state.

use gpui::{App, Context, Render, Window, div, prelude::*};
use gpui_ct_kit::component::ActiveTheme;
use gpui_ct_kit::{Button, ButtonVariants, Disableable, Sizable};

use super::{make_story, page, row, section, theme_strip};

/// 按钮故事视图（无状态）。 / Button story view (stateless).
pub struct ButtonStory;

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, _cx| ButtonStory)
}

impl Render for ButtonStory {
    /// 渲染按钮矩阵。 / Render the button matrix.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _colors: gpui_ct_kit::ThemeColor = **cx.theme();
        page()
            .child(section("Theme Tokens"))
            .child(theme_strip(cx))
            .child(section("Variants"))
            .child(
                row()
                    .child(Button::new("btn-primary").label("Primary").primary())
                    .child(Button::new("btn-secondary").label("Secondary").secondary())
                    .child(Button::new("btn-outline").label("Outline").outline())
                    .child(Button::new("btn-ghost").label("Ghost").ghost())
                    .child(
                        Button::new("btn-destructive")
                            .label("Destructive")
                            .destructive(),
                    ),
            )
            .child(section("Sizes"))
            .child(
                row()
                    .child(Button::new("btn-xs").label("XSmall").xsmall())
                    .child(Button::new("btn-sm").label("Small").small())
                    .child(Button::new("btn-md").label("Medium").medium())
                    .child(Button::new("btn-lg").label("Large").large()),
            )
            .child(section("States"))
            .child(
                row()
                    .child(Button::new("btn-normal").label("Normal"))
                    .child(Button::new("btn-disabled").label("Disabled").disabled(true))
                    .child(
                        Button::new("btn-icon")
                            .icon(gpui_ct_kit::IconName::Settings.path())
                            .label("With Icon"),
                    )
                    .child(Button::new("btn-icon-only").icon(gpui_ct_kit::IconName::Search.path())),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(_colors.muted_foreground)
                    .child("Buttons are RenderOnce elements; clicks report through on_click."),
            )
    }
}
