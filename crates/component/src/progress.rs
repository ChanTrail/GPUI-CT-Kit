//! 进度组件装配 / Progress component assembly
//!
//! 模块装配与公共导出：条形原语位于 `bar.rs`，带标题/百分比/取消
//! 组合件位于 `view.rs`。
//! Module assembly and public exports: the bar primitive lives in
//! `bar.rs`, the composite with heading/percentage/cancel lives in
//! `view.rs`.

mod bar;
mod view;

pub use bar::ProgressBar;
pub use view::{PercentPlacement, Progress};
