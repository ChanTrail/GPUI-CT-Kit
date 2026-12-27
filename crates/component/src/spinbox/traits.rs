//! 浮点微调框共享 trait 落位。
//!
//! Spinbox shared-trait placement.
//!
//! 本文件只承载链式禁用态配置；尺寸与宽度仍由组件自带方法表达，
//! 状态实体不被渲染期配置改写。 / This file only carries fluent
//! disabled-state configuration; sizing and width stay expressed by the
//! component's own methods, and the state entity is never mutated by
//! render-time configuration.

use super::view::Spinbox;
use crate::theme::Disableable;

impl Disableable for Spinbox {
    /// 设置渲染期禁用态；禁用后输入区呈现静态文本镜像，上下箭头也
    /// 不再接受点击。 / Set the render-time disabled state; while
    /// disabled the input area renders as a static text mirror and the
    /// up/down arrows no longer accept clicks.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
