//! 复选框故事 / Checkbox story
//!
//! 受控勾选态、标签、禁用态。 / Controlled checked state, labels, disabled.

use gpui::{App, Context, Render, Window, prelude::*};
use gpui_ct_kit::Checkbox;
use gpui_ct_kit::Disableable;

use super::{make_story, page, row, section};

/// 复选框故事视图：自持三个勾选态。 / Checkbox story view: owns three checked states.
pub struct CheckboxStory {
    /// 基础勾选 / basic check
    basic: bool,
    /// 带标签勾选 / labeled check
    labeled: bool,
    /// 初始勾选 / initially checked
    prechecked: bool,
}

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, _cx| CheckboxStory {
        basic: false,
        labeled: true,
        prechecked: true,
    })
}

impl Render for CheckboxStory {
    /// 渲染复选框矩阵。 / Render the checkbox matrix.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page()
            .child(section("Controlled"))
            .child(
                row()
                    .child(
                        Checkbox::new("cb-basic")
                            .checked(self.basic)
                            .label("Basic")
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.basic = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("cb-labeled")
                            .checked(self.labeled)
                            .label("With label")
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.labeled = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("cb-pre")
                            .checked(self.prechecked)
                            .label("Prechecked")
                            .on_change(cx.listener(|this, checked, _, cx| {
                                this.prechecked = *checked;
                                cx.notify();
                            })),
                    ),
            )
            .child(section("States"))
            .child(
                row()
                    .child(
                        Checkbox::new("cb-disabled-off")
                            .label("Disabled")
                            .disabled(true),
                    )
                    .child(
                        Checkbox::new("cb-disabled-on")
                            .label("Disabled checked")
                            .checked(true)
                            .disabled(true),
                    ),
            )
    }
}
