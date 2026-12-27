//! 分隔线内部度量 / Separator internal metrics
//!
//! hairline 语义是屏幕上最细的一条线，因此这里保留全库唯一允许
//! 裸物理像素表达的尺寸常量；它有意不随界面缩放。
//!
//! Hairline semantics mean the thinnest possible line on screen, so this
//! file keeps the one size constant in the library that is intentionally
//! expressed in raw physical pixels; it deliberately does not scale with
//! the UI.

/// 发丝线厚度（物理像素）。 / Hairline thickness in physical pixels.
pub(super) const HAIRLINE: f32 = 1.0;
