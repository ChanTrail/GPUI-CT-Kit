//! 进度组件故事 / Progress story
//!
//! 进度条与进度组合件：受控值、百分比落位、不定态。
//! Progress bar and composite: controlled value, percent placement,
//! indeterminate.

use gpui::{App, Context, Render, Window, div, prelude::*};
use gpui_ct_kit::{Button, PercentPlacement, Progress, ProgressBar};

use super::{make_story, page, row, section};

/// 进度故事视图：自持演示值。 / Progress story view: owns the demo value.
pub struct ProgressStory {
    /// 演示进度值（0..1） / demo progress value (0..1)
    value: f32,
}

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, _cx| ProgressStory { value: 0.35 })
}

impl Render for ProgressStory {
    /// 渲染进度矩阵。 / Render the progress matrix.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let value = self.value;
        page()
            .child(section("ProgressBar"))
            .child(
                row().child(
                    div()
                        .w_64()
                        .child(ProgressBar::new("bar-basic").value(value)),
                ),
            )
            .child(section("Progress composite"))
            .child(
                div().w_80().child(
                    Progress::new("progress-full")
                        .value(value)
                        .heading("Encoding")
                        .caption("segment 3 of 8")
                        .percent(PercentPlacement::BottomRight),
                ),
            )
            .child(
                div().w_80().child(
                    Progress::new("progress-inline")
                        .value(value)
                        .caption("inline percent")
                        .percent(PercentPlacement::BarRight),
                ),
            )
            .child(section("Drive it"))
            .child(
                row()
                    .child(
                        Button::new("progress-minus")
                            .label("-10%")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.value = (this.value - 0.1).clamp(0.0, 1.0);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("progress-plus")
                            .label("+10%")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.value = (this.value + 0.1).clamp(0.0, 1.0);
                                cx.notify();
                            })),
                    ),
            )
    }
}
