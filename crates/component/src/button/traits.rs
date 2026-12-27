//! 按钮共享 trait 落位 / Button shared-trait placement
//!
//! 本文件集中实现按钮对库内共享 trait 的适配：变体选择、禁用、
//! 选中、尺寸与样式覆盖。实现只写入 [`Button`] 的受控配置，不产生
//! 任何副作用。
//!
//! This file centralizes the button's adapters for library-wide shared
//! traits: variant selection, disabling, selection, sizing and style
//! refinement. The implementations only write [`Button`]'s controlled
//! configuration and cause no side effects.

use super::model::Button;
use super::variant::{ButtonVariant, ButtonVariants};
use crate::theme::{Disableable, Selectable, Sizable, Size};
use gpui::{StyleRefinement, Styled};

impl ButtonVariants for Button {
    /// 设置变体落位。 / Place the variant.
    ///
    /// Params：
    /// - `variant`（[`ButtonVariant`]）：目标变体 / target variant
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Disableable for Button {
    /// 设置禁用态。 / Set the disabled state.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Button {
    /// 设置选中态。 / Set the selected state.
    ///
    /// Params：
    /// - `selected`（`bool`）：是否选中 / whether selected
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// 当前是否选中。 / Whether currently selected.
    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Sizable for Button {
    /// 设置尺寸档位。 / Set the size step.
    ///
    /// Params：
    /// - `size`（`impl Into<Size>`）：尺寸档位 / size step
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for Button {
    /// 暴露样式覆盖存储（`.w()` / `.rounded()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.w()` / `.rounded()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
