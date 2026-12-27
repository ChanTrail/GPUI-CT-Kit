//! 分隔线配置模型 / Separator configuration model
//!
//! [`Separator`] 是无状态呈现配置：方向、可选颜色与调用方样式覆盖
//! 都在每次渲染时链式传入，组件自身没有跨帧状态。本文件只负责配置
//! 存储与构造/链式写入；样式 trait 位于 `traits.rs`，绘制位于
//! `view.rs`。
//!
//! [`Separator`] is a stateless presentation configuration: orientation,
//! optional color and caller style refinement are supplied fluently on
//! every render, while the component itself keeps no cross-frame state.
//! This file only owns configuration storage, constructors and fluent
//! writes; the style trait lives in `traits.rs`, and painting lives in
//! `view.rs`.
//!
//! 用法 / Usage：
//! ```ignore
//! // 横向满宽发丝线 / horizontal full-width hairline:
//! Separator::horizontal()
//! // 纵向满高、自定义颜色 / vertical full-height, custom color:
//! Separator::vertical().color(theme.muted)
//! ```

use gpui::prelude::*;
use gpui::{Axis, Hsla, StyleRefinement};

/// 分隔线。 / Separator.
///
/// 无状态发丝线：[`Separator::horizontal`] 横向满宽、
/// [`Separator::vertical`] 纵向满高，交叉轴恒 1 物理像素。
/// A stateless hairline: [`Separator::horizontal`] fills width,
/// [`Separator::vertical`] fills height, and the cross axis is always
/// 1 physical pixel.
#[derive(IntoElement)]
pub struct Separator {
    /// 样式覆盖（[`gpui::Styled`] 链写入，最后应用可推翻默认）。
    /// Style overrides (written by the [`gpui::Styled`] chain, applied
    /// last to override the defaults).
    pub(super) style: StyleRefinement,
    /// 线条方向。 / Line orientation.
    pub(super) axis: Axis,
    /// 自定义颜色（`None` 取主题边框令牌）。 / Custom color (`None` uses the theme border token).
    pub(super) color: Option<Hsla>,
}

impl Separator {
    /// 创建横向分隔线（满宽，高 1 物理像素）。
    /// Create a horizontal separator (full width, 1 physical pixel tall).
    pub fn horizontal() -> Self {
        Self {
            style: StyleRefinement::default(),
            axis: Axis::Horizontal,
            color: None,
        }
    }

    /// 创建纵向分隔线（满高，宽 1 物理像素）。
    /// Create a vertical separator (full height, 1 physical pixel wide).
    pub fn vertical() -> Self {
        Self {
            style: StyleRefinement::default(),
            axis: Axis::Vertical,
            color: None,
        }
    }

    /// 自定义线条颜色（默认主题边框令牌 `theme.border`）。
    /// Custom line color (defaults to the theme border token
    /// `theme.border`).
    ///
    /// Params：
    /// - `color`（`impl Into<Hsla>`）：线条颜色 / line color
    #[must_use]
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}
