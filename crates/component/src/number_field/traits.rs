//! 数字字段共享 trait 落位 / Number-field shared-trait placement
//!
//! 本文件只承载链式禁用态配置；宽度由组件自带方法表达，状态实体不
//! 被渲染期配置改写。 / This file only carries fluent disabled-state
//! configuration; width stays expressed by the component's own method,
//! and the state entity is never mutated by render-time configuration.

use super::view::NumberField;
use crate::theme::Disableable;

impl Disableable for NumberField {
    /// 设置渲染期禁用态；禁用后输入区呈现静态文本镜像，左右步进按钮
    /// 与聚焦滚轮步进都不再接受交互。 / Set the render-time disabled
    /// state; while disabled the input area renders as a static text
    /// mirror, and neither the side steppers nor focused-wheel stepping
    /// accepts interaction.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
