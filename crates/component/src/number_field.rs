//! 数字字段组件装配 / Number-field component assembly
//!
//! 本文件只做模块装配与公共导出，不承载实现：呈现位于 `view.rs`，
//! 链式禁用配置位于 `traits.rs`，键盘命令纯映射位于 `keyboard.rs`，
//! 滚轮方向纯逻辑位于 `wheel.rs`。 /
//! This file only assembles modules and re-exports the public API; it
//! carries no implementation. Presentation lives in `view.rs`, fluent
//! disabled configuration in `traits.rs`, pure keyboard-command mapping in
//! `keyboard.rs`, and pure wheel-direction logic in `wheel.rs`.
//!
//! 形态参考现代前端 number-field：`[−][居中输入][+]` 三段处于单一
//! 圆角边框内。组件刻意复用 [`super::spinbox::SpinboxState`] 的数值
//! 状态机——浮点域、精度、钳制、失焦提交与确认前静默提交只有一份
//! 事实；本组件只是水平步进呈现，不复制状态逻辑。 / The shape follows
//! the modern frontend number-field: `[−][centered input][+]` inside one
//! rounded frame. The component deliberately reuses
//! [`super::spinbox::SpinboxState`] as its numeric state machine — the
//! float domain, precision, clamping, blur commit and quiet pre-confirm
//! commit have a single source of truth; this component is only a
//! horizontal-stepper presentation and does not copy state logic.

#[cfg(test)]
mod interactive_tests;
mod keyboard;
mod traits;
mod view;
mod wheel;

pub use view::NumberField;
