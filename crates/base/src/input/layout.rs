//! 可编辑文本元素的布局缓存 / Layout cache for editable text elements
//!
//! 记录塑形输入与其产出的尺寸、文档布局：输入未变时复用缓存结果，
//! 输入变化时强制重新塑形，避免每帧重复计算文本布局。
//! Records the shaping inputs together with the size and document layout they
//! produce: unchanged inputs reuse the cached results, changed inputs force a
//! reshape, avoiding per-frame text-layout recomputation.
use crate::input::{ShapedText, TextLayoutOptions};
use gpui::{Bounds, Pixels, Point, SharedString, Size, TextStyle};
use std::sync::Arc;

/// 塑形出缓存布局的各项输入，以及它们产出的尺寸。
/// 任何输入发生变化都必须重新塑形文本，而不是复用缓存尺寸。
/// The inputs that shaped the cached layout, and the size they produced.
/// Any change to an input must reshape the text rather than reuse the cached size.
#[derive(Default, Clone, PartialEq)]
pub(super) struct EditableTextLayoutState {
    /// 文本的最近已知尺寸，在布局期间生成。 / The last known size of the text, as generated during layout.
    pub size: Option<Size<Pixels>>,
    /// 最近见到的 `storage` 版本（用于追踪布局时哪些行需要重新处理）
    /// The last seen version of `storage` (for tracking when lines need to be reprocessed during layout)
    pub last_seen_storage_version: u16,
    /// 本次布局使用的方向与对齐输入。 / Direction and alignment inputs used for this layout.
    pub options: TextLayoutOptions,
    /// 应用了有效颜色（占位符或内容颜色）的文本样式。
    /// The text style with the effective (placeholder or content) color applied.
    pub text_style: TextStyle,
    /// 源文本 / source text
    pub source: SharedString,
    /// 字号 / font size
    pub font_size: Pixels,
    /// 行高 / line height
    pub line_height: Pixels,
    /// 是否支持多行 / whether multiline is supported
    pub supports_multiline: bool,
    /// 是否接受输入 / whether input is accepted
    pub accepts_input: bool,
}

impl EditableTextLayoutState {
    /// 当 `next` 描述的塑形输入与本布局相同时，返回缓存尺寸。
    /// Returns the cached size when `next` describes the same shaping inputs as this layout.
    ///
    /// Params：
    /// - `next`（`&Self`）：待比较的下一组塑形输入 / next set of shaping inputs to compare
    pub fn reusable_size(&self, next: &Self) -> Option<Size<Pixels>> {
        // 解构是为了让新增输入项时必须在此处显式考虑它。
        // Destructure so that adding an input forces it to be considered here.
        let Self {
            size,
            last_seen_storage_version,
            options,
            text_style,
            source,
            font_size,
            line_height,
            supports_multiline,
            accepts_input,
        } = self;
        let unchanged = *last_seen_storage_version == next.last_seen_storage_version
            && *options == next.options
            && *text_style == next.text_style
            && *source == next.source
            && *font_size == next.font_size
            && *line_height == next.line_height
            && *supports_multiline == next.supports_multiline
            && *accepts_input == next.accepts_input;
        size.filter(|_| unchanged)
    }
}

/// 元素重新计算布局后的内部状态/结果。
/// Internal state/result after the element has recomputed layout.
#[derive(Default)]
pub(super) struct EditableTextLayoutResult {
    /// 元素是否支持多行文本 / Whether the element supports multiple lines of text
    pub supports_multiline: bool,
    /// 元素当前是否接受输入 / Whether the element is currently accepting inputs
    pub accepts_input: bool,
    /// 最近见到的元素滚动位置与尺寸 / The last seen scroll position and size of the element
    pub scroll_bounds: Bounds<Pixels>,
    /// 产出本次布局的输入快照 / snapshot of the inputs that produced this layout
    pub state: EditableTextLayoutState,
    /// 绘制器 `prepaint` 产出的文档布局。
    /// 缓存它以便 IME 的 `bounds_for_range` / `character_index_for_point` 无需重新塑形即可求值。
    /// The document layout produced by the painter's `prepaint`.
    /// Cached so IME `bounds_for_range` / `character_index_for_point` can evaluate without re-shaping.
    pub document: Option<Arc<ShapedText>>,
    /// 行高 / line height
    pub line_height: Pixels,
    /// 使对齐后的溢出内容保持在可滚动坐标空间内的平移量。
    /// Translation that keeps aligned overflow in the scrollable coordinate space.
    pub document_offset: Point<Pixels>,
    /// 滚动视图应移动到的下一位置。
    /// 由状态响应用户操作而设置。
    /// The next position the scroll view should move to.
    /// Set by the state in response to user actions.
    pub next_scroll_offset: Option<Point<Pixels>>,
}
