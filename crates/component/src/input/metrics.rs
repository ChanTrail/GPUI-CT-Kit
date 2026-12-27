//! 输入框呈现内部度量 / Input presentation internal metrics
//!
//! 本文件只存放输入框内容区的基准内边距；实际内边距会随控件高度
//! 按比例推导，并可被调用方的显式链式覆盖取代。
//!
//! This file only stores the baseline padding of the input content area.
//! Actual padding is derived proportionally from control height and can
//! be replaced by the caller's explicit fluent overrides.

/// 输入框水平内边距基准（标准控件高下的水平 padding，随高度按比例缩放）。
/// Base horizontal input padding (the horizontal padding at standard
/// control height, scaled proportionally with the height).
pub(crate) const INPUT_PADDING_X: f32 = 10.0;

/// 输入框垂直内边距基准（标准控件高下的垂直 padding）。单行输入框的垂直
/// 余量远小于水平余量（shadcn 语义 px-3 py-1）；若与水平同基准，小尺寸
/// 输入框的内容盒会被压到行高以下，glyph 上下被裁。 / Base vertical input
/// padding (the vertical padding at standard control height). Single-line
/// inputs need far less vertical than horizontal room (shadcn px-3 py-1);
/// sharing the horizontal baseline would squeeze the content box below the
/// line height on small inputs, clipping glyphs top and bottom.
pub(crate) const INPUT_PADDING_Y: f32 = 4.0;
