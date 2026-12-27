//! 浮点微调框组件装配 / Spinbox component assembly
//!
//! 本文件只做模块装配与公共导出，不承载实现：状态实体与事件位于
//! `state.rs`，[`gpui::RenderOnce`] 呈现位于 `view.rs`。 /
//! This file only assembles modules and re-exports the public API; it
//! carries no implementation. The state entity and events live in
//! `state.rs`, and the [`gpui::RenderOnce`] presentation lives in
//! `view.rs`.
//!
//! 形态为经典 spinbox 惯例：输入框可直输（失焦/回车提交解析钳制），
//! 右侧窄条垂直堆叠上下半高箭头。数值域为 **f64 浮点**（正负、
//! 小数精度可配）——与 u32 整数步进器互补：音频延迟等有符号小数
//! 场景用本组件。值由实体自持并钳制在 `[min, max]` 内——消费方
//! 无需再做合法性校验。 / The shape follows the classic spinbox
//! convention: the input accepts direct typing (parsing and clamping
//! commit on blur/enter) while two half-height arrows stack vertically
//! in a narrow strip on the right. The numeric domain is **f64 floats**
//! (sign, configurable decimal precision) — complementary to the u32
//! integer stepper: signed-decimal scenarios like audio delay use this
//! component. The value is entity-held and clamped within
//! `[min, max]` — consumers need no further validation.

mod repeat;
mod state;
mod traits;
mod view;

pub use state::{SpinboxEvent, SpinboxState};
pub use view::Spinbox;
