//! 标题栏窗口拖拽手势 / Titlebar window-drag gesture
//!
//! GPUI 的系统 `WindowControlArea::Drag` 负责平台命中语义；这里额外保留
//! “按下武装、移动触发 `start_window_move`”的手势状态，覆盖无边框窗口在
//! Windows 上需要显式启动移动的路径。状态通过 `use_keyed_state` 存于窗口，
//! 组件因此不要求宿主视图实现额外 trait。
//!
//! GPUI's system `WindowControlArea::Drag` owns platform hit semantics;
//! this file additionally keeps an “armed on press, moved on next motion”
//! gesture state that calls `start_window_move`, covering frameless-window
//! paths on Windows that need an explicit move start. State lives in the
//! window through `use_keyed_state`, so hosts do not implement an extra trait.

use gpui::prelude::*;
use gpui::{Entity, MouseButton, MouseMoveEvent, WindowControlArea};

/// 标题栏拖拽手势 keyed 状态：只携带一个武装标志，属瞬态手势状态，
/// 故以窗口 keyed state 而非独立实体类型承载。
/// Keyed titlebar drag-gesture state: carries a single armed flag —
/// transient gesture state, hence keyed window state rather than a
/// standalone entity type.
pub(crate) struct TitlebarDragState {
    /// 按下已武装；下一次左键移动触发系统窗口拖动。
    /// A press is armed; the next left-button move starts the OS window drag.
    pub(crate) should_move: bool,
}

/// 给标题栏根元素接上拖拽/双击缩放手势。 / Attach drag and double-click
/// zoom gestures to the titlebar root.
///
/// Params：
/// - `element`（`gpui::Stateful<gpui::Div>`）：标题栏根元素 / titlebar root element
/// - `drag_state`（`Entity<TitlebarDragState>`）：keyed 拖拽状态 / keyed drag state
/// - `zoomable`（`bool`）：是否允许双击缩放 / whether double-click zoom is allowed
pub(crate) fn wire_titlebar_drag(
    element: gpui::Stateful<gpui::Div>,
    drag_state: Entity<TitlebarDragState>,
    zoomable: bool,
) -> gpui::Stateful<gpui::Div> {
    let cancel_any_down = drag_state.clone();
    let cancel_down_out = drag_state.clone();
    let cancel_any_up = drag_state.clone();
    let cancel_up_out = drag_state.clone();
    let arm_state = drag_state.clone();
    let move_state = drag_state;

    element
        .window_control_area(WindowControlArea::Drag)
        .capture_any_mouse_down(move |_, _window, cx| {
            cancel_any_down.update(cx, |state, _cx| state.should_move = false);
        })
        .on_mouse_down_out(move |_, _window, cx| {
            cancel_down_out.update(cx, |state, _cx| state.should_move = false);
        })
        .capture_any_mouse_up(move |event, _window, cx| {
            if event.button == MouseButton::Left {
                cancel_any_up.update(cx, |state, _cx| state.should_move = false);
            }
        })
        .on_mouse_up_out(MouseButton::Left, move |_, _window, cx| {
            cancel_up_out.update(cx, |state, _cx| state.should_move = false);
        })
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            // 控制按钮先 `prevent_default`；只有未被按钮消费的空白区域
            // 按下才能武装拖拽。双击空白处切换最大化（可缩放时）。
            // Control buttons call `prevent_default` first; only a press on
            // unconsumed blank space may arm dragging. A double-click on
            // blank space toggles maximization when zoomable.
            if window.default_prevented() {
                return;
            }
            if event.click_count == 2 && zoomable {
                window.zoom_window();
            } else if event.click_count != 2 {
                arm_state.update(cx, |state, _cx| state.should_move = true);
            }
        })
        .on_mouse_move_all(move |event: &MouseMoveEvent, phase, _hitbox, window, cx| {
            // 原生事件批次可能把首个拖拽动作带过标题栏边界；捕获阶段
            // 延续已武装手势，且一次性取走标记避免重复触发。
            // A native event batch can carry the first drag motion past the
            // titlebar; continue an armed gesture in capture phase and take
            // the flag once so it cannot fire twice.
            if !phase.capture() {
                return;
            }
            let should_move =
                move_state.update(cx, |state, _cx| std::mem::take(&mut state.should_move));
            if should_move && event.pressed_button == Some(MouseButton::Left) {
                window.start_window_move();
            }
        })
}
