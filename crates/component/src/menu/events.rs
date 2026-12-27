//! 菜单事件 / Menu events
//!
//! 菜单组件回调的事件载荷。组件回调不带视图泛型（gpui-kit 语义：
//! `Fn(&Event, &mut Window, &mut App)`），需要宿主视图时由调用方以
//! `cx.listener(...)` 适配；id 以 `&'static str` 载荷原样携带，宿主
//! 状态机可直接按静态生命周期存储与比较。
//!
//! Event payloads of the menu component callbacks. Callbacks are
//! view-agnostic (gpui-kit semantics: `Fn(&Event, &mut Window, &mut App)`);
//! callers adapt with `cx.listener(...)` when the host view is needed.
//! Ids travel verbatim as `&'static str` payloads so the host state
//! machine can store and compare them with static lifetimes.

use std::rc::Rc;

use gpui::{App, Window};

/// 顶层菜单切换事件：点击触发器、或菜单打开期间悬停转移到另一触发器时
/// 派发。 / Top-level menu toggle event: dispatched when a trigger is
/// clicked, or when hover moves onto another trigger while a menu is open.
#[derive(Clone, Copy, Debug)]
pub struct MenuToggle {
    /// 被切换的菜单 id。 / The id of the menu being toggled.
    pub menu: &'static str,
}

/// 菜单动作事件：点击启用条目时派发（调用方通常同时关闭菜单）。
/// Menu action event: dispatched when an enabled item is clicked
/// (the caller usually closes the menu at the same time).
#[derive(Clone, Copy, Debug)]
pub struct MenuAction {
    /// 动作 id（来自 [`crate::MenuEntry::Action`] 的 `id` 字段，原样返回）。
    /// Action id (returned verbatim from the `id` field of
    /// [`crate::MenuEntry::Action`]).
    pub action: &'static str,
}

/// 子菜单展开切换事件：悬停进入条目时派发**目标展开路径**——级联
/// 条目为其祖先链加自身（如 `[hdr, hdr-mode]`），普通动作项为其
/// 祖先链（收缩到所在面板深度，顶层为空路径即全关）。路径模型的
/// 必然性：单值展开态无法表达多级同时展开，悬停二级级联会把一级
/// 的展开态顶掉导致整层坍塌（实测事故）。 / Submenu expansion
/// toggle event: dispatched with the **target expansion path** when
/// hover enters an entry — for cascading entries the ancestor chain
/// plus self (e.g. `[hdr, hdr-mode]`), for plain action entries just
/// the ancestor chain (collapsing to the hosting panel's depth; empty
/// at top level, meaning close-all). The path model is a necessity:
/// a single-valued expansion state cannot express multi-level
/// simultaneous expansion, and hovering a second-level cascade would
/// evict the first level's state and collapse the whole stack
/// (measured incident).
#[derive(Clone, Debug)]
pub struct MenuSubmenuToggle {
    /// 目标展开路径（空 vec 表示全部关闭）。 / The target expansion
    /// path (empty vec means close-all).
    pub path: Vec<&'static str>,
}

/// 顶层菜单切换共享回调。 / Shared top-level menu toggle callback.
pub type MenuToggleHandler = Rc<dyn Fn(&MenuToggle, &mut Window, &mut App)>;
/// 菜单动作共享回调。 / Shared menu action callback.
pub type MenuActionHandler = Rc<dyn Fn(&MenuAction, &mut Window, &mut App)>;
/// 子菜单展开切换共享回调。 / Shared submenu expansion toggle callback.
pub type MenuSubmenuToggleHandler = Rc<dyn Fn(&MenuSubmenuToggle, &mut Window, &mut App)>;

#[cfg(test)]
mod tests {
    use super::{MenuAction, MenuToggle};

    /// 验证事件载荷按原样携带静态 id（宿主状态机依赖逐字节比较）。
    /// Verify event payloads carry static ids verbatim (the host state
    /// machine relies on bytewise comparison).
    #[test]
    fn events_carry_static_ids() {
        let toggle = MenuToggle { menu: "file" };
        let action = MenuAction {
            action: "quick-settings",
        };
        assert_eq!(toggle.menu, "file");
        assert_eq!(action.action, "quick-settings");
        // `Copy` 语义：复制后原值仍可用，宿主可在回调间自由传递。
        // `Copy` semantics: the original stays usable after copying so
        // hosts can pass events freely between callbacks.
        let copied = toggle;
        assert_eq!(copied.menu, toggle.menu);
    }
}
