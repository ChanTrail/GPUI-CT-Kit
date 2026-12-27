//! 悬停意图机制 / Hover-intent mechanism
//!
//! 级联切换的经典 hover-intent 实现：代次+目标路径的线程局部意图槽，
//! enter 武装、匹配的 leave 作废、延迟到点核对一致才向调用方状态机
//! 派发切换请求。条目渲染（`entry.rs`）在悬停进出时调用本模块的
//! 武装/作废原语，自身不感知延迟与代次细节。 / The classic
//! hover-intent implementation for cascade switching: a thread-local
//! intent slot of generation plus target path — armed by enter, voided
//! by a matching leave, and dispatched to the caller's state machine
//! only if still identical when the delay elapses. Entry rendering
//! (`entry.rs`) invokes this module's arm/void primitives on hover
//! transitions without knowing the delay or generation details.

use super::super::events::{MenuSubmenuToggle, MenuSubmenuToggleHandler};

/// 悬停意图延迟（毫秒）——级联切换的经典 hover-intent 机制：斜向
/// 移向飞出面板时鼠标必然快速穿越相邻条目，若悬停立即切换，穿越
/// 瞬间级联就被替换夺走（用户永远到达不了飞出面板）；延迟窗口内
/// 快速穿越的 enter 会被随后的 leave 作废，只有真诚停留才触发
/// 切换。与 Windows 原生菜单同级量级（系统约 400ms，本组件取更
/// 跟手的 200ms）。 / Hover-intent delay in milliseconds — the classic
/// hover-intent mechanism for cascade switching: moving diagonally
/// toward a flyout inevitably crosses adjacent entries fast, and
/// instant hover switching would replace the cascade mid-crossing
/// (the user can never reach the flyout); within the delay window a
/// fast crossing's enter is voided by its subsequent leave, so only
/// genuine dwelling triggers a switch. Same order of magnitude as
/// native Windows menus (~400ms system-wide; this component takes the
/// more responsive 200ms).
const HOVER_INTENT_MS: u64 = 200;

thread_local! {
    /// 悬停意图（代次+目标路径）——enter 武装、匹配的 leave 作废、
    /// 延迟到点核对一致才派发。代次机制同时使过期延迟任务自然失效；
    /// 菜单系统全在主线程，`thread_local` 足矣。 / The hover intent
    /// (generation + target path) — armed by enter, voided by a matching
    /// leave, and dispatched only if still identical when the delay
    /// elapses. The generation mechanism naturally expires stale
    /// delayed tasks; the menu system lives entirely on the main
    /// thread, so `thread_local` suffices.
    static HOVER_INTENT: std::cell::RefCell<(u64, Option<Vec<&'static str>>)> =
        const { std::cell::RefCell::new((0, None)) };
}

/// 武装一次悬停意图：延迟到点后意图未被覆盖/作废才派发切换请求。
/// / Arm a hover intent: the toggle request is dispatched only if the
/// intent has not been superseded or voided when the delay elapses.
///
/// Params：
/// - `target`（`Vec<&'static str>`）：目标展开路径 / the target
///   expansion path
/// - `toggle`（`&MenuSubmenuToggleHandler`）：切换回调 / toggle callback
/// - `window`（`&mut gpui::Window`）：窗口句柄（spawn 延迟任务）/
///   window handle (for spawning the delayed task)
/// - `cx`（`&mut gpui::App`）：应用上下文 / the app context
pub(super) fn arm_hover_intent(
    target: Vec<&'static str>,
    toggle: &MenuSubmenuToggleHandler,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) {
    let generation = HOVER_INTENT.with(|cell| {
        let mut borrow = cell.borrow_mut();
        borrow.0 = borrow.0.wrapping_add(1);
        borrow.1 = Some(target.clone());
        borrow.0
    });
    let toggle = toggle.clone();
    window
        .spawn(cx, async move |wx| {
            wx.background_executor()
                .timer(std::time::Duration::from_millis(HOVER_INTENT_MS))
                .await;
            let still_armed = HOVER_INTENT.with(|cell| {
                let borrow = cell.borrow();
                borrow.0 == generation && borrow.1.as_ref() == Some(&target)
            });
            if still_armed {
                let path = target.clone();
                wx.update(|window, cx| {
                    (toggle)(&MenuSubmenuToggle { path }, window, cx);
                })
                .ok();
            }
        })
        .detach();
}

/// 作废与指定路径匹配的悬停意图（leave 场景调用——快速穿越的
/// enter/leave 对相互抵消，切换不发生）。 / Void the hover intent if
/// it matches the given path (called on leave — a fast crossing's
/// enter/leave pair cancels out and no switch happens).
///
/// Params：
/// - `target`（`&[&'static str]`）：离开条目的意图路径 / the intent
///   path of the departed entry
pub(super) fn void_hover_intent(target: &[&'static str]) {
    HOVER_INTENT.with(|cell| {
        let mut borrow = cell.borrow_mut();
        if borrow.1.as_deref() == Some(target) {
            // 代次递增使在途延迟任务自然失效 / bumping the generation
            // naturally expires the in-flight delayed task
            borrow.0 = borrow.0.wrapping_add(1);
            borrow.1 = None;
        }
    });
}
