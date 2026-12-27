//! 下拉浮层面板 / Select overlay panel
//!
//! 本文件承载浮层列表本体的构造：绝对偏移落位到触发器下方、宽度
//! 精确匹配触发器、遮挡下层命中（`occlude`）、点击外部关闭与选项
//! 选中接线。浮层仅由 `view.rs` 在开态经 `deferred` 载体装配——
//! 载体坐标系锚定 root 原点，`top(触发器高+2)` 精确落位触发器下缘。 /
//! This file builds the overlay list itself: absolute offsets landing
//! below the trigger, width exactly matching the trigger, occlusion of
//! hit tests below (`occlude`), outside-click dismissal and item
//! selection wiring. The overlay is assembled only by `view.rs` while
//! open through the `deferred` carrier — the carrier's coordinate
//! system anchors to the root origin, so `top(trigger height + 2)`
//! lands exactly at the trigger's bottom edge.

use gpui::{Entity, MouseButton, MouseDownEvent, SharedString, div, prelude::*};

use crate::theme::ThemeColor;
use crate::theme::tokens::ui_rem;

use super::state::{SelectItem, SelectState};
use gpui_ct_kit_assets::IconName;

/// 浮层面板构造（列表本体——`deferred` 载体内）/ Builds the overlay
/// panel (the list itself, inside the `deferred` carrier)
///
/// Params：
/// - `items`：&[SelectItem] 候选 / candidates
/// - `selected`：`&Option<SharedString>` 当前选中 / current selection
/// - `entity`：`&Entity<SelectState>` 状态实体 / state entity
/// - `colors`：&ThemeColor 主题色 / theme colors
/// - `width`：`Option<f32>` 触发器宽度（浮层精确匹配）/ trigger width (exactly matched by the overlay)
/// - `height`：f32 触发器高度（浮层纵向偏移联动）/ trigger height (drives the overlay's vertical offset)
/// - `opens_up`：bool 浮层是否向上展开 / whether the overlay opens upward
///
/// 返回 / Returns：浮层元素 / the overlay element
pub(super) fn dropdown_overlay(
    items: &[SelectItem],
    selected: &Option<SharedString>,
    entity: &Entity<SelectState>,
    colors: &ThemeColor,
    width: Option<f32>,
    height: f32,
    opens_up: bool,
) -> gpui::AnyElement {
    // deferred 载体从触发器原点布局且自身高度为零——默认浮层用绝对偏
    // 移落位到触发器下方（触发器高+边框，间距 2）；贴底调用方翻转时，
    // 零高载体的底缘就在触发器顶边，`bottom(2)` 已足以让列表底边贴到
    // 触发器上方并向上生长。若误加触发器高度，浮层会额外上移一整行。
    // / the deferred carrier lays out from the trigger origin and has zero
    // height itself — by default the overlay lands below the trigger via
    // absolute offsets (trigger height plus borders, gap 2); when a
    // bottom-edge caller flips direction, the zero-height carrier's bottom
    // edge is already at the trigger's top edge, so `bottom(2)` is enough
    // to place the list just above the trigger and grow upward. Adding the
    // trigger height here would incorrectly lift the overlay by a whole row.
    // 浮层与候选行 id 同样按状态实体命名。仅触发器唯一还不够：两个
    // 下拉快速交替开闭时，同名列表 hitbox 仍可能被跨帧复用并错误接管
    // 新浮层中的点击。 / the overlay and candidate-row ids are likewise
    // namespaced by the state entity. A unique trigger alone is not enough:
    // when two dropdowns open and close in quick succession, identically
    // named list hitboxes can still be reused across frames and wrongly
    // capture clicks meant for the new overlay.
    let mut list = div()
        .id(format!("select-list-{}", entity.entity_id()))
        .absolute()
        .left_0();
    if opens_up {
        list = list.bottom(ui_rem(2.0));
    } else {
        list = list.top(ui_rem(height + 2.0));
    }
    let mut list = list
        // 浮层宽度精确匹配触发器（shadcn select 惯例——长项溢出
        // 省略而非撑宽错位）/ the overlay width exactly matches the
        // trigger (shadcn select convention — long items ellipsize
        // rather than stretching out of alignment)
        .w(ui_rem(width.unwrap_or(120.0)))
        .max_h(ui_rem(240.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .bg(colors.popover)
        .border_1()
        .border_color(colors.border)
        .rounded(ui_rem(4.0))
        .py(ui_rem(2.0))
        .shadow_lg()
        // 遮挡下层命中：deferred 浮层绘制于主场景之后，无 occlude 时
        // 点击穿透到下层触发器形成双重派发——浮层选项 choose 与下层
        // 行触发器 toggle 同时执行（choose 收起的瞬间另一个下拉打开，
        // 视觉即"点击不收起"）；菜单 popup 已沉淀同款纪律。 / occlude
        // hit tests below: a deferred overlay paints after the main
        // scene, and without occlusion clicks leak through to triggers
        // underneath, causing double dispatch — the item's choose and the
        // underlying row trigger's toggle fire together (the moment
        // choose collapses one list, another opens underneath, which
        // reads as "won't collapse on click"); the menu popup carries
        // the same discipline.
        .occlude()
        // 点击外部关闭（浮层自身区域外）——`window.refresh()` 不可省：
        // `close()` 的 entity notify 无人 observe（宿主只 subscribe
        // Changed 事件），没有显式 refresh 时状态已关但帧不重绘，
        // 浮层视觉残留——左键"看似正常"纯因点击连带重绘，右键无
        // 连带于是暴露（实证：左/右键的关闭状态机均正常，差异只在
        // 重绘链路）。 / outside clicks close (anywhere beyond the
        // list itself) — the `window.refresh()` is mandatory: close()'s
        // entity notify has no observer (hosts only subscribe to the
        // Changed event), so without an explicit refresh the state
        // closes but the frame never repaints, leaving the overlay
        // visually stuck — left clicks merely "seem fine" thanks to
        // click-induced repaints, while right clicks expose the gap
        // (evidence: the close state machine works for both buttons;
        // the difference is repaint linkage only).
        .on_mouse_down_out({
            let entity = entity.clone();
            move |event: &MouseDownEvent, window, cx| {
                entity.update(cx, |state, cx| {
                    state.close(cx);
                    // 只有左键外部按下才记录 toggle 抑制：触发器也只响
                    // 应左键。右键关闭浮层后若残留坐标恰好等于后续一次左
                    // 击位置，位置启发式无法区分两次事件，会吞掉合法
                    // toggle；限制按键后该残留路径根本不存在。 / only a
                    // left-button outside press records toggle suppression,
                    // because the trigger itself also responds only to the
                    // left button. If a residue from a right-button close
                    // happened to equal a later left-click position, the
                    // position heuristic could not distinguish the two
                    // events and would swallow a valid toggle; constraining
                    // the button eliminates that residue path entirely.
                    if event.button == MouseButton::Left {
                        state.suppress_toggle_at = Some(event.position);
                    }
                });
                window.refresh();
            }
        });
    for item in items {
        let id = item.id.clone();
        let is_selected = selected.as_ref() == Some(&item.id);
        let entity = entity.clone();
        list = list.child(
            div()
                .id(SharedString::from(format!(
                    "select-item-{}-{}",
                    entity.entity_id(),
                    item.id
                )))
                .h(ui_rem(24.0))
                // 行高必须固定：候选超过 max-h 时列表应滚动，而不是让
                // flex 默认收缩把每项压矮；否则短列表（如格式）与长列表
                // （如编码）会呈现不同行高。 / the row height must stay
                // fixed: when candidates exceed max-h the list should scroll
                // rather than letting default flex shrink compress every item;
                // otherwise short lists (such as formats) and long lists (such
                // as codecs) render different row heights.
                .flex_none()
                .px(ui_rem(8.0))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .text_size(ui_rem(12.0))
                .text_color(colors.popover_foreground)
                .when(is_selected, |row| row.text_color(colors.accent_foreground))
                .hover(|style| style.bg(colors.accent))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    entity.update(cx, |state, cx| state.choose(id.clone(), cx));
                    // 同 toggle——choose 后浮层应收起，无显式 refresh 则
                    // 状态已关而视觉残留（"点击不收起"实证）/ same as
                    // toggle — after choose the overlay should collapse;
                    // without an explicit refresh the state closes while
                    // the visual lingers (the "won't collapse on click"
                    // evidence)
                    window.refresh();
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(item.label.clone()),
                )
                .child(
                    // 选中勾选 / check mark for the selected item
                    if is_selected {
                        gpui::svg()
                            .path(IconName::Check.path())
                            .size(ui_rem(12.0))
                            .text_color(colors.accent_foreground)
                            .into_any_element()
                    } else {
                        div().size_0().into_any_element()
                    },
                ),
        );
    }
    list.into_any_element()
}
