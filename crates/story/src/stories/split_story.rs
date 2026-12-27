//! 分割容器故事 / Split-container story
//!
//! 左右/上下分割、比例约束、拖拽回调。 / Horizontal/vertical splits,
//! ratio constraints, drag callbacks.

use gpui::{App, Context, Render, Window, div, prelude::*};
use gpui_ct_kit::Split;
use gpui_ct_kit::component::ActiveTheme;

use super::{make_story, page, section};

/// 分割故事视图：比例是受控的（状态在故事侧）。 / Split story view:
/// the ratio is controlled (state lives on the story).
pub struct SplitStory {
    /// 受控比例 / controlled ratio
    ratio: f32,
}

/// 演示面板。 / Demo pane.
///
/// Params：
/// - `label`（`&'static str`）：文本 / text
fn pane(label: &'static str) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(label.to_string())
}

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, _cx| SplitStory { ratio: 0.3 })
}

impl Render for SplitStory {
    /// 渲染分割示例。 / Render the split samples.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors: gpui_ct_kit::ThemeColor = **cx.theme();
        page()
            .child(section("Horizontal split (drag the divider)"))
            .child(
                div()
                    .h_40()
                    .w_full()
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        Split::horizontal(
                            "split-demo",
                            self.ratio,
                            pane("left pane"),
                            pane("right pane"),
                        )
                        .on_change({
                            // 值回调而非事件载荷：经 WeakEntity 回写受控比例。
                            // Value callback rather than event payload: write
                            // the controlled ratio back through a WeakEntity.
                            let weak = cx.weak_entity();
                            move |ratio, _, cx| {
                                weak.update(cx, |this: &mut SplitStory, cx| {
                                    this.ratio = ratio;
                                    cx.notify();
                                })
                                .ok();
                            }
                        }),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(colors.muted_foreground)
                    .child(format!("ratio: {:.2}", self.ratio)),
            )
    }
}
