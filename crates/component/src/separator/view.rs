//! 分隔线呈现 / Separator presentation
//!
//! 本文件只负责把 [`Separator`] 的方向与颜色配置一次性转换为 gpui
//! 元素：长度方向占满容器，交叉轴恒为 1 物理像素，颜色默认取主题
//! 边框令牌。组件无状态、无交互，也不含业务语义。
//!
//! This file only converts [`Separator`]'s orientation and color
//! configuration into a gpui element once: the long axis fills the
//! container, the cross axis stays at 1 physical pixel, and the color
//! defaults to the theme border token. The component is stateless,
//! non-interactive and free of business semantics.

use super::metrics::HAIRLINE;
use super::model::Separator;
use crate::theme::ActiveTheme;
use gpui::prelude::*;
use gpui::{App, Axis, Styled, Window, div, px};

impl RenderOnce for Separator {
    /// 渲染分隔线为一次性元素。 / Render the separator as a one-shot element.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // 经 `Deref` 直通颜色令牌组取色（`Theme` 解引用即 `ThemeColor`）。
        // Read the color token straight through `Deref` (a `Theme`
        // dereferences into `ThemeColor`).
        let color = self.color.unwrap_or(cx.theme().border);
        // 长度方向占满容器、交叉轴恒 1 物理像素；`flex_none` 避免在
        // flex 容器里被压缩/拉伸破坏发丝厚度。
        // The long axis fills the container while the cross axis stays
        // 1 physical pixel; `flex_none` keeps flex containers from
        // compressing/stretching the hairline thickness away.
        let line = div().flex_none().bg(color);
        // 调用方样式覆盖最后应用（外边距/颜色等可整体推翻默认）。
        // Caller style refinement applies last (margins/color etc. can
        // override the defaults wholesale).
        match self.axis {
            Axis::Horizontal => line.w_full().h(px(HAIRLINE)),
            Axis::Vertical => line.h_full().w(px(HAIRLINE)),
        }
        .refine_style(&self.style)
    }
}
