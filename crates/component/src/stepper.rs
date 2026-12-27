//! 数字步进器组件装配 / Numeric stepper component assembly
//!
//! 本文件只做模块装配与公共导出，不承载实现：状态实体与事件位于
//! `state.rs`，[`gpui::RenderOnce`] 呈现位于 `view.rs`。 /
//! This file only assembles modules and re-exports the public API; it
//! carries no implementation. The state entity and events live in
//! `state.rs`, and the [`gpui::RenderOnce`] presentation lives in
//! `view.rs`.
//!
//! 形态为 shadcn 数字步进惯例：`[−][值][+]` 一体圆角边框三段式，
//! 边界处对应按钮禁用。值由实体自持并钳制在 `[min, max]` 内——
//! 消费方无需再做合法性校验。 / The shape follows the shadcn number
//! stepper convention: `[−][value][+]` inside one rounded border,
//! with the corresponding button disabled at either bound. The value
//! is entity-held and clamped within `[min, max]` — consumers need
//! no further validation.

mod state;
mod view;

pub use state::{StepperEvent, StepperState};
pub use view::Stepper;
