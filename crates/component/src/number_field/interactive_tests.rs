//! 步进输入框鼠标交互测试 / Number-field mouse interaction tests
//!
//! 本文件覆盖必须经真实元素命中与窗口焦点链验证的契约：分段按钮
//! 点击、聚焦滚轮步进，以及确认型交互前的静默文本提交。
//!
//! This file covers contracts that must be verified through real
//! element hit-testing and the window focus chain: segmented-button
//! clicks, focused wheel stepping, and quiet text commits ahead of
//! confirm-style interactions.

use super::NumberField;
use crate::theme::Theme;
use crate::{SpinboxEvent, SpinboxState};
use gpui::prelude::*;
use gpui::{
    Context, Entity, Focusable, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent,
    Subscription, TestAppContext, TouchPhase, point, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// 交互探针视图：持有一个受控步进状态并记录变更事件。
/// Interactive probe view: owns one controlled stepping state and
/// records change emissions.
struct Harness {
    state: Entity<SpinboxState>,
    emissions: Rc<RefCell<Vec<f64>>>,
    _subscription: Subscription,
}

impl Render for Harness {
    /// 渲染探针步进输入框。 / Render the probe number field.
    ///
    /// Params：
    /// - `_window`（`&mut gpui::Window`）：窗口上下文（未使用） / window context (unused)
    /// - `_cx`（`&mut Context<Self>`）：视图上下文（未使用） / view context (unused)
    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut Context<Self>) -> impl IntoElement {
        gpui::div().child(NumberField::new(&self.state, "probe"))
    }
}

/// 搭建步进输入框探针窗口。
/// Build the number-field probe window.
///
/// Params：
/// - `cx`（`&mut TestAppContext`）：测试应用上下文 / test app context
fn harness(
    cx: &mut TestAppContext,
) -> (
    gpui::VisualTestContext,
    Entity<SpinboxState>,
    Rc<RefCell<Vec<f64>>>,
) {
    cx.update(Theme::init);
    // 注册与真实应用一致的单行输入编辑键绑定。缺少这一步时，测试
    // 会把 ↑/↓/Home/End 当作原始 keydown，而无法复现生产中“键表
    // 先转换为编辑器动作”的派发路径。 / Register the same single-line
    // input editing key bindings as the real application. Without this
    // step, tests treat ↑/↓/Home/End as raw keydowns and cannot
    // reproduce the production dispatch path where the keymap converts
    // them into editor actions first.
    cx.update(crate::input::init);
    let state_slot = Rc::new(RefCell::new(None));
    let state_fill = state_slot.clone();
    let emissions = Rc::new(RefCell::new(Vec::new()));
    let emissions_fill = emissions.clone();
    let (_view, mut cx) = cx.add_window_view(move |window, cx| {
        let state = cx.new(|cx| SpinboxState::new(window, cx, 5.0, 0.0, 10.0, 1.0, 0));
        let subscription = cx.subscribe(&state, move |this: &mut Harness, _state, event, _cx| {
            let SpinboxEvent::Changed(value) = event;
            this.emissions.borrow_mut().push(*value);
        });
        *state_fill.borrow_mut() = Some(state.clone());
        Harness {
            state,
            emissions: emissions_fill,
            _subscription: subscription,
        }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let state = state_slot.borrow().clone().expect("state captured");
    (cx, state, emissions)
}

/// 验证左右分段按钮分别按步长增减且只发出目标值事件。
/// Verify the left and right segments decrement and increment by one
/// step and emit only their target values.
#[gpui::test]
fn segmented_buttons_step_in_both_directions(cx: &mut TestAppContext) {
    let (mut cx, state, emissions) = harness(cx);
    // 组件宽 96：减号段中心约 x=11，加号段中心约 x=85。
    // The field is 96px wide: the minus and plus segment centers are
    // approximately x=11 and x=85.
    cx.simulate_click(point(px(85.0), px(14.0)), Modifiers::default());
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 6.0);
    assert_eq!(*emissions.borrow(), vec![6.0]);

    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_click(point(px(11.0), px(14.0)), Modifiers::default());
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 5.0);
    assert_eq!(*emissions.borrow(), vec![6.0, 5.0]);
}

/// 验证输入框聚焦后向上滚动递增、向下滚动递减。
/// Verify scrolling upward increments and scrolling downward
/// decrements once the input is focused.
#[gpui::test]
fn focused_wheel_scrolling_steps_with_natural_direction(cx: &mut TestAppContext) {
    let (mut cx, state, emissions) = harness(cx);
    // 先点击中段输入区建立焦点；滚轮只在焦点态生效。
    // Click the middle input segment first to establish focus; the
    // wheel is active only while focused.
    cx.simulate_click(point(px(47.0), px(14.0)), Modifiers::default());
    cx.simulate_event(ScrollEvent {
        position: point(px(47.0), px(14.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(120.0))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 6.0);

    cx.simulate_event(ScrollEvent {
        position: point(px(47.0), px(14.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-120.0))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 5.0);
    assert_eq!(*emissions.borrow(), vec![6.0, 5.0]);
}

/// 验证参考键盘契约：↑/↓ 单步、PageUp/PageDown 十倍步、Home/End
/// 直达边界。 / Verify the reference keyboard contract: ↑/↓ step once,
/// PageUp/PageDown step tenfold, and Home/End jump to the bounds.
#[gpui::test]
fn focused_keyboard_commands_step_and_jump_to_bounds(cx: &mut TestAppContext) {
    let (mut cx, state, emissions) = harness(cx);
    cx.simulate_click(point(px(47.0), px(14.0)), Modifiers::default());

    for keystrokes in ["up", "pageup", "down", "home", "end"] {
        cx.simulate_keystrokes(keystrokes);
    }

    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 10.0);
    assert_eq!(*emissions.borrow(), vec![6.0, 10.0, 9.0, 0.0, 10.0]);
}

/// 验证按钮步进后焦点回到输入框，后续滚轮/键盘步进不因点击而断线。
/// Verify focus returns to the input after button stepping so later
/// wheel/keyboard stepping does not break off because of the click.
#[gpui::test]
fn button_step_returns_focus_to_input(cx: &mut TestAppContext) {
    let (mut cx, state, _emissions) = harness(cx);
    cx.simulate_click(point(px(85.0), px(14.0)), Modifiers::default());

    cx.update(|window, cx| {
        let input = state.read(cx).input().clone();
        let focus_handle = input.read(cx).focus_handle(cx);
        assert!(
            focus_handle.is_focused(window),
            "按钮步进后输入框应重新持有焦点"
        );
    });
}

/// 验证按住按钮的参考重复节奏：按下立即步进、400ms 后开始、60ms
/// 间隔重复、松开后不再写值。 / Verify the reference press-and-hold
/// cadence: the press steps immediately, repetition starts after 400ms,
/// repeats at 60ms intervals, and stops writing after release.
#[gpui::test]
fn press_and_hold_repeats_until_release(cx: &mut TestAppContext) {
    let (mut cx, state, _emissions) = harness(cx);
    let plus = point(px(85.0), px(14.0));

    cx.simulate_mouse_down(plus, MouseButton::Left, Modifiers::default());
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 6.0);

    cx.advance_clock(Duration::from_millis(399));
    cx.run_until_parked();
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 6.0);

    cx.advance_clock(Duration::from_millis(1));
    cx.run_until_parked();
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 7.0);

    cx.advance_clock(Duration::from_millis(120));
    cx.run_until_parked();
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 9.0);

    cx.simulate_mouse_up(plus, MouseButton::Left, Modifiers::default());
    cx.advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 9.0);
}

/// 验证未失焦的手输文本会在点击步进按钮前被静默提交。
/// Verify unblurred hand-typed text is quietly committed before a
/// stepping-button click.
#[gpui::test]
fn step_click_commits_pending_text_quietly(cx: &mut TestAppContext) {
    let (mut cx, state, emissions) = harness(cx);
    let input = cx.read_entity(&state, |state, _| state.input().clone());
    cx.update_entity(&input, |input, cx| input.set_value("8", cx));

    cx.simulate_click(point(px(85.0), px(14.0)), Modifiers::default());

    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 9.0);
    assert_eq!(
        *emissions.borrow(),
        vec![9.0],
        "静默提交不得额外发出 8；最终应只通知一次 9"
    );
}

/// 验证 NaN/Infinity 字面量按非法文本回写当前值，而不是穿透数值
/// 状态机。 / Verify NaN/Infinity literals revert to the current value as
/// invalid text instead of penetrating the numeric state machine.
#[gpui::test]
fn non_finite_text_commits_as_invalid_input(cx: &mut TestAppContext) {
    let (mut cx, state, emissions) = harness(cx);
    let input = cx.read_entity(&state, |state, _| state.input().clone());
    cx.update_entity(&input, |input, cx| input.set_value("NaN", cx));

    cx.update_entity(&state, |state, cx| state.commit_pending_input(cx));

    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 5.0);
    assert_eq!(cx.read_entity(&input, |input, cx| input.value(cx)), "5");
    assert!(
        emissions.borrow().is_empty(),
        "非法文本回写不得外发 Changed"
    );
}

/// 验证结构化重配置原子替换范围与目标值，且不按用户编辑外发事件。
/// Verify structured reconfiguration atomically replaces both range and
/// target value without emitting an event as though the user edited it.
#[gpui::test]
fn reconfigure_replaces_range_and_value_quietly(cx: &mut TestAppContext) {
    let (mut cx, state, emissions) = harness(cx);
    let input = cx.read_entity(&state, |state, _| state.input().clone());

    cx.update_entity(&state, |state, cx| {
        state.reconfigure(0.0, 3.0, 1.0, 2.0, cx);
    });

    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 2.0);
    assert_eq!(cx.read_entity(&input, |input, cx| input.value(cx)), "2");
    assert!(
        emissions.borrow().is_empty(),
        "结构化重配置不得外发 Changed"
    );

    // 点击加号只应到达新上限 3；若旧 0–10 范围残留，这里会错误变成 4
    // 或继续上升到 10。 / clicking plus must stop at the new upper bound
    // 3; if the old 0–10 range survived, this would incorrectly become 4
    // or continue toward 10.
    cx.simulate_click(point(px(85.0), px(14.0)), Modifiers::default());
    cx.simulate_click(point(px(85.0), px(14.0)), Modifiers::default());
    assert_eq!(cx.read_entity(&state, |state, _| state.value()), 3.0);
    assert_eq!(*emissions.borrow(), vec![3.0]);
}
