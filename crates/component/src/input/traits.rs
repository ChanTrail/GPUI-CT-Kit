//! 输入框呈现共享 trait 落位 / Input presentation shared-trait placement
//!
//! 本文件集中实现输入框呈现配置的尺寸、禁用态覆盖与样式覆盖 trait。
//! 实现只写入 [`Input`] 的单帧配置，不改变状态实体。
//!
//! This file centralizes the sizing, disabled-override and style-refinement
//! trait implementations for input presentation configuration. They only
//! write [`Input`]'s one-frame configuration and never mutate the state
//! entity.

use super::model::Input;
use crate::theme::{Disableable, Sizable, Size};
use gpui::{StyleRefinement, Styled};

impl Sizable for Input {
    /// 设置尺寸档位。 / Set the size step.
    ///
    /// Params：
    /// - `size`（`impl Into<Size>`）：尺寸档位 / size step
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for Input {
    /// 渲染期禁用态覆盖：`true`/`false` 均压过状态的受控值；
    /// 不调用则以 [`super::state::InputState`] 的受控禁用态为准。
    /// Render-time disabled override: both `true`/`false` win over the
    /// state's controlled value; when never called, the
    /// [`super::state::InputState`]'s controlled disabled state applies.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }
}

impl Styled for Input {
    /// 暴露样式覆盖存储（`.flex_1()` / `.w()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.flex_1()` / `.w()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
