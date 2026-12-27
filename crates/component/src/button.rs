//! 按钮组件装配 / Button component assembly
//!
//! 本文件只做模块装配与公共导出，不承载实现：变体定义位于
//! `variant.rs`，受控配置与链式构建位于 `model.rs`，变体配色解析
//! 位于 `palette.rs`，共享 trait 落位位于 `traits.rs`，回调类型
//! 位于 `types.rs`，[`gpui::RenderOnce`] 呈现位于 `view.rs`，内部
//! 尺寸常量位于 `metrics.rs`。
//!
//! This file only assembles modules and re-exports the public API; it
//! carries no implementation. Variant definitions live in `variant.rs`,
//! controlled configuration and fluent construction live in `model.rs`,
//! variant color resolution lives in `palette.rs`, shared-trait placement
//! lives in `traits.rs`, callback types live in `types.rs`, the
//! [`gpui::RenderOnce`] presentation lives in `view.rs`, and internal
//! sizing constants live in `metrics.rs`.

mod metrics;
mod model;
mod palette;
mod traits;
mod types;
mod variant;
mod view;

#[cfg(test)]
mod tests;

pub use model::Button;
pub use variant::{ButtonVariant, ButtonVariants};
