//! 下拉浮层鼠标交互测试——复现"右键点击外部不收起"实证。
//! Select overlay mouse-interaction tests — reproducing the
//! "right-click outside does not dismiss" report.

use super::state::{SelectItem, SelectState};
use super::view::Select;
use crate::theme::Theme;
use gpui::{
    Context, Entity, Modifiers, MouseButton, Render, TestAppContext, point, prelude::*, px,
};

/// 探针视图：开态下拉位于窗口左上角 / Probe view: an open
/// select at the window's top left
struct Harness {
    state: Entity<SelectState>,
}

impl Render for Harness {
    /// 渲染探针下拉 / Render the probe select
    ///
    /// Params：
    /// - `_window`（`&mut gpui::Window`）：窗口上下文 / window context
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut Context<Self>) -> impl IntoElement {
        gpui::div().child(Select::new(&self.state).w(160.0))
    }
}

/// 按候选集搭建探针窗口（下拉强制开态）/ Build the probe window with
/// the select forced open for the given candidates
///
/// Params：
/// - `cx`（`&mut TestAppContext`）：测试应用上下文 / test app context
/// - `items`（`Vec<SelectItem>`）：候选集 / candidates
fn harness_with_items(
    cx: &mut TestAppContext,
    items: Vec<SelectItem>,
) -> (gpui::VisualTestContext, Entity<SelectState>) {
    cx.update(Theme::init);
    // state 实体在视图构造闭包内创建——克隆经 Rc 通道传出
    // （VisualTestContext 的 read 签名与 TestAppContext 不兼容）/
    // the state entity is created inside the view constructor —
    // a clone escapes through the Rc channel (VisualTestContext's
    // read signature is incompatible with TestAppContext)
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot_fill = slot.clone();
    let first_id = items.first().map(|item| item.id.clone());
    let (_view, mut cx) = cx.add_window_view(move |window, cx| {
        let state = cx.new(|_| SelectState::new(items, first_id, "".into()));
        state.update(cx, |state, cx| state.toggle(cx));
        let _ = window;
        *slot_fill.borrow_mut() = Some(state.clone());
        Harness { state }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let state = slot.borrow().clone().expect("state captured");
    (cx, state)
}

/// 搭建双项探针窗口。 / Build the two-item probe window.
///
/// Params：
/// - `cx`（`&mut TestAppContext`）：测试应用上下文 / test app context
fn harness(cx: &mut TestAppContext) -> (gpui::VisualTestContext, Entity<SelectState>) {
    harness_with_items(
        cx,
        vec![
            SelectItem {
                id: "a".into(),
                label: "Alpha".into(),
            },
            SelectItem {
                id: "b".into(),
                label: "Beta".into(),
            },
        ],
    )
}

/// 对照组：左键点击远处应收起浮层 / control: left-click far
/// away should dismiss the overlay
#[gpui::test]
fn left_click_outside_dismisses(cx: &mut TestAppContext) {
    let (mut cx, state) = harness(cx);
    assert!(cx.read_entity(&state, |s, _| s.is_open()));
    cx.simulate_mouse_down(
        point(px(500.0), px(400.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        !cx.read_entity(&state, |s, _| s.is_open()),
        "左键点击外部后浮层应保持关闭"
    );
}

/// 实验组：右键点击远处是否同样收起 / experimental: does
/// right-click far away dismiss alike
#[gpui::test]
fn right_click_outside_dismisses(cx: &mut TestAppContext) {
    let (mut cx, state) = harness(cx);
    assert!(cx.read_entity(&state, |s, _| s.is_open()));
    cx.simulate_mouse_down(
        point(px(500.0), px(400.0)),
        MouseButton::Right,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        !cx.read_entity(&state, |s, _| s.is_open()),
        "右键点击外部后浮层应保持关闭"
    );
}

/// 点击选项：choose 执行、浮层收起、选中值更新 / clicking an item:
/// choose executes, the overlay collapses, and the selection updates
///
/// 布局几何（原点 (0,0) 起）：触发器 h24+边框→浮层 top26 起、
/// 纵向 padding 2+项高 24——Alpha 中心 y≈26+2+12=40，Beta 中心
/// y≈40+24=64；x 取 20（左内边距内）/ geometry from the origin:
/// trigger h24+borders → overlay starts at top-26, vertical padding
/// 2 plus item height 24 — Alpha centers at y≈26+2+12=40 and Beta at
/// y≈64; x=20 lands inside the left padding
#[gpui::test]
fn click_item_selects_and_collapses(cx: &mut TestAppContext) {
    let (mut cx, state) = harness(cx);
    assert!(cx.read_entity(&state, |s, _| s.is_open()));
    cx.simulate_mouse_down(
        point(px(20.0), px(64.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let (open, selected) = cx.read_entity(&state, |s, _| (s.is_open(), s.selected.clone()));
    assert!(
        !open,
        "点击选项后浮层应收起（实测仍开——hit-test 或派发链断裂）"
    );
    assert_eq!(selected.as_deref(), Some("b"), "点击 Beta 后选中值应更新");
}

/// 向上展开浮层的选项点击回归：贴底导出控件依赖 opens_up；视觉位置
/// 正确还不够，点击命中也必须落在同一候选行。 / Regression for clicking
/// an upward-opening overlay item: bottom export controls rely on opens_up;
/// correct visuals alone are insufficient — click hit-testing must land on
/// the same candidate row.
#[gpui::test]
fn upward_opening_item_click_selects(cx: &mut TestAppContext) {
    struct UpwardHarness {
        state: Entity<SelectState>,
    }
    impl Render for UpwardHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut Context<Self>,
        ) -> impl IntoElement {
            gpui::div()
                .pt(px(400.0))
                .child(Select::new(&self.state).w(160.0).opens_up(true))
        }
    }

    cx.update(Theme::init);
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot_fill = slot.clone();
    let (_view, mut cx) = cx.add_window_view(move |window, cx| {
        let state = cx.new(|_| {
            SelectState::new(
                vec![
                    SelectItem {
                        id: "a".into(),
                        label: "Alpha".into(),
                    },
                    SelectItem {
                        id: "b".into(),
                        label: "Beta".into(),
                    },
                ],
                Some("a".into()),
                "".into(),
            )
        });
        state.update(cx, |state, cx| state.toggle(cx));
        let _ = window;
        *slot_fill.borrow_mut() = Some(state.clone());
        UpwardHarness { state }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let state = slot.borrow().clone().expect("state captured");

    // 触发器顶边 y=400；两项浮层底边贴近 y=398，Beta 中心约在 y=382。
    // / the trigger top is y=400; the two-item overlay bottom sits near
    // y=398, placing Beta's center around y=382.
    cx.simulate_mouse_down(
        point(px(20.0), px(382.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let (open, selected) = cx.read_entity(&state, |s, _| (s.is_open(), s.selected.clone()));
    assert!(
        !open,
        "向上浮层选项点击后应收起 / clicking an upward overlay item should collapse it"
    );
    assert_eq!(
        selected.as_deref(),
        Some("b"),
        "向上浮层选项点击应选中 Beta / clicking an upward overlay item should select Beta"
    );
}

/// 长列表必须滚动而不是压缩行高：第 8 项自然中心 y=40+7×24=208；
/// 若 flex 收缩把 12 项压入 240px 上限，同一坐标会命中更靠后的
/// 候选项 / long lists must scroll rather than compress row height:
/// item 8's natural center is y=40+7×24=208; if flex shrink squeezed
/// 12 items into the 240px cap, the same coordinate would hit a later
/// candidate
#[gpui::test]
fn scrollable_long_list_keeps_fixed_item_pitch(cx: &mut TestAppContext) {
    let items = (0..12)
        .map(|index| SelectItem {
            id: format!("item{index:02}").into(),
            label: format!("Item {index:02}").into(),
        })
        .collect();
    let (mut cx, state) = harness_with_items(cx, items);
    assert!(cx.read_entity(&state, |s, _| s.is_open()));
    cx.simulate_mouse_down(
        point(px(20.0), px(208.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let (open, selected) = cx.read_entity(&state, |s, _| (s.is_open(), s.selected.clone()));
    assert!(
        !open,
        "点击长列表候选项后浮层应收起 / clicking a long-list candidate should collapse the overlay"
    );
    assert_eq!(
        selected.as_deref(),
        Some("item07"),
        "长列表候选项应保持 24px 固定行距 / long-list candidates should keep the fixed 24px row pitch"
    );
}

/// 点击触发器（开态）应收起 / clicking the trigger while open
/// should collapse the overlay
#[gpui::test]
fn click_trigger_while_open_collapses(cx: &mut TestAppContext) {
    let (mut cx, state) = harness(cx);
    assert!(cx.read_entity(&state, |s, _| s.is_open()));
    cx.simulate_mouse_down(
        point(px(20.0), px(12.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        !cx.read_entity(&state, |s, _| s.is_open()),
        "开态点击触发器应收起（实测仍开）"
    );
}

/// 抑制残留安全性：开态点远处关闭后再点触发器应正常打开——落在
/// 别处的抑制槽位置不匹配，不得误伤后续 toggle / suppression-slot
/// residue safety: after dismissing via a far-away click, clicking
/// the trigger must still open — the slot's mismatched position must
/// never misfire against later toggles
#[gpui::test]
fn toggle_works_after_far_dismiss(cx: &mut TestAppContext) {
    let (mut cx, state) = harness(cx);
    // 开态点远处关闭 / dismiss while open via a far click
    cx.simulate_mouse_down(
        point(px(500.0), px(400.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(!cx.read_entity(&state, |s, _| s.is_open()));
    // 再点触发器应打开 / clicking the trigger should open again
    cx.simulate_mouse_down(
        point(px(20.0), px(12.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.read_entity(&state, |s, _| s.is_open()),
        "远处关闭后再点触发器应打开（抑制残留误伤）"
    );
}

/// 连续 toggle 闭环：开→关→开 / consecutive toggle loop: open →
/// close → open
#[gpui::test]
fn trigger_toggle_loop(cx: &mut TestAppContext) {
    let (mut cx, state) = harness(cx);
    let press = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_mouse_down(
            point(px(20.0), px(12.0)),
            MouseButton::Left,
            Modifiers::default(),
        );
        cx.update(|window, cx| window.draw(cx).clear(cx));
    };
    assert!(cx.read_entity(&state, |s, _| s.is_open()));
    press(&mut cx);
    assert!(
        !cx.read_entity(&state, |s, _| s.is_open()),
        "第一次点击应关闭"
    );
    press(&mut cx);
    assert!(
        cx.read_entity(&state, |s, _| s.is_open()),
        "第二次点击应重开"
    );
}

/// 同屏双下拉必须拥有彼此独立的 hitbox 身份：交替打开后点击第二实例
/// 的候选，不得因共享 `select-trigger`/`select-item` 而误写第一实
/// 例。 / coexisting dropdowns must have independent hitbox identities:
/// after alternating opens, clicking a candidate in the second instance
/// must not write the first one through shared
/// `select-trigger`/`select-item` ids.
#[gpui::test]
fn coexisting_dropdowns_have_independent_hitboxes(cx: &mut TestAppContext) {
    struct PairHarness {
        first: Entity<SelectState>,
        second: Entity<SelectState>,
    }
    impl Render for PairHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut Context<Self>,
        ) -> impl IntoElement {
            gpui::div()
                .flex()
                .child(Select::new(&self.first).w(160.0))
                .child(Select::new(&self.second).w(160.0))
        }
    }

    fn items() -> Vec<SelectItem> {
        vec![
            SelectItem {
                id: "a".into(),
                label: "Alpha".into(),
            },
            SelectItem {
                id: "b".into(),
                label: "Beta".into(),
            },
        ]
    }

    cx.update(Theme::init);
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot_fill = slot.clone();
    let (_view, mut cx) = cx.add_window_view(move |window, cx| {
        let first = cx.new(|_| SelectState::new(items(), Some("a".into()), "".into()));
        let second = cx.new(|_| SelectState::new(items(), Some("a".into()), "".into()));
        let _ = window;
        *slot_fill.borrow_mut() = Some((first.clone(), second.clone()));
        PairHarness { first, second }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let (first, second) = slot.borrow().clone().expect("states captured");

    // 打开第一个，再点击第二个触发器。外部关闭与第二个 toggle 必须在
    // 同一次按下中正确分层。 / open the first, then click the second
    // trigger. Outside dismissal and the second toggle must layer correctly
    // within the same press.
    cx.simulate_mouse_down(
        point(px(20.0), px(12.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.read_entity(&first, |state, _| state.is_open()));

    cx.simulate_mouse_down(
        point(px(180.0), px(12.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(!cx.read_entity(&first, |state, _| state.is_open()));
    assert!(cx.read_entity(&second, |state, _| state.is_open()));

    // 第二个浮层从 x=160 起，Beta 中心约 (180,64)。 / the second overlay
    // starts at x=160, placing Beta's center around (180,64).
    cx.simulate_mouse_down(
        point(px(180.0), px(64.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let first_selected = cx.read_entity(&first, |state, _| state.selected.clone());
    let second_selected = cx.read_entity(&second, |state, _| state.selected.clone());
    assert_eq!(first_selected.as_deref(), Some("a"));
    assert_eq!(second_selected.as_deref(), Some("b"));
    assert!(!cx.read_entity(&second, |state, _| state.is_open()));
}

/// 右键关闭留下的外部关闭痕迹不得吞掉随后同坐标的合法左键 toggle。
/// A residue from right-button dismissal must not swallow a later valid
/// left-button toggle at the same coordinate.
#[gpui::test]
fn right_click_dismiss_does_not_suppress_later_left_toggle(cx: &mut TestAppContext) {
    let (mut cx, state) = harness(cx);
    assert!(cx.read_entity(&state, |s, _| s.is_open()));

    // 右键落在触发器坐标上：它能作为外部点击关闭浮层，但不应参与左
    // 键 toggle 抑制。 / the right click lands on the trigger coordinate:
    // it may close the overlay as an outside click, but must not
    // participate in left-button toggle suppression.
    cx.simulate_mouse_down(
        point(px(20.0), px(12.0)),
        MouseButton::Right,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(!cx.read_entity(&state, |s, _| s.is_open()));

    cx.simulate_mouse_down(
        point(px(20.0), px(12.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.read_entity(&state, |s, _| s.is_open()),
        "右键关闭后的第一次左键 toggle 不得被抑制"
    );
}
