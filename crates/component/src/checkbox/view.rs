//! 复选框呈现 / Checkbox presentation
//!
//! 本文件只负责把 [`Checkbox`] 的受控配置一次性转换为 gpui 元素：
//! 方盒、对勾、标签、hover、禁用镜像与切换回调接线。点击后是否更新
//! 勾选态由宿主视图决定；组件本身不缓存或篡改业务状态。
//!
//! This file only converts [`Checkbox`]'s controlled configuration into
//! a gpui element once: the box, checkmark, label, hover, disabled mirror
//! and toggle-callback wiring. Whether the checked state changes after a
//! click is decided by the host view; the component itself neither caches
//! nor mutates business state.

use super::metrics::{BOX_GAP, BOX_RADIUS, BOX_SIZE, CHECK_ICON_SIZE, CHECK_SVG, ROW_HEIGHT};
use super::model::Checkbox;
use crate::theme::{ActiveTheme, tokens};
use gpui::prelude::*;
use gpui::{App, ClickEvent, MouseButton, Styled, Window, div, svg};

impl RenderOnce for Checkbox {
    /// 渲染复选框为一次性元素。 / Render the checkbox as a one-shot element.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // 方盒：勾选态 primary 填充 + 同色描边 + 内嵌对勾；未选态透明底
        // + input 描边。对勾字节内嵌编译期，经 GPUI-CT `Svg::data` 直接
        // 渲染，显式着 primary_foreground 色（不依赖级联）。
        // The box: checked paints primary fill + matching border + the
        // embedded checkmark; unchecked is transparent with the input
        // border. The checkmark bytes are embedded at compile time and
        // rendered directly through GPUI-CT's `Svg::data`, explicitly
        // colored primary_foreground (no reliance on the cascade).
        let mut box_el = div()
            .flex_none()
            .w(tokens::ui_rem(BOX_SIZE))
            .h(tokens::ui_rem(BOX_SIZE))
            .rounded(tokens::ui_rem(BOX_RADIUS))
            .border_1()
            .border_color(if self.checked {
                theme.primary
            } else {
                theme.input
            })
            .flex()
            .items_center()
            .justify_center();
        if self.checked {
            box_el = box_el.bg(theme.primary).child(
                svg()
                    .data(CHECK_SVG)
                    .size(tokens::ui_rem(CHECK_ICON_SIZE))
                    .text_color(theme.primary_foreground),
            );
        }
        let mut row = div()
            .id(self.id)
            .h(tokens::ui_rem(ROW_HEIGHT))
            .flex()
            .items_center()
            .gap(tokens::ui_rem(BOX_GAP))
            .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
            .text_color(theme.foreground)
            .child(box_el)
            .when_some(self.label, |d, label| d.child(label))
            // 调用方样式覆盖最后应用（行宽/高度等可整体推翻默认）。
            // Caller style refinement applies last (row width/height etc.
            // can override the defaults wholesale).
            .refine_style(&self.style);
        if self.disabled {
            // 禁用：半透明灰显且不挂任何交互监听器。
            // Disabled: half-opacity grey-out with no listeners wired at all.
            return row.opacity(0.5);
        }
        if let Some(on_change) = self.on_change {
            // 目标勾选态在渲染期确定（当前态取反），闭包按值携带。
            // 无回调的行不挂任何交互装饰——受控组件缺了回调永远不会
            // 变化，hover 反馈会误导。 / The target checked state is
            // decided at render time (the inverse of the current one) and
            // carried by value. A row without a callback wires no
            // interaction dressing at all — a controlled component
            // without its callback can never change, so hover feedback
            // would mislead.
            let target = !self.checked;
            row = row
                .cursor_pointer()
                .hover(|style| style.bg(theme.accent))
                .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                    window.prevent_default();
                })
                .on_click(move |_: &ClickEvent, window, cx| {
                    on_change(&target, window, cx);
                    // 复选框是独立交互控件：点击完成切换后不再向父行/卡片
                    // 冒泡，避免批量勾选连带触发父级选中或展开。
                    // A checkbox is an independent interactive control: after
                    // toggling it consumes the click instead of bubbling into
                    // a parent row/card, so batch checking cannot accidentally
                    // select or expand the parent.
                    cx.stop_propagation();
                });
        }
        row
    }
}
