//! 分隔线共享 trait 落位 / Separator shared-trait placement
//!
//! 本文件集中实现分隔线对 [`gpui::Styled`] 的适配，让调用方可以
//! 像使用 Tailwind 风格链式 API 一样覆盖外边距、尺寸或其他样式。
//!
//! This file centralizes the separator's [`gpui::Styled`] adapter so
//! callers can override margins, sizing or other styles through the same
//! Tailwind-like fluent API.

use super::model::Separator;
use gpui::{StyleRefinement, Styled};

impl Styled for Separator {
    /// 暴露样式覆盖存储（`.mx()` / `.bg()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.mx()` / `.bg()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
