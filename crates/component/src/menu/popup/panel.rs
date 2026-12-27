//! 下拉面板装配 / Select panel assembly
//!
//! 顶层菜单触发器下拉面板的构造入口：定位三态（触发器下方/上方/
//! 光标处）、内容自适应宽度+最小宽度兜底、遮挡底层命中与点击传播
//! 截停，逐条目委托 `entry.rs` 的递归渲染。本文件只承载面板本体的
//! 装配，条目级呈现与悬停意图分别位于 `entry.rs` 与
//! `hover_intent.rs`。 / The construction entry of the dropdown panel
//! below a top-level menu trigger: three placement modes (below/above
//! the trigger, at the cursor), content-adaptive width with a minimum
//! floor, occlusion of hit tests below plus click-propagation
//! interception, delegating each entry to the recursive rendering in
//! `entry.rs`. This file only assembles the panel itself; entry-level
//! presentation and hover intent live in `entry.rs` and
//! `hover_intent.rs` respectively.

use gpui::prelude::*;
use gpui::{MouseButton, div};

use super::super::events::{MenuActionHandler, MenuSubmenuToggleHandler};
use super::super::model::MenuSpec;
use super::entry::{EntryCtx, render_entry};
use super::metrics::{MENU_PANEL_PADDING_Y, MENU_PANEL_RADIUS, MENU_WIDTH};
use crate::theme::color::ThemeColor;
use crate::theme::tokens;

/// 面板定位模式 / Panel placement mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPlacement {
    /// 触发器正下方、左对齐（菜单栏）/ directly below the trigger,
    /// left-aligned (menu bar)
    BelowTrigger,
    /// 触发器上缘展开、右对齐（底部触发器——播放器控制条）/ opens
    /// against the trigger's upper edge, right-aligned (bottom trigger —
    /// player control strip)
    AboveTrigger,
    /// 光标处（右键菜单）——面板贴着外层定位容器的原点，不做额外
    /// 偏移；光标坐标由外层容器承担 / at the cursor (context menu) —
    /// the panel hugs the outer positioning container's origin without
    /// additional offset; the cursor coordinates are the outer
    /// container's concern
    AtCursor,
}

/// 构造一个顶层菜单的下拉面板（尚未包装淡入淡出与延迟绘制）。
/// `open=false` 表示面板处于关闭后的淡出保留期：内容照常绘制，但
/// 条目事件不再接线。
///
/// Build one top-level menu's dropdown panel (not yet wrapped with the
/// fade animation and deferred draw). `open=false` means the panel is in
/// its post-close fade-out retention period: content renders as usual,
/// but item events are no longer wired.
///
/// Params：
/// - `menu`（`&MenuSpec`）：顶层菜单定义 / top-level menu definition
/// - `open`（`bool`）：菜单当前是否打开（非淡出保留期） / whether the menu is currently open (not in fade-out retention)
/// - `colors`（`&ThemeColor`）：主题颜色令牌 / theme color tokens
/// - `on_action`（`Rc<dyn Fn(&MenuAction, &mut Window, &mut App)>`）：菜单动作回调 / menu action callback
/// - `open_path`（`&[&'static str]`）：当前展开路径（受控——按深度
///   索引，空切片即全部收起；路径模型的必然性见 `MenuSubmenuToggle`）
///   / the current expansion path (controlled — indexed by depth; an
///   empty slice means fully collapsed; see `MenuSubmenuToggle` for the
///   path model's necessity)
/// - `on_submenu_toggle`（`Rc<dyn Fn(&MenuSubmenuToggle, &mut Window, &mut App)>`）：子菜单展开切换回调 / submenu expansion toggle callback
/// - `placement`（`MenuPlacement`）：定位模式 / placement mode
pub fn menu_dropdown(
    menu: &MenuSpec,
    open: bool,
    colors: &ThemeColor,
    on_action: MenuActionHandler,
    open_path: &[&'static str],
    on_submenu_toggle: MenuSubmenuToggleHandler,
    placement: MenuPlacement,
) -> gpui::Div {
    // 定位三态见 MenuPlacement / the three placement modes are documented
    // on MenuPlacement
    let positioned = match placement {
        MenuPlacement::BelowTrigger => div()
            .absolute()
            .left_0()
            .top(tokens::ui_rem(super::super::MENU_BAR_HEIGHT)),
        MenuPlacement::AboveTrigger => div().absolute().right_0().bottom_full(),
        // 光标态保持 in-flow：absolute 会绕开外层的光标定位容器
        // 直接相对窗口原点，坐标职责必须完整留给外层 / AtCursor
        // stays in-flow: an absolute panel would bypass the outer
        // cursor-positioning container and resolve against the window
        // origin instead — the coordinate duty must remain wholly
        // with the outer layer
        MenuPlacement::AtCursor => div(),
    };
    let mut dropdown = positioned
        // 条目字号组件内建——此前依赖宿主上下文，菜单栏容器恰好
        // 自带字号而播放器场景继承了偏大的默认字号（同一渲染器
        // 两处观感不一的根因）/ item font size built into the
        // component — it previously depended on the host context: the
        // menu-bar container happened to carry its own size while the
        // player inherited the larger default (the root cause of one
        // renderer looking different in two places)
        .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
        // 宽度按内容自适应，最小宽度兜底短菜单：条目文字 nowrap，
        // 最长项自然撑开面板（对齐 Windows 菜单的内容宽度语义），
        // 长文本条目（如“阻止系统睡眠同时阻止显示器关闭”）不再溢出。
        // Width adapts to content with a minimum for short menus: entry
        // text is nowrap, so the longest entry naturally stretches the
        // panel (matching Windows menu content-width semantics) and long
        // entries no longer overflow.
        .min_w(tokens::ui_rem(MENU_WIDTH))
        .flex()
        .flex_col()
        .py(tokens::ui_rem(MENU_PANEL_PADDING_Y))
        .bg(colors.popover)
        .border_1()
        .border_color(colors.border)
        .rounded(tokens::ui_rem(MENU_PANEL_RADIUS))
        .shadow_md();
    // 只有真正打开的菜单才遮挡底层命中并截停点击。关闭后的淡出保留
    // 期只是视觉残影：条目事件本已断开，若继续 occlude，会在最长约
    // 120ms 内吞掉用户对其下控件的下一次点击。 / only a genuinely open
    // menu occludes hit tests below and intercepts clicks. The post-close
    // fade-out retention is purely visual residue: item events are already
    // disconnected, and continuing to occlude would swallow the user's
    // next click on controls beneath it for up to roughly 120ms.
    dropdown = dropdown.when(open, |this| {
        this.occlude()
            .on_mouse_down(MouseButton::Left, |_, _window, cx| cx.stop_propagation())
    });
    let prefix = format!("menu-{}", menu.id);
    let ctx = EntryCtx {
        open,
        flip_cascade: placement == MenuPlacement::AboveTrigger,
        colors: *colors,
        on_action: &on_action,
        open_path,
        on_submenu_toggle: &on_submenu_toggle,
    };
    for (index, entry) in menu.entries.iter().enumerate() {
        dropdown = dropdown.child(render_entry(
            entry,
            format!("{prefix}-item-{index}"),
            0,
            &[],
            &ctx,
        ));
    }
    dropdown
}
