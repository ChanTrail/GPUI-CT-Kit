//! 复选框组件装配 / Checkbox component assembly
//!
//! 本文件只做模块装配与公共导出，不承载实现：受控配置与链式构建
//! 位于 `model.rs`，共享 trait 落位位于 `traits.rs`，回调类型位于
//! `types.rs`，尺寸与内嵌对勾资产位于 `metrics.rs`，
//! [`gpui::RenderOnce`] 呈现位于 `view.rs`。
//!
//! This file only assembles modules and re-exports the public API; it
//! carries no implementation. Controlled configuration and fluent
//! construction live in `model.rs`, shared-trait placement lives in
//! `traits.rs`, callback types live in `types.rs`, sizing and the
//! embedded checkmark asset live in `metrics.rs`, and the
//! [`gpui::RenderOnce`] presentation lives in `view.rs`.

mod metrics;
mod model;
mod traits;
mod types;
mod view;

#[cfg(test)]
mod interactive_tests;
#[cfg(test)]
mod tests;

pub use model::Checkbox;
