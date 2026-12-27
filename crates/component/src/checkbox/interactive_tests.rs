//! 复选框交互测试 / Checkbox interaction tests
//!
//! 本文件只覆盖需要 gpui 测试窗口的鼠标交互契约：点击命中区、目标
//! 勾选态出值、受控回流与禁用惰性。配置链式写入由 `tests.rs` 覆盖。
//!
//! This file only covers mouse-interaction contracts that need a gpui
//! test window: hit-area clicks, target checked-state emissions,
//! controlled flow-back and disabled inertness. Fluent configuration is
//! covered by `tests.rs`.

use super::Checkbox;
use crate::theme::{Disableable, Theme};
use gpui::prelude::*;
use gpui::{Context, Modifiers, Render, TestAppContext, point, px};
use std::cell::RefCell;
use std::rc::Rc;

/// 交互测试探针视图：受控勾选态 + 回调出值记录。
/// Interactive test probe view: controlled checked state + callback
/// emission recording.
struct Harness {
    checked: bool,
    disabled: bool,
    emissions: Rc<RefCell<Vec<bool>>>,
}

impl Render for Harness {
    /// 渲染探针复选框。 / Render the probe checkbox.
    ///
    /// Params：
    /// - `_window`（`&mut gpui::Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let emissions = self.emissions.clone();
        gpui::div().child(
            Checkbox::new("probe")
                .checked(self.checked)
                .label("探针")
                .disabled(self.disabled)
                .on_change(cx.listener(move |this, checked, _window, cx| {
                    emissions.borrow_mut().push(*checked);
                    this.checked = *checked;
                    cx.notify();
                })),
        )
    }
}

/// 搭建探针窗口（复选框行位于窗口左上角，行高 25px）。
/// Build the probe window (the checkbox row sits at the window's top
/// left, 25px tall).
///
/// Params：
/// - `cx`（`&mut TestAppContext`）：测试应用上下文 / test app context
/// - `disabled`（`bool`）：探针是否禁用 / whether the probe is disabled
fn harness(
    cx: &mut TestAppContext,
    disabled: bool,
) -> (
    gpui::VisualTestContext,
    gpui::Entity<Harness>,
    Rc<RefCell<Vec<bool>>>,
) {
    cx.update(Theme::init);
    let emissions = Rc::new(RefCell::new(Vec::new()));
    let probe = emissions.clone();
    let (view, mut cx) = cx.add_window_view(move |_window, _cx| Harness {
        checked: false,
        disabled,
        emissions: probe,
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (cx, view, emissions)
}

/// 验证点击整行命中区触发回调且出值为目标勾选态（当前态取反）。
/// Verify clicking anywhere on the row fires the callback with the
/// target checked state (the inverse of the current one).
#[gpui::test]
fn click_emits_target_checked_state(cx: &mut TestAppContext) {
    let (mut cx, _view, emissions) = harness(cx, false);
    // 行位于窗口左上角：25px 行高内任意点都是命中区。
    // The row sits at the top left: any point within the 25px row
    // height is the hit area.
    cx.simulate_click(point(px(40.0), px(12.0)), Modifiers::default());
    assert_eq!(*emissions.borrow(), vec![true]);
    // 受控回流：视图已写回勾选态，再点出值为 false。
    // Controlled flow-back: the view wrote the state back, so the
    // next click emits false.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_click(point(px(40.0), px(12.0)), Modifiers::default());
    assert_eq!(*emissions.borrow(), vec![true, false]);
}

/// 验证禁用态完全不触发回调。
/// Verify the disabled state never fires the callback.
#[gpui::test]
fn disabled_checkbox_is_inert(cx: &mut TestAppContext) {
    let (mut cx, _view, emissions) = harness(cx, true);
    cx.simulate_click(point(px(40.0), px(12.0)), Modifiers::default());
    assert!(emissions.borrow().is_empty());
}
