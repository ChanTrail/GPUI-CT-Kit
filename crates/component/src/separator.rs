//! 分隔线组件装配 / Separator component assembly
//!
//! 本文件只做模块装配与公共导出，不承载实现：方向与颜色配置位于
//! `model.rs`，样式 trait 落位位于 `traits.rs`，发丝厚度常量位于
//! `metrics.rs`，[`gpui::RenderOnce`] 呈现位于 `view.rs`。
//!
//! This file only assembles modules and re-exports the public API; it
//! carries no implementation. Orientation and color configuration live
//! in `model.rs`, style-trait placement lives in `traits.rs`, the
//! hairline thickness constant lives in `metrics.rs`, and the
//! [`gpui::RenderOnce`] presentation lives in `view.rs`.

mod metrics;
mod model;
mod traits;
mod view;

#[cfg(test)]
mod tests;

pub use model::Separator;
