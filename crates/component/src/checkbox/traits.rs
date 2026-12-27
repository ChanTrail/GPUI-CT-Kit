//! 复选框共享 trait 落位 / Checkbox shared-trait placement
//!
//! 本文件集中实现复选框对库内共享 trait 的适配：禁用、选中与样式
//! 覆盖。实现只写入 [`Checkbox`] 的受控配置，不产生任何副作用。
//!
//! This file centralizes the checkbox's adapters for library-wide shared
//! traits: disabling, selection and style refinement. The implementations
//! only write [`Checkbox`]'s controlled configuration and cause no side
//! effects.

use super::model::Checkbox;
use crate::theme::{Disableable, Selectable};
use gpui::{StyleRefinement, Styled};

impl Disableable for Checkbox {
    /// 设置禁用态。 / Set the disabled state.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for Checkbox {
    /// 勾选态即选中态（单选组用法的语义别名，视觉与 [`Checkbox::checked`] 相同）。
    /// The checked state doubles as the selected state (a semantic alias
    /// for radio-group usage; visually identical to [`Checkbox::checked`]).
    ///
    /// Params：
    /// - `selected`（`bool`）：是否选中 / whether selected
    fn selected(mut self, selected: bool) -> Self {
        self.checked = selected;
        self
    }

    /// 当前是否选中（同勾选态）。 / Whether currently selected (same as checked).
    fn is_selected(&self) -> bool {
        self.checked
    }
}

impl Styled for Checkbox {
    /// 暴露样式覆盖存储（`.w()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.w()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
