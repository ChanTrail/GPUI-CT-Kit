//! 按钮内部度量 / Button internal metrics
//!
//! 这些常量只描述按钮内部内容区的基准比例；控件高度仍由主题
//! `CONTROL_HEIGHT` 与尺寸档位推导，颜色不在这里出现。
//!
//! These constants only describe the baseline proportions inside the
//! button's content area. Control height is still derived from the
//! theme's `CONTROL_HEIGHT` and size step, and no colors appear here.

/// 按钮内图标尺寸（基准像素）。 / In-button icon size (base pixels).
pub(super) const ICON_SIZE: f32 = 14.0;
/// 图标与标签间距（基准像素）。 / Icon-label gap (base pixels).
pub(super) const ICON_GAP: f32 = 6.0;
/// 内容横向内缩（单侧，内部布局常量）。 / Horizontal content inset (one side, internal layout constant).
pub(super) const CONTENT_INSET_X: f32 = 8.0;
