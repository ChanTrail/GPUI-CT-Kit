//! 主题体系装配 / Theme system assembly
//!
//! 本文件只做模块装配与公共导出，逻辑实现按职责细分到同名子目录：
//! 颜色令牌（`color.rs`）、主题模式（`mode.rs`）、全局主题对象
//! （`theme.rs`）、尺寸排版令牌（`tokens.rs`）、通用尺寸刻度
//! （`sizing.rs`）、共享行为 trait（`traits.rs`）。
//!
//! This file only assembles the module and re-exports its API; the
//! implementations are split by responsibility into the sibling
//! directory: color tokens (`color.rs`), the theme mode (`mode.rs`),
//! the global theme object (`theme.rs`), sizing/typography tokens
//! (`tokens.rs`), the universal size scale (`sizing.rs`), and shared
//! behavior traits (`traits.rs`).

pub mod color;
pub mod mode;
pub mod sizing;
// 项目约定采用 Rust 2024 同名文件/目录模块语法；`theme::theme` 是
// 该约定的自然结果，因此仅在此处豁免 clippy 的 module_inception。
// The project intentionally uses Rust 2024 same-name file/directory
// module syntax; `theme::theme` is a natural consequence, so clippy's
// module_inception lint is exempted only here.
#[allow(clippy::module_inception)]
pub mod theme;
pub mod tokens;
pub mod traits;

pub use color::ThemeColor;
pub use mode::ThemeMode;
pub use sizing::{Sizable, Size};
pub use theme::{ActiveTheme, Theme, observe_appearance};
pub use traits::{Disableable, Selectable};
