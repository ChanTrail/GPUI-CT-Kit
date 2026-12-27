//! 标题栏组件装配 / Titlebar component assembly
//!
//! 外层只装配导出：三态配置位于 `config.rs`，拖拽手势位于 `drag.rs`，
//! 按钮与标题区位于 `controls.rs`，根组件装配位于 `view.rs`；窗口控制
//! 图标字节常量位于 `icons.rs`（svg 文件在 `titlebar/icons/` 子目录，
//! 编译期内嵌）。
//!
//! The outer layer only assembles exports: tri-state configuration lives in
//! `config.rs`, the drag gesture in `drag.rs`, buttons/title area in
//! `controls.rs`, and root-component assembly in `view.rs`; the window
//! control icon byte constants live in `icons.rs` (svg files in the
//! `titlebar/icons/` subdirectory, embedded at compile time).

mod config;
mod controls;
mod drag;
mod icons;
mod view;

pub use config::{TitlebarCloseAction, TitlebarControlState, TitlebarControls, TitlebarTitleAlign};
pub use view::Titlebar;
