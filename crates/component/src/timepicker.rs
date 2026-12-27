//! 时间选择器组件装配 / Time-picker component assembly
//!
//! 本文件只做模块装配与公共导出，不承载实现：复合状态实体与事件位于
//! `state.rs`，时/分/秒纯换算位于 `time.rs`，[`gpui::RenderOnce`]
//! 呈现位于 `view.rs`，链式禁用配置位于 `traits.rs`。 / This file only
//! assembles modules and re-exports the public API; it carries no
//! implementation. The composite state entity and events live in
//! `state.rs`, pure hour/minute/second conversion in `time.rs`,
//! [`gpui::RenderOnce`] presentation in `view.rs`, and fluent disabled
//! configuration in `traits.rs`.
//!
//! 时间选择器把一个非负时长值组合为时、分、秒三个 number-field 段。
//! 消费方只读写总秒数，不接触内部字段；失焦/回车提交、数值钳制、
//! 确认前静默提交与聚焦滚轮步进全部由下层数值状态机统一承载。 / The
//! time picker composes one non-negative duration value into hour, minute
//! and second number-field segments. Consumers read and write total seconds
//! only, never the internal fields; blur/enter commit, numeric clamping,
//! quiet pre-confirm commit and focused-wheel stepping are uniformly owned
//! by the underlying numeric state machine.

mod state;
mod time;
mod traits;
mod view;

pub use state::{TimePickerEvent, TimePickerState};
pub use view::TimePicker;
