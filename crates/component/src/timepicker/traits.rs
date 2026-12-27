//! 时间选择器共享 trait 落位 / Time-picker shared-trait placement
//!
//! 本文件只承载链式禁用态配置；状态实体不被渲染期配置改写。 /
//! This file only carries fluent disabled-state configuration; the state
//! entity is never mutated by render-time configuration.

use super::view::TimePicker;
use crate::theme::Disableable;

impl Disableable for TimePicker {
    /// 设置渲染期禁用态；禁用后时/分/秒三个字段同步呈现静态文本镜像，
    /// 左右步进按钮与聚焦滚轮步进都不再接受交互。 / Set the render-time
    /// disabled state; while disabled the hour/minute/second fields render
    /// as static text mirrors together, and neither side steppers nor
    /// focused-wheel stepping accepts interaction.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
