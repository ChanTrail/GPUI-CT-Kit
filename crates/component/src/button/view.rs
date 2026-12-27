//! 按钮呈现 / Button presentation
//!
//! 本文件只负责把 [`Button`] 的受控配置一次性转换为 gpui 元素：
//! 尺寸、变体配色、图标/标签排布、hover、禁用镜像与点击回调接线。
//! 它不保存状态，也不决定点击后的业务结果；状态写回由宿主视图在
//! 回调中完成，保持单向数据流。
//!
//! This file only converts [`Button`]'s controlled configuration into a
//! gpui element once: sizing, variant colors, icon/label layout, hover,
//! disabled mirroring and click-callback wiring. It stores no state and
//! decides no business outcome; the host view writes state back inside
//! the callback, preserving unidirectional data flow.

use super::metrics::{CONTENT_INSET_X, ICON_GAP, ICON_SIZE};
use super::model::Button;
use super::palette;
use crate::theme::{ActiveTheme, ThemeColor, tokens};
use gpui::prelude::*;
use gpui::{App, MouseButton, Styled, Window, div, svg};

impl RenderOnce for Button {
    /// 渲染按钮为一次性元素。 / Render the button as a one-shot element.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // `Theme` 经 `Deref` 直通颜色令牌组；变体到令牌的映射集中在
        // `palette` 模块，避免呈现逻辑与主题规则纠缠。 / `Theme` derefs
        // straight into the color token set; variant-to-token mapping is
        // centralized in the `palette` module so presentation logic and
        // theme rules stay separate.
        let colors: &ThemeColor = cx.theme();
        let palette = palette::resolve(colors, self.variant);
        // 选中态：无底色变体常驻 hover 底色（工具栏激活项语义）。
        // Selected state: fill-less variants keep the hover fill on
        // (active toolbar-item semantics).
        let selected_bg = if self.selected && palette.background.is_none() {
            Some(palette.hover_background)
        } else {
            palette.background
        };
        let has_icon = self.icon.is_some();
        let height = self.control_height();
        let mut el = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .h(tokens::ui_rem(height))
            .px(tokens::ui_rem(CONTENT_INSET_X))
            .rounded(tokens::ui_rem(tokens::RADIUS_MD))
            .border_1()
            .border_color(palette.border)
            .text_size(tokens::ui_rem(tokens::TEXT_TITLE_SIZE))
            .font_weight(tokens::TEXT_WEIGHT_MEDIUM)
            .text_color(palette.foreground)
            .when(has_icon, |d| d.gap(tokens::ui_rem(ICON_GAP)))
            .when_some(selected_bg, |d, bg| d.bg(bg))
            // 调用方样式覆盖最后应用（宽度/圆角等可整体推翻默认）。
            // Caller style refinement applies last (width/radius etc.
            // can override the defaults wholesale).
            .refine_style(&self.style);
        if self.disabled {
            el = el.opacity(0.5);
        }
        if let Some(icon) = self.icon {
            let icon_size = self.icon_size.unwrap_or(ICON_SIZE);
            // 图标是矢量图形而不是可压缩文本；缺少 `flex_none` 时，固定
            // 宽度图标按钮会先扣除默认横向内边距，再把 SVG 当作普通 flex
            // 子项压缩，导致显式 icon_size 在窄按钮中被静默缩小。 / The
            // icon is vector artwork rather than compressible text; without
            // `flex_none`, a fixed-width icon button first subtracts the
            // default horizontal inset and then shrinks the SVG as an
            // ordinary flex child, silently reducing an explicit icon_size
            // inside narrow buttons.
            el = el.child(svg().path(icon).size(tokens::ui_rem(icon_size)).flex_none());
        }
        if let Some(label) = self.label {
            el = el.child(label);
        }
        if !self.disabled {
            el = el
                .hover(move |style| style.cursor_default().bg(palette.hover_background))
                .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                    window.prevent_default();
                });
            if let Some(on_click) = self.on_click {
                el = el.on_click(move |ev, window, cx| on_click(ev, window, cx));
            }
        }
        el
    }
}
