//! 菜单条目渲染 / Menu entry rendering
//!
//! 单个菜单条目（动作/分隔线/子菜单）的递归呈现：动作项携带选中标记
//! 槽位与快捷键列，子菜单展开时把飞出面板作为条目的绝对定位子元素
//! 递归渲染，任意深度级联共用同一套呈现与回调。悬停进出只经
//! `hover_intent.rs` 的原语向调用方状态机派发请求；展开状态是受控
//! 数据，本文件不持有任何菜单状态。 / The recursive presentation of a
//! single menu entry (action/separator/submenu): action entries carry
//! the checkmark slot and the shortcut column, and an expanded submenu
//! recursively renders its flyout as an absolutely positioned child of
//! the entry, so arbitrary-depth cascading shares one implementation of
//! presentation and callbacks. Hover transitions only dispatch requests
//! to the caller's state machine through the primitives in
//! `hover_intent.rs`; expansion state is controlled data and this file
//! holds no menu state of its own.

use gpui::prelude::*;
use gpui::{ElementId, div, relative, svg};

use super::super::events::{MenuAction, MenuActionHandler, MenuSubmenuToggleHandler};
use super::super::model::MenuEntry;
use super::hover_intent::{arm_hover_intent, void_hover_intent};
use super::metrics::{
    CHECK_ICON_SIZE, CHECK_SLOT_WIDTH, MENU_ITEM_HEIGHT, MENU_ITEM_PADDING_X, MENU_PANEL_PADDING_Y,
    MENU_PANEL_RADIUS, MENU_SEPARATOR_HEIGHT, MENU_SEPARATOR_LINE, SUBMENU_ICON_SIZE,
    SUBMENU_WIDTH,
};

use crate::theme::color::ThemeColor;
use crate::theme::tokens;
use gpui_ct_kit_assets::IconName;

/// 条目渲染共享上下文：把随递归不变的受控状态与回调打包，避免逐层透传一长串参数。
/// Shared entry-rendering context: bundles the controlled state and
/// callbacks that stay unchanged across recursion, avoiding a long
/// parameter list threaded through every level.
pub(super) struct EntryCtx<'a> {
    /// 菜单是否处于打开期（非淡出保留） / whether the menu is open (not in fade retention)
    pub(super) open: bool,
    /// 级联飞出向左翻转（面板贴窗口右缘时向右飞出会出窗被裁——
    /// 向上弹出场景即右对齐底部触发器，级联必须左飞）/ cascade
    /// flyout flipped leftward (a panel pinned to the window's right
    /// edge gets clipped when flying out rightward — upward-popping
    /// means a right-aligned bottom trigger, so cascades must fly
    /// left)
    pub(super) flip_cascade: bool,
    /// 主题颜色令牌（Copy 按帧快照） / theme color tokens (Copy per-frame snapshot)
    pub(super) colors: ThemeColor,
    /// 动作回调 / action callback
    pub(super) on_action: &'a MenuActionHandler,
    /// 当前展开路径（按深度索引）/ the current expansion path
    /// (indexed by depth)
    pub(super) open_path: &'a [&'static str],
    /// 子菜单切换回调 / submenu toggle callback
    pub(super) on_submenu_toggle: &'a MenuSubmenuToggleHandler,
}

/// 选中标记槽：固定宽占位容器，`checked` 时内嵌对勾图标。
/// 所有动作/子菜单条目统一携带，无标记条目的文字因此与有标记
/// 条目保持左对齐（对齐 shadcn DropdownMenu 的槽位语义）。
///
/// Checkmark slot: a fixed-width placeholder container carrying the
/// check icon when `checked`. Every action/submenu entry carries one,
/// so unchecked entries keep their text aligned with checked ones
/// (mirroring shadcn DropdownMenu slot semantics).
///
/// Params：
/// - `checked`（`bool`）：是否呈现选中标记 / whether checked
/// - `colors`（`&ThemeColor`）：主题颜色令牌 / theme color tokens
fn check_slot(checked: bool, colors: &ThemeColor) -> gpui::AnyElement {
    let slot = div()
        .w(tokens::ui_rem(CHECK_SLOT_WIDTH))
        .flex_none()
        .flex()
        .items_center()
        .justify_center();
    if checked {
        slot.child(
            svg()
                .path(IconName::Check.path())
                .size(tokens::ui_rem(CHECK_ICON_SIZE))
                .text_color(colors.popover_foreground),
        )
        .into_any_element()
    } else {
        slot.into_any_element()
    }
}

/// 渲染单个菜单条目（动作/分隔线/子菜单），子菜单展开时把飞出面板
/// 作为条目的绝对定位子元素递归渲染。 / Render one menu entry
/// (action/separator/submenu); an expanded submenu recursively renders
/// its flyout as an absolutely positioned child of the entry.
///
/// Params：
/// - `entry`（`&MenuEntry`）：菜单条目 / menu entry
/// - `id_prefix`（`String`）：元素 id 前缀（按层级路径累加） / element id prefix (accumulated along the hierarchy path)
/// - `depth`（`usize`）：层级深度（0 为顶层下拉） / hierarchy depth (0 = top-level dropdown)
/// - `ctx`（`&EntryCtx`）：随递归不变的渲染上下文 / rendering context unchanged across recursion
pub(super) fn render_entry(
    entry: &MenuEntry,
    id_prefix: String,
    depth: usize,
    ancestors: &[&'static str],
    ctx: &EntryCtx,
) -> gpui::AnyElement {
    // 上下文解包为局部变量，保持下方呈现代码与单级时代一致。
    // Unpack the context into locals so the presentation code below
    // stays identical to the single-level era.
    let open = ctx.open;
    let flip_cascade = ctx.flip_cascade;
    let colors = &ctx.colors;
    let on_action = ctx.on_action;
    let open_path = ctx.open_path;
    let on_submenu_toggle = ctx.on_submenu_toggle;
    match entry {
        MenuEntry::Separator => div()
            .h(tokens::ui_rem(MENU_SEPARATOR_HEIGHT))
            .flex()
            .items_center()
            .child(
                div()
                    .h(tokens::ui_rem(MENU_SEPARATOR_LINE))
                    .w_full()
                    .bg(colors.border),
            )
            .into_any_element(),
        MenuEntry::Action {
            id,
            label,
            enabled,
            checked,
            shortcut,
        } => {
            let action_id: &'static str = id;
            let mut item = div()
                .id(ElementId::from(id_prefix))
                .h(tokens::ui_rem(MENU_ITEM_HEIGHT))
                .px(tokens::ui_rem(MENU_ITEM_PADDING_X))
                .flex()
                .items_center()
                .whitespace_nowrap()
                .child(check_slot(*checked, colors))
                .child(*label)
                .when_some(*shortcut, |item, hint| {
                    item.child(
                        div()
                            .flex_1()
                            .flex()
                            .justify_end()
                            .pl(tokens::ui_rem(16.0))
                            .text_color(colors.muted_foreground)
                            .text_size(tokens::ui_rem(11.0))
                            .child(hint),
                    )
                });
            if *enabled {
                item = item.text_color(colors.popover_foreground);
                // 仅打开期接线事件；淡出保留期条目只读。
                // Events are wired only while open; items are inert during
                // the fade-out retention period.
                if open {
                    let action = on_action.clone();
                    let submenu_toggle = on_submenu_toggle.clone();
                    item = item
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.accent))
                        .on_click(move |_, window, cx| {
                            (action)(&MenuAction { action: action_id }, window, cx);
                        });
                    // 悬停普通动作项请求把展开路径收缩到所在面板深度：
                    // 顶层项收缩为空（全关），飞出面板内的项收缩到祖先
                    // 链（保持面板自身展开，只收起更深的级联）——路径
                    // 模型下深层派发不再自杀（单值时代 depth>0 派发
                    // 会顶掉自身面板的展开态，只能不接线）。 / Hovering
                    // a plain action requests collapsing the expansion
                    // path to the hosting panel's depth: top-level
                    // entries collapse to empty (close-all), entries
                    // inside flyouts collapse to the ancestor chain
                    // (keeping their own panel expanded, only deeper
                    // cascades close) — under the path model deep
                    // dispatch is no longer suicidal (in the single-value
                    // era a depth>0 dispatch would evict the hosting
                    // panel's own state, so it had to stay unwired).
                    {
                        let collapse_path: Vec<&'static str> = ancestors.to_vec();
                        item = item.on_hover(move |hovering, window, cx| {
                            if *hovering {
                                arm_hover_intent(
                                    collapse_path.clone(),
                                    &submenu_toggle,
                                    window,
                                    cx,
                                );
                            } else {
                                void_hover_intent(&collapse_path);
                            }
                        });
                    }
                }
            } else {
                item = item.text_color(colors.muted_foreground).opacity(0.55);
            }
            item.into_any_element()
        }
        MenuEntry::Submenu {
            id,
            label,
            enabled,
            entries,
        } => {
            let submenu_id: &'static str = id;
            // 展开判定按深度索引路径——路径模型下祖先链自然约束
            // （深度 d 的条目可见即意味着其祖先链已展开）/ expansion
            // is determined by indexing the path at this depth — under
            // the path model the ancestor chain is implicitly
            // constrained (a depth-d entry being visible at all means
            // its ancestors are already expanded)
            let expanded = open_path.get(depth) == Some(&submenu_id);
            let mut item = div()
                .id(ElementId::from(id_prefix.clone()))
                .h(tokens::ui_rem(MENU_ITEM_HEIGHT))
                .px(tokens::ui_rem(MENU_ITEM_PADDING_X))
                .flex()
                .items_center()
                .whitespace_nowrap()
                // 子菜单项无选中标记，但同样预留槽位保持文字对齐 /
                // submenu entries never carry checkmarks but reserve the
                // slot anyway to keep the text aligned
                .child(check_slot(false, colors))
                .child(div().flex_1().child(*label))
                .child(
                    // 级联指示统一使用 lucide chevron-right / The cascading
                    // indicator consistently uses the lucide chevron-right
                    svg()
                        .path(IconName::ChevronRight.path())
                        .size(tokens::ui_rem(SUBMENU_ICON_SIZE)),
                );
            if *enabled {
                item = item.text_color(colors.popover_foreground);
                if open {
                    let submenu_toggle = on_submenu_toggle.clone();
                    // 目标展开路径：祖先链+自身——多级级联共存的路径
                    // 语义（hover 二级不再顶掉一级）/ the target
                    // expansion path: ancestor chain plus self — the
                    // path semantics of multi-level cascade coexistence
                    // (hovering a second-level entry no longer evicts
                    // the first)
                    let mut target_path: Vec<&'static str> = ancestors.to_vec();
                    target_path.push(submenu_id);
                    item = item
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.accent))
                        .on_hover(move |hovering, window, cx| {
                            if *hovering {
                                arm_hover_intent(target_path.clone(), &submenu_toggle, window, cx);
                            } else {
                                void_hover_intent(&target_path);
                            }
                        });
                }
            } else {
                item = item.text_color(colors.muted_foreground).opacity(0.55);
            }
            // 展开时在条目右缘飞出下一级面板；负 top 让飞出面板的首项
            // 与本条目顶缘对齐（扣除面板纵向 padding 与边框）。
            // When expanded, the next-level panel flies out at the entry's
            // right edge; the negative top aligns the flyout's first item
            // with this entry's top edge (subtracting panel vertical
            // padding and border).
            // 条目统一作为 relative 容器，展开时以绝对定位承载飞出面板。
            // The entry is always a relative container, hosting the
            // absolutely positioned flyout when expanded.
            item = item.relative();
            if expanded {
                // 飞出方向按宿主面板处境翻转：右缘场景向左飞（否则
                // 飞出面板直接出窗被裁——播放器菜单贴子窗体右缘，
                // 右飞的级联完全不可见），默认保持右飞 / flyout
                // direction flips with the host panel's situation:
                // leftward in right-edge scenarios (otherwise the flyout
                // leaves the window and gets clipped — the player menu
                // hugs the child window's right edge and rightward
                // cascades are invisible), rightward by default
                let positioned = div().absolute();
                let positioned = if flip_cascade {
                    positioned.right(relative(1.0))
                } else {
                    positioned.left(relative(1.0))
                };
                // 垂直生长方向同样随处境翻转：向上弹出的菜单中条目
                // 靠近窗底，flyout 向下生长会出窗底被裁——改为底缘
                // 锚定向**上**生长（末项与本条目底缘对齐，与默认的
                // 首项顶对齐互为镜像）；向下弹出场景保持向下生长 /
                // the vertical growth direction flips with the situation
                // too: in an upward-popping menu the entries sit near the
                // window bottom, so a downward-growing flyout clips at
                // the window's lower edge — anchor at the bottom edge
                // and grow **upward** instead (the last item aligns with
                // this entry's bottom edge, mirroring the default
                // first-item top alignment); downward-popping scenarios
                // keep growing downward
                let positioned = if flip_cascade {
                    positioned.bottom(tokens::ui_rem(-(MENU_PANEL_PADDING_Y + 1.0)))
                } else {
                    positioned.top(tokens::ui_rem(-(MENU_PANEL_PADDING_Y + 1.0)))
                };
                let mut flyout = positioned
                    // 与顶层下拉同一语义：宽度按内容自适应、最小宽度兜底 /
                    // same semantics as the top-level dropdown: content
                    // width with a minimum floor
                    .min_w(tokens::ui_rem(SUBMENU_WIDTH))
                    .flex()
                    .flex_col()
                    .py(tokens::ui_rem(MENU_PANEL_PADDING_Y))
                    .bg(colors.popover)
                    .border_1()
                    .border_color(colors.border)
                    .rounded(tokens::ui_rem(MENU_PANEL_RADIUS))
                    .shadow_md()
                    // 飞出面板超出宿主下拉边界，需独立遮挡底层命中。
                    // The flyout extends beyond its host dropdown and must
                    // occlude hit tests underneath on its own.
                    .occlude();
                for (index, child_entry) in entries.iter().enumerate() {
                    flyout = flyout.child(render_entry(
                        child_entry,
                        format!("{id_prefix}-sub-{index}"),
                        depth + 1,
                        // 递归下探一层：祖先链追加本条目 id / recursing
                        // one level down: the ancestor chain gains this
                        // entry's id
                        &{
                            let mut chain = ancestors.to_vec();
                            chain.push(submenu_id);
                            chain
                        },
                        ctx,
                    ));
                }
                item = item.child(flyout);
            }
            item.into_any_element()
        }
    }
}
