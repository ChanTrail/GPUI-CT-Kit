//! 可编辑文本移植层使用的兼容性文本布局原语。
//!
//! 这些类型镜像 gpui-ce 暴露给 `editable_text` 的小型公共表面，
//! 同时在上游 GPUI 的 `WrappedLine` 布局 API 之上实现它。该实现刻意保留在
//! 本 crate 中，而不是修改 GPUI 的文本系统。
//! Compatibility text-layout primitives for the editable text port.
//!
//! These types mirror the small public surface gpui-ce exposes to
//! `editable_text`, while implementing it on top of upstream GPUI's
//! `WrappedLine` layout API. The implementation intentionally lives in this
//! crate instead of changing GPUI's text system.

use gpui::{
    App, Bounds, Pixels, Point, SharedString, Size, TextAlign, TextRun, Window, WindowTextSystem,
    WrapAffinity, WrappedLine, point, px, size,
};
use smallvec::SmallVec;
use std::{cmp::Ordering, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

/// 把 UTF-8 字节偏移换算为 UTF-16 码元偏移。
/// Converts a UTF-8 byte offset into a UTF-16 code-unit offset.
///
/// Params：
/// - `text`（`&str`）：源文本 / source text
/// - `utf8_offset`（`usize`）：UTF-8 字节偏移 / UTF-8 byte offset
pub fn utf8_to_utf16_offset(text: &str, utf8_offset: usize) -> usize {
    text.char_indices()
        .take_while(|(offset, _)| *offset < utf8_offset)
        .map(|(_, character)| character.len_utf16())
        .sum()
}

/// 把 UTF-16 码元偏移换算为 UTF-8 字节偏移。
/// Converts a UTF-16 code-unit offset into a UTF-8 byte offset.
///
/// Params：
/// - `text`（`&str`）：源文本 / source text
/// - `utf16_offset`（`usize`）：UTF-16 码元偏移 / UTF-16 code-unit offset
pub fn utf16_to_utf8_offset(text: &str, utf16_offset: usize) -> usize {
    let mut consumed_utf16 = 0;
    for (utf8_offset, character) in text.char_indices() {
        if consumed_utf16 >= utf16_offset {
            return utf8_offset;
        }
        consumed_utf16 += character.len_utf16();
    }
    text.len()
}

/// UTF-8 文本范围包含性检查。
/// UTF-8 text range containment checks.
pub trait TextRangeExt {
    /// 返回 `range` 是否有序、在界内且落在字符边界上。
    /// Returns whether `range` is ordered, in bounds, and lies on character boundaries.
    ///
    /// Params：
    /// - `range`（`&Range<usize>`）：待检查的 UTF-8 字节范围 / UTF-8 byte range to check
    fn contains_range(&self, range: &Range<usize>) -> bool;
}

impl TextRangeExt for str {
    /// 检查字符串是否完整包含指定范围。 / Checks whether the string fully contains the range.
    fn contains_range(&self, range: &Range<usize>) -> bool {
        self.get(range.clone()).is_some()
    }
}

/// 视觉顺序中的方向，即屏幕上的左右方向，与文本方向无关。
/// A direction in visual order, which is left and right on screen, regardless of text direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisualDirection {
    /// 朝向屏幕左边缘。 / Toward the left edge of the screen.
    Left,
    /// 朝向屏幕右边缘。 / Toward the right edge of the screen.
    Right,
}

/// 语义文本移动的方向，例如方向键或 Home 键。
/// The direction of a semantic text movement, such as an arrow key or a Home key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextDirection {
    /// 向视觉左侧移动。 / Move toward the visual left.
    Left,
    /// 向视觉右侧移动。 / Move toward the visual right.
    Right,
    /// 移动到上方视觉行。 / Move to the visual row above.
    Up,
    /// 移动到下方视觉行。 / Move to the visual row below.
    Down,
    /// 移动到行或文档边界的起点。
    /// Move to the start of a line or document boundary.
    Start,
    /// 移动到行或文档边界的终点。
    /// Move to the end of a line or document boundary.
    End,
}

/// 语义文本移动停止时所用的单位。 / The unit that a semantic text movement stops at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextBoundary {
    /// 一个用户可感知的字素簇。 / One user-perceived grapheme cluster.
    Cluster,
    /// 一个词边界。 / A word boundary.
    Word,
    /// 由换行（包括软回绕）产生的一个视觉行。
    /// One visual row produced by line breaking, including soft wrapping.
    VisualLine,
    /// 由硬换行分隔的一行。 / A line delimited by a hard break.
    HardLine,
    /// 完整文本文档。 / The complete text document.
    Document,
}

/// 由方向和单位描述的光标移动。
/// A caret movement described by a direction and a unit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextMovement {
    /// 要移动的方向。 / The direction in which to move.
    pub direction: TextDirection,
    /// 停止时所在的边界。 / The boundary at which to stop.
    pub boundary: TextBoundary,
}

impl TextDirection {
    /// 返回沿此方向移动并在 `boundary` 处停止的 [`TextMovement`]。
    /// Returns a [`TextMovement`] in this direction that stops at `boundary`.
    ///
    /// Params：
    /// - `boundary`（`TextBoundary`）：移动停止的边界 / boundary at which movement stops
    pub const fn with_boundary(self, boundary: TextBoundary) -> TextMovement {
        TextMovement {
            direction: self,
            boundary,
        }
    }
}

/// 在某一位置双击或三击所选中的单位。
/// The unit selected by a double or triple click at a point.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextSelectionKind {
    /// 该位置下的词。 / The word under the point.
    Word,
    /// 该位置下的软回绕视觉行。 / The soft-wrapped visual row under the point.
    VisualLine,
    /// 该位置下位于硬换行之间的行。 / The line between hard breaks under the point.
    HardLine,
}

/// 确定共享文本边界处的光标归哪个逻辑相邻字素所有。
/// Determines which logical neighbor owns a caret at a shared text boundary.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum CaretAffinity {
    /// 光标附着到逻辑上后随的字素簇。 / The caret attaches to the logically following cluster.
    #[default]
    Downstream,
    /// 光标附着到逻辑上前导的字素簇。 / The caret attaches to the logically preceding cluster.
    Upstream,
}

/// 判断字符是否为硬换行符；这些换行符会让插入文本的光标采用下游亲和性。
/// Returns whether a character is a hard line break that places an inserted-text caret downstream.
///
/// Params：
/// - `character`（`char`）：待判断字符 / character to test
fn is_hard_line_break(character: char) -> bool {
    matches!(
        character,
        '\n' | '\r' | '\u{001c}' | '\u{001d}' | '\u{001e}' | '\u{0085}' | '\u{2028}' | '\u{2029}'
    )
}

impl From<&str> for CaretAffinity {
    /// 根据文本末尾推断插入光标的亲和性。 / Infers the insertion caret affinity from the end of the text.
    fn from(text: &str) -> Self {
        let Some(last_character) = text.chars().next_back() else {
            return Self::Downstream;
        };
        if is_hard_line_break(last_character) {
            Self::Downstream
        } else {
            Self::Upstream
        }
    }
}

/// 字符之间的位置，用 UTF-8 字节索引及其附着的一侧表示。
/// A position between characters, given as a UTF-8 byte index plus the side it attaches to.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct CaretPosition {
    /// 逻辑 UTF-8 字节索引。 / The logical UTF-8 byte index.
    pub index: usize,
    /// 拥有该位置的逻辑相邻字素。 / The logical neighbor that owns this position.
    pub affinity: CaretAffinity,
}

impl From<(usize, CaretAffinity)> for CaretPosition {
    /// 从字节索引与亲和性构造光标位置。 / Creates a caret position from a byte index and an affinity.
    fn from((index, affinity): (usize, CaretAffinity)) -> Self {
        Self { index, affinity }
    }
}

impl CaretPosition {
    /// 创建附着到下一个逻辑字素簇的光标。
    /// Creates a caret attached to the next logical cluster.
    ///
    /// Params：
    /// - `index`（`usize`）：逻辑 UTF-8 字节索引 / logical UTF-8 byte index
    pub const fn attached_to_next_cluster(index: usize) -> Self {
        Self {
            index,
            affinity: CaretAffinity::Downstream,
        }
    }

    /// 创建附着到上一个逻辑字素簇的光标。
    /// Creates a caret attached to the previous logical cluster.
    ///
    /// Params：
    /// - `index`（`usize`）：逻辑 UTF-8 字节索引 / logical UTF-8 byte index
    pub const fn attached_to_previous_cluster(index: usize) -> Self {
        Self {
            index,
            affinity: CaretAffinity::Upstream,
        }
    }
}

/// 带有锚点和光标的文本选区，二者各自具有亲和性。
/// A text selection with an anchor and a caret, each with its own affinity.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CaretSelection {
    /// 选区的固定位置，可能是其逻辑起点或终点。
    /// The fixed position of the selection, which may be its logical start or end.
    pub anchor: CaretPosition,
    /// 选区的活动位置。 / The active position of the selection.
    pub caret: CaretPosition,
}

impl From<usize> for CaretSelection {
    /// 从字节索引创建折叠选区。 / Creates a collapsed selection from a byte index.
    fn from(index: usize) -> Self {
        CaretPosition::attached_to_next_cluster(index).into()
    }
}

impl From<CaretPosition> for CaretSelection {
    /// 从光标位置创建折叠选区。 / Creates a collapsed selection from a caret position.
    fn from(caret: CaretPosition) -> Self {
        Self {
            anchor: caret,
            caret,
        }
    }
}

impl From<Range<usize>> for CaretSelection {
    /// 创建光标位于 `range.start`、锚点位于 `range.end` 的选区。
    /// Creates a selection whose caret is at `range.start` and whose anchor is at `range.end`.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：用于创建选区的 UTF-8 字节范围 / UTF-8 byte range used to create the selection
    fn from(range: Range<usize>) -> Self {
        Self {
            anchor: CaretPosition::attached_to_next_cluster(range.end),
            caret: CaretPosition::attached_to_next_cluster(range.start),
        }
    }
}

impl CaretSelection {
    /// 返回锚点与光标是否具有相同的字节索引。
    /// Returns whether the anchor and the caret have the same byte index.
    pub fn is_empty(&self) -> bool {
        self.anchor.index == self.caret.index
    }

    /// 比较光标的字节索引与锚点的字节索引。
    /// Compares the caret's byte index with the anchor's.
    pub fn endpoint_ordering(self) -> Ordering {
        self.caret.index.cmp(&self.anchor.index)
    }

    /// 返回所选 UTF-8 字节范围，较小索引在前。
    /// Returns the selected UTF-8 byte range, with the smaller index first.
    pub fn byte_range(self) -> Range<usize> {
        self.anchor.index.min(self.caret.index)..self.anchor.index.max(self.caret.index)
    }

    /// 将选区两个端点都限制到 `max_idx`，同时保留各自的亲和性。
    /// Limits both selection endpoints to `max_idx` while preserving their affinities.
    ///
    /// Params：
    /// - `max_idx`（`usize`）：允许的最大字节索引 / maximum allowed byte index
    pub fn min(mut self, max_idx: usize) -> Self {
        self.caret.index = self.caret.index.min(max_idx);
        self.anchor.index = self.anchor.index.min(max_idx);
        self
    }

    /// 在保留锚点的情况下移动活动端。
    /// Moves the active end while preserving the anchor.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：新的活动端光标位置 / new active caret position
    pub fn with_caret(self, caret: CaretPosition) -> Self {
        Self {
            anchor: self.anchor,
            caret,
        }
    }
}

/// 光标移动的目标位置，以及垂直移动之间要保持的列。
/// The destination of a caret movement, and the column to keep across vertical moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CaretMovement<T = CaretPosition> {
    /// 请求目标处的值。 / The value at the requested destination.
    pub result: T,
    /// 在连续垂直移动之间保持的水平 x 坐标。
    /// The horizontal position to keep across consecutive vertical movements.
    pub vertical_navigation_x: Option<Pixels>,
}

/// 移动选区的结果。 / The result of moving a selection.
pub type CaretSelectionMovement = CaretMovement<CaretSelection>;

impl CaretMovement<CaretSelection> {
    /// 把光标移动到 `caret`；当 `extend` 为 true 时，改为将选区扩展到该位置。
    /// Moves the caret to `caret`, or extends the selection to it when `extend` is true.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：目标光标位置 / target caret position
    /// - `extend`（`bool`）：是否扩展选区 / whether to extend the selection
    pub fn move_or_select_to(self, caret: CaretPosition, extend: bool) -> Self {
        let result = if extend {
            self.result.with_caret(caret)
        } else {
            caret.into()
        };
        Self {
            result,
            vertical_navigation_x: None,
        }
    }
}

/// 控制元素建立的 Unicode 双向作用域。
/// Controls the Unicode bidirectional scope established by an element.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum UnicodeBidi {
    /// 应用普通双向处理，不建立额外作用域。
    /// Apply ordinary bidirectional processing without another scope.
    #[default]
    Normal,
    /// 建立方向嵌入。 / Establish a directional embedding.
    Embed,
    /// 将元素的内联内容与周围内容隔离。
    /// Isolate the element's inline content from surrounding content.
    Isolate,
    /// 用元素方向覆盖内联内容的排序。
    /// Override the ordering of inline content with the element direction.
    BidiOverride,
    /// 隔离内容并覆盖其排序。 / Isolate the content and override its ordering.
    IsolateOverride,
    /// 根据每个段落自身的内容确定其方向。
    /// Determine each paragraph's direction from its own content.
    Plaintext,
}

/// 提供给文本后端的段落基准方向策略。
/// The paragraph base-direction policy supplied to a text backend.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ParagraphDirection {
    /// 根据源文本确定段落方向。 / Determine paragraph direction from its source text.
    #[default]
    Auto,
    /// 使用显式的从左到右段落基准方向。
    /// Use an explicit left-to-right paragraph base direction.
    LeftToRight,
    /// 使用显式的从右到左段落基准方向。
    /// Use an explicit right-to-left paragraph base direction.
    RightToLeft,
}

/// 完整文本文档的方向、回绕与对齐选项。
/// Direction, wrapping, and alignment options for a complete text document.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextLayoutOptions {
    /// 可选的软回绕宽度。 / Optional soft-wrap width.
    pub wrap_width: Option<Pixels>,
    /// 软回绕的行数预算。 / Soft-wrap line budget.
    pub line_clamp: Option<usize>,
    /// 独立于回绕、用于水平对齐的宽度。
    /// Width used for horizontal alignment, independently of wrapping.
    pub alignment_width: Option<Pixels>,
    /// 水平文本对齐方式。 / Horizontal text alignment.
    pub text_align: TextAlign,
    /// 段落基准方向策略。 / Paragraph base-direction policy.
    pub direction: ParagraphDirection,
    /// 应用于完整文档的双向行为。
    /// Bidirectional behavior applied to the complete document.
    pub unicode_bidi: UnicodeBidi,
}

/// 返回 `index` 之前最近的字素边界。 / Returns the nearest grapheme boundary before `index`.
fn previous_grapheme_boundary(text: &str, index: usize) -> usize {
    if index == 0 {
        return 0;
    }
    text[..index.min(text.len())]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(index, _)| index)
}

/// 返回 `index` 之后最近的字素边界。 / Returns the nearest grapheme boundary after `index`.
fn next_grapheme_boundary(text: &str, index: usize) -> usize {
    if index >= text.len() {
        return text.len();
    }
    let mut indices = text[index..].grapheme_indices(true);
    indices
        .nth(1)
        .map_or(text.len(), |(offset, _)| index + offset)
}

/// 返回 `index` 之前最近的词边界。 / Returns the nearest word boundary before `index`.
fn previous_word_boundary(text: &str, index: usize) -> usize {
    text[..index.min(text.len())]
        .unicode_word_indices()
        .next_back()
        .map_or(0, |(index, _)| index)
}

/// 返回 `index` 之后最近的词边界。 / Returns the nearest word boundary after `index`.
fn next_word_boundary(text: &str, index: usize) -> usize {
    if index >= text.len() {
        return text.len();
    }
    text[index..]
        .unicode_word_indices()
        .next()
        .map_or(text.len(), |(offset, word)| index + offset + word.len())
}

/// 返回包含 `index` 的硬行起点。 / Returns the start of the hard line containing `index`.
fn hard_line_start(text: &str, index: usize) -> usize {
    text[..index.min(text.len())]
        .rfind('\n')
        .map_or(0, |newline| newline + 1)
}

/// 返回包含 `index` 的硬行终点。 / Returns the end of the hard line containing `index`.
fn hard_line_end(text: &str, index: usize) -> usize {
    text[index.min(text.len())..]
        .find('\n')
        .map_or(text.len(), |offset| index + offset)
}

/// 返回覆盖 `position` 的词范围。 / Returns the word range covering `position`.
fn word_range_at(text: &str, position: usize) -> Range<usize> {
    let offset = position.min(text.len());
    for (index, word) in text.unicode_word_indices() {
        let end = index + word.len();
        if offset >= index && offset <= end {
            return index..end;
        }
    }
    offset..offset
}

/// 可编辑文本兼容层使用的多行成形文本。
/// Multi-line shaped text used by the editable-text compatibility layer.
///
/// 包装器拥有上游 GPUI 的回绕行（`WrappedLine`），并暴露移植后的编辑器状态所期望的、
/// 可感知亲和性的坐标与移动 API。
/// The wrapper owns upstream GPUI `WrappedLine`s and exposes the affinity-aware
/// coordinate and movement API that the ported editor state expects.
#[derive(Debug)]
pub struct ShapedText {
    /// 已成形的文本。 / The text that was shaped.
    pub text: SharedString,
    /// 上游 GPUI 回绕行。 / Upstream GPUI wrapped lines.
    lines: SmallVec<[WrappedLine; 1]>,
    /// 各回绕行在文档中的 UTF-8 起始字节索引。 / UTF-8 starting byte index of each wrapped line in the document.
    line_starts: SmallVec<[usize; 4]>,
    /// 布局使用的标称行高。 / Nominal line height used by the layout.
    line_height: Pixels,
}

impl ShapedText {
    /// 用上游 GPUI 对 `text` 成形，并把结果包装进兼容 API。
    /// Shapes `text` with upstream GPUI and wraps the result in the compatibility API.
    ///
    /// Params：
    /// - `text`（`SharedString`）：要成形的文本 / text to shape
    /// - `font_size`（`Pixels`）：基础字号 / base font size
    /// - `runs`（`&[TextRun]`）：文本样式运行段 / text style runs
    /// - `options`（`TextLayoutOptions`）：方向、回绕与对齐选项 / direction, wrapping, and alignment options
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    /// - `window`（`&mut Window`）：提供文本系统的窗口 / window providing the text system
    pub(crate) fn shape(
        text: SharedString,
        font_size: Pixels,
        runs: &[TextRun],
        options: TextLayoutOptions,
        line_height: Pixels,
        window: &mut Window,
    ) -> Option<Self> {
        Self::shape_with_text_system(
            text,
            font_size,
            runs,
            options,
            line_height,
            window.text_system(),
        )
    }

    /// 用显式的窗口文本系统对 `text` 成形。
    /// Shapes `text` with an explicit window text system.
    ///
    /// Params：
    /// - `text`（`SharedString`）：要成形的文本 / text to shape
    /// - `font_size`（`Pixels`）：基础字号 / base font size
    /// - `runs`（`&[TextRun]`）：文本样式运行段 / text style runs
    /// - `options`（`TextLayoutOptions`）：方向、回绕与对齐选项 / direction, wrapping, and alignment options
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    /// - `text_system`（`&WindowTextSystem`）：用于成形的窗口文本系统 / window text system used for shaping
    pub(crate) fn shape_with_text_system(
        text: SharedString,
        font_size: Pixels,
        runs: &[TextRun],
        options: TextLayoutOptions,
        line_height: Pixels,
        text_system: &WindowTextSystem,
    ) -> Option<Self> {
        let lines = text_system
            .shape_text(
                text.clone(),
                font_size,
                runs,
                options.wrap_width,
                options.line_clamp,
            )
            .ok()?;

        let mut line_starts = SmallVec::new();
        line_starts.push(0);
        for (index, byte) in text.as_bytes().iter().enumerate() {
            if *byte == b'\n' && line_starts.len() < lines.len() {
                line_starts.push(index + 1);
            }
        }

        Some(Self {
            text,
            lines,
            line_starts,
            line_height,
        })
    }

    /// 返回文本的 UTF-8 字节长度。
    /// Returns the length of the text in UTF-8 bytes.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// 返回最宽一行的宽度；存在回绕宽度时以其为上限。
    /// Returns the width of the widest line, capped at the wrap width when present.
    pub fn width(&self) -> Pixels {
        self.lines
            .iter()
            .map(|line| line.width())
            .fold(Pixels::ZERO, Pixels::max)
    }

    /// 返回整个布局的尺寸，其中每个视觉行的高度均为 `line_height`。
    /// Returns the size of the whole layout, with each visual row `line_height` tall.
    ///
    /// Params：
    /// - `line_height`（`Pixels`）：每个视觉行的高度 / height of each visual row
    pub fn size(&self, line_height: Pixels) -> Size<Pixels> {
        let mut size: Size<Pixels> = Size::default();
        for line in &self.lines {
            let line_size = line.size(line_height);
            size.width = size.width.max(line_size.width);
            size.height += line_size.height;
        }
        size
    }

    /// 返回此布局中的视觉行数量。
    /// Returns the number of visual rows in this layout.
    pub fn line_count(&self) -> usize {
        self.lines.iter().map(|line| line.row_count()).sum()
    }

    /// 返回从基线向上到最高字形的距离。
    /// Returns the distance from the baseline up to the tallest glyphs.
    pub fn ascent(&self) -> Pixels {
        self.lines
            .first()
            .map_or(Pixels::ZERO, |line| line.ascent())
    }

    /// 返回从基线向下到最低字形的距离。
    /// Returns the distance from the baseline down to the lowest glyphs.
    pub fn descent(&self) -> Pixels {
        self.lines
            .first()
            .map_or(Pixels::ZERO, |line| line.descent())
    }

    /// 返回文本成形时使用的基础字号。
    /// Returns the base font size that the text was shaped at.
    pub fn font_size(&self) -> Pixels {
        self.lines
            .first()
            .map_or(Pixels::ZERO, |line| line.font_size())
    }

    /// 计算指定行号顶部的 y 坐标。 / Computes the y coordinate of the top of a line index.
    fn line_y(&self, line_index: usize, line_height: Pixels) -> Pixels {
        (0..line_index).fold(Pixels::ZERO, |y, index| {
            y + self.lines[index].size(line_height).height
        })
    }

    /// 解析光标所属的回绕行号。 / Resolves the wrapped-line index containing a caret.
    fn line_index_for_caret(&self, caret: CaretPosition) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let index = caret.index.min(self.text.len());
        let mut line_index = self
            .line_starts
            .partition_point(|start| *start <= index)
            .saturating_sub(1);
        if line_index > 0
            && self.line_starts.get(line_index) == Some(&index)
            && caret.affinity == CaretAffinity::Upstream
        {
            line_index -= 1;
        }
        line_index.min(self.lines.len() - 1)
    }

    /// 返回 UTF-8 字节索引对应光标的左上角。
    /// Returns the top-left corner of the caret for a UTF-8 byte index.
    ///
    /// Params：
    /// - `byte_index`（`usize`）：逻辑 UTF-8 字节索引 / logical UTF-8 byte index
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    pub fn visual_position_for_byte_index(
        &self,
        byte_index: usize,
        line_height: Pixels,
    ) -> Option<Point<Pixels>> {
        self.visual_position_for_caret(
            CaretPosition::attached_to_next_cluster(byte_index),
            line_height,
        )
    }

    /// 返回 `caret` 对应光标的左上角。
    /// Returns the top-left corner of the caret for `caret`.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：要定位的光标位置 / caret position to locate
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    pub fn visual_position_for_caret(
        &self,
        caret: CaretPosition,
        line_height: Pixels,
    ) -> Option<Point<Pixels>> {
        if self.lines.is_empty() || caret.index > self.text.len() {
            return None;
        }
        let line_index = self.line_index_for_caret(caret);
        let line = self.lines.get(line_index)?;
        let line_start = self.line_starts[line_index];
        let local_index = caret.index.saturating_sub(line_start).min(line.len());
        let affinity = match caret.affinity {
            CaretAffinity::Upstream => WrapAffinity::Upstream,
            CaretAffinity::Downstream => WrapAffinity::Downstream,
        };
        let y = self.line_y(line_index, line_height);
        line.placed(line_height, TextAlign::Left, line.width())
            .position_for_index(local_index, affinity)
            .map(|position| position + point(Pixels::ZERO, y))
    }

    /// 按 y 坐标查找行号，越界时返回最近端点。
    /// Finds the line index for a y coordinate, returning the nearest endpoint when out of bounds.
    fn line_index_for_y(&self, y: Pixels, line_height: Pixels) -> Result<usize, usize> {
        if self.lines.is_empty() || y < Pixels::ZERO {
            return Err(0);
        }
        let mut top = Pixels::ZERO;
        for (index, line) in self.lines.iter().enumerate() {
            let bottom = top + line.size(line_height).height;
            if y < bottom {
                return Ok(index);
            }
            top = bottom;
        }
        Err(self.lines.len() - 1)
    }

    /// 返回布局坐标中某一点最接近的后端原生光标。
    /// Returns the closest backend-native caret for a point in layout coordinates.
    ///
    /// Params：
    /// - `pixel_point`（`Point<Pixels>`）：布局坐标中的点 / point in layout coordinates
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    pub fn closest_caret_for_pixel_point(
        &self,
        pixel_point: Point<Pixels>,
        line_height: Pixels,
    ) -> Result<CaretPosition, CaretPosition> {
        if self.text.is_empty() {
            let caret = CaretPosition::default();
            return Ok(caret);
        }

        let line_index_result = self.line_index_for_y(pixel_point.y, line_height);
        let outside = line_index_result.is_err();
        let line_index = line_index_result.unwrap_or_else(|index| index);
        let Some(line) = self.lines.get(line_index) else {
            return Err(CaretPosition::attached_to_previous_cluster(self.text.len()));
        };
        let line_start = self.line_starts[line_index];
        let local_point = point(
            pixel_point.x,
            pixel_point.y - self.line_y(line_index, line_height),
        );
        let local_index = line
            .closest_index_for_position(local_point, line_height)
            .unwrap_or_else(|index| index)
            .min(line.len());
        let index = (line_start + local_index).min(self.text.len());
        let affinity = if index > 0 && (local_index == line.len() || index == self.text.len()) {
            CaretAffinity::Upstream
        } else {
            CaretAffinity::Downstream
        };
        let caret = CaretPosition { index, affinity };
        if outside { Err(caret) } else { Ok(caret) }
    }

    /// 布局坐标中某一点对应的 UTF-8 字节索引。
    /// The UTF-8 byte index for a point in layout coordinates.
    ///
    /// Params：
    /// - `pixel_point`（`Point<Pixels>`）：布局坐标中的点 / point in layout coordinates
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    pub fn byte_index_for_pixel_point(
        &self,
        pixel_point: Point<Pixels>,
        line_height: Pixels,
    ) -> Result<usize, usize> {
        self.closest_caret_for_pixel_point(pixel_point, line_height)
            .map(|caret| caret.index)
            .map_err(|caret| caret.index)
    }

    /// 返回最接近某一点的字素簇边界的 UTF-8 字节索引。
    /// Returns the UTF-8 byte index of the cluster boundary closest to a point.
    ///
    /// Params：
    /// - `pixel_point`（`Point<Pixels>`）：布局坐标中的点 / point in layout coordinates
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    pub fn closest_byte_index_for_pixel_point(
        &self,
        pixel_point: Point<Pixels>,
        line_height: Pixels,
    ) -> Result<usize, usize> {
        self.byte_index_for_pixel_point(pixel_point, line_height)
    }

    /// 把光标移动到有效的字素边界上，并尽可能保留其亲和性。
    /// Moves a caret onto a valid grapheme boundary, keeping its affinity when it can.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：要规范化的光标位置 / caret position to normalize
    pub fn normalized_caret(&self, caret: CaretPosition) -> CaretPosition {
        let index = caret.index.min(self.text.len());
        if self.text.is_char_boundary(index) {
            return CaretPosition {
                index,
                affinity: caret.affinity,
            };
        }
        CaretPosition {
            index: next_grapheme_boundary(&self.text, index.saturating_sub(1)),
            affinity: caret.affinity,
        }
    }

    /// 返回逻辑顺序中 `caret` 之前的字素簇字节范围。
    /// Returns the byte range of the cluster before `caret` in logical order.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：作为参照的光标位置 / caret position used as the reference
    pub fn logical_cluster_before(&self, caret: CaretPosition) -> Option<Range<usize>> {
        let end = caret.index.min(self.text.len());
        if end == 0 {
            return None;
        }
        let start = previous_grapheme_boundary(&self.text, end);
        (start < end).then_some(start..end)
    }

    /// 返回逻辑顺序中 `caret` 之后的字素簇字节范围。
    /// Returns the byte range of the cluster after `caret` in logical order.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：作为参照的光标位置 / caret position used as the reference
    pub fn logical_cluster_after(&self, caret: CaretPosition) -> Option<Range<usize>> {
        let start = caret.index.min(self.text.len());
        if start >= self.text.len() {
            return None;
        }
        let end = next_grapheme_boundary(&self.text, start);
        (start < end).then_some(start..end)
    }

    /// 收集屏幕上可导航的光标停靠点。 / Collects the navigable caret stops on screen.
    fn visual_caret_stops(&self) -> Vec<(Pixels, Pixels, CaretPosition)> {
        let mut boundaries: Vec<usize> = self
            .text
            .grapheme_indices(true)
            .map(|(index, _)| index)
            .collect();
        if boundaries.last() != Some(&self.text.len()) {
            boundaries.push(self.text.len());
        }

        let mut stops = Vec::new();
        for index in boundaries {
            // 内部字节边界只有一个视觉位置，因此在那里保留单一规范亲和性。
            // 在软/硬行边界，两种亲和性可能对应不同位置，二者都必须保持可达。
            // 文档末尾优先使用上游亲和性，这样水平移动不会在末尾之后凭空制造光标。
            // Interior byte boundaries have one visual position, so keep a single canonical
            // affinity there. At soft or hard line boundaries the two affinities can have
            // different positions and both must remain reachable. The document end prefers
            // upstream so horizontal movement does not manufacture a caret past the end.
            let affinities = if index == self.text.len() {
                [CaretAffinity::Upstream, CaretAffinity::Downstream]
            } else {
                [CaretAffinity::Downstream, CaretAffinity::Upstream]
            };
            for affinity in affinities {
                let caret = CaretPosition { index, affinity };
                if let Some(position) = self.visual_position_for_caret(caret, self.line_height)
                    && !stops
                        .iter()
                        .any(|(y, x, existing): &(Pixels, Pixels, CaretPosition)| {
                            *y == position.y && *x == position.x && existing.index == index
                        })
                {
                    stops.push((position.y, position.x, caret));
                }
            }
        }
        stops.sort_by(|(ay, ax, a), (by, bx, b)| (ay, ax, a.index).cmp(&(by, bx, b.index)));
        stops
    }

    /// 返回屏幕上位于 `caret` 左侧或右侧的下一个光标停靠点。
    /// Returns the next caret stop to the left or right of `caret` on screen.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：当前光标位置 / current caret position
    /// - `direction`（`VisualDirection`）：屏幕上的移动方向 / movement direction on screen
    pub fn adjacent_visual_caret(
        &self,
        caret: CaretPosition,
        direction: VisualDirection,
    ) -> Option<CaretPosition> {
        let stops = self.visual_caret_stops();
        let position = stops
            .iter()
            .position(|(_, _, stop)| *stop == caret)
            .or_else(|| {
                stops
                    .iter()
                    .position(|(_, _, stop)| stop.index == caret.index)
            })?;
        let next = match direction {
            VisualDirection::Left => position.checked_sub(1),
            VisualDirection::Right => (position + 1 < stops.len()).then_some(position + 1),
        }?;
        stops.get(next).map(|(_, _, caret)| *caret)
    }

    /// 返回执行 `movement` 后光标落到的位置，但不改变任何状态。
    /// Returns where the caret lands after `movement`, without changing any state.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：当前光标位置 / current caret position
    /// - `movement`（`TextMovement`）：要执行的语义移动 / semantic movement to perform
    /// - `vertical_navigation_x`（`Option<Pixels>`）：连续垂直移动保持的 x 坐标 / x coordinate retained across vertical movement
    pub fn caret_movement(
        &self,
        caret: CaretPosition,
        movement: TextMovement,
        vertical_navigation_x: Option<Pixels>,
    ) -> CaretMovement {
        use TextBoundary::*;
        use TextDirection::*;

        let horizontal_result = |index, affinity| CaretMovement {
            result: CaretPosition { index, affinity },
            vertical_navigation_x: None,
        };

        match (movement.direction, movement.boundary) {
            (Start, Document) => horizontal_result(0, CaretAffinity::Downstream),
            (End, Document) => horizontal_result(self.text.len(), CaretAffinity::Upstream),
            (Start, HardLine) => horizontal_result(
                hard_line_start(&self.text, caret.index),
                CaretAffinity::Downstream,
            ),
            (End, HardLine) => horizontal_result(
                hard_line_end(&self.text, caret.index),
                CaretAffinity::Upstream,
            ),
            (Left, Cluster) => {
                let result = self
                    .adjacent_visual_caret(caret, VisualDirection::Left)
                    .unwrap_or(caret);
                CaretMovement {
                    result,
                    vertical_navigation_x: None,
                }
            }
            (Right, Cluster) => {
                let result = self
                    .adjacent_visual_caret(caret, VisualDirection::Right)
                    .unwrap_or(caret);
                CaretMovement {
                    result,
                    vertical_navigation_x: None,
                }
            }
            (Left, Word) => horizontal_result(
                previous_word_boundary(&self.text, caret.index),
                CaretAffinity::Downstream,
            ),
            (Right, Word) => horizontal_result(
                next_word_boundary(&self.text, caret.index),
                CaretAffinity::Upstream,
            ),
            (Start, VisualLine) | (End, VisualLine) => {
                let Some(position) = self.visual_position_for_caret(caret, self.line_height) else {
                    return CaretMovement {
                        result: caret,
                        vertical_navigation_x: None,
                    };
                };
                let x = if movement.direction == Start {
                    px(-1.)
                } else {
                    self.width() + px(1.)
                };
                let result = self
                    .closest_caret_for_pixel_point(
                        point(x, position.y + self.line_height / 2.),
                        self.line_height,
                    )
                    .unwrap_or_else(|caret| caret);
                CaretMovement {
                    result,
                    vertical_navigation_x: None,
                }
            }
            (Up, VisualLine) | (Down, VisualLine) => {
                let Some(position) = self.visual_position_for_caret(caret, self.line_height) else {
                    return CaretMovement {
                        result: caret,
                        vertical_navigation_x: vertical_navigation_x.or(Some(Pixels::ZERO)),
                    };
                };
                let x = vertical_navigation_x.unwrap_or(position.x);
                let total_height = self.size(self.line_height).height;
                let target_y = if movement.direction == Up {
                    position.y - self.line_height / 2.
                } else {
                    position.y + self.line_height * 1.5
                };
                let result = if target_y < Pixels::ZERO {
                    CaretPosition::attached_to_next_cluster(0)
                } else if target_y >= total_height {
                    CaretPosition::attached_to_previous_cluster(self.text.len())
                } else {
                    self.closest_caret_for_pixel_point(point(x, target_y), self.line_height)
                        .unwrap_or_else(|caret| caret)
                };
                CaretMovement {
                    result,
                    vertical_navigation_x: Some(x),
                }
            }
            // 不支持的组合视为无移动，而不是猜测行为。
            // Unsupported combinations are treated as no movement rather than guessing.
            _ => CaretMovement {
                result: caret,
                vertical_navigation_x,
            },
        }
    }

    /// 使用视觉顺序返回执行 `movement` 后选区落到的位置。
    /// Returns where a selection lands after `movement`, using visual order.
    ///
    /// Params：
    /// - `selection`（`CaretSelection`）：当前选区 / current selection
    /// - `movement`（`TextMovement`）：要执行的语义移动 / semantic movement to perform
    /// - `extend`（`bool`）：是否扩展选区 / whether to extend the selection
    /// - `vertical_navigation_x`（`Option<Pixels>`）：连续垂直移动保持的 x 坐标 / x coordinate retained across vertical movement
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    pub fn selection_movement(
        &self,
        selection: CaretSelection,
        movement: TextMovement,
        extend: bool,
        vertical_navigation_x: Option<Pixels>,
        line_height: Pixels,
    ) -> CaretSelectionMovement {
        let forward = movement.direction == TextDirection::Right;
        let horizontal = matches!(
            movement.direction,
            TextDirection::Left | TextDirection::Right
        ) && matches!(
            movement.boundary,
            TextBoundary::Cluster | TextBoundary::Word
        );

        if !extend && !selection.is_empty() && horizontal {
            let caret_visual_position =
                self.visual_position_for_caret(selection.caret, line_height);
            let anchor_visual_position =
                self.visual_position_for_caret(selection.anchor, line_height);
            let (visual_start, visual_end) = caret_visual_position
                .zip(anchor_visual_position)
                .map(|(caret_visual_position, anchor_visual_position)| {
                    if (caret_visual_position.y, caret_visual_position.x)
                        <= (anchor_visual_position.y, anchor_visual_position.x)
                    {
                        (selection.caret, selection.anchor)
                    } else {
                        (selection.anchor, selection.caret)
                    }
                })
                .unwrap_or_else(|| {
                    if selection.caret.index <= selection.anchor.index {
                        (selection.caret, selection.anchor)
                    } else {
                        (selection.anchor, selection.caret)
                    }
                });

            let caret = if forward { visual_end } else { visual_start };
            return CaretSelectionMovement {
                result: caret.into(),
                vertical_navigation_x: None,
            };
        }

        let CaretMovement {
            result: caret,
            vertical_navigation_x,
        } = self.caret_movement(selection.caret, movement, vertical_navigation_x);

        CaretSelectionMovement {
            result: if extend {
                selection.with_caret(caret)
            } else {
                caret.into()
            },
            vertical_navigation_x,
        }
    }

    /// 选中布局坐标中某一点处的词或行。
    /// Selects the word or line at a point in layout coordinates.
    ///
    /// Params：
    /// - `pixel_point`（`Point<Pixels>`）：布局坐标中的点 / point in layout coordinates
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    /// - `kind`（`TextSelectionKind`）：要选择的文本单位 / text unit to select
    pub fn selection_from_pixel_point(
        &self,
        pixel_point: Point<Pixels>,
        line_height: Pixels,
        kind: TextSelectionKind,
    ) -> Range<usize> {
        let caret = self
            .closest_caret_for_pixel_point(pixel_point, line_height)
            .unwrap_or_else(|caret| caret);
        match kind {
            TextSelectionKind::Word => word_range_at(&self.text, caret.index),
            TextSelectionKind::HardLine => {
                hard_line_start(&self.text, caret.index)..hard_line_end(&self.text, caret.index)
            }
            TextSelectionKind::VisualLine => {
                let start = self
                    .caret_movement(
                        caret,
                        TextDirection::Start.with_boundary(TextBoundary::VisualLine),
                        None,
                    )
                    .result
                    .index;
                let end = self
                    .caret_movement(
                        caret,
                        TextDirection::End.with_boundary(TextBoundary::VisualLine),
                        None,
                    )
                    .result
                    .index;
                start.min(end)..start.max(end)
            }
        }
    }

    /// 计算一条回绕行内各视觉行的本地字节范围。
    /// Computes the local byte ranges of the visual rows within one wrapped line.
    fn visual_row_ranges(&self, line_index: usize) -> SmallVec<[(usize, usize); 4]> {
        let mut ranges = SmallVec::new();
        let Some(line) = self.lines.get(line_index) else {
            return ranges;
        };
        let row_count = line.row_count();
        if row_count == 0 {
            return ranges;
        }
        if row_count == 1 {
            ranges.push((0, line.len()));
            return ranges;
        }

        let row_starts: SmallVec<[usize; 4]> = line
            .rows()
            .enumerate()
            .map(|(row_index, row)| {
                if row_index == 0 {
                    0
                } else {
                    row.runs()
                        .flat_map(|(_, glyphs)| glyphs.iter().map(|glyph| glyph.index))
                        .min()
                        .unwrap_or(line.len())
                }
            })
            .collect();
        for (row_index, start) in row_starts.iter().copied().enumerate() {
            let end = row_starts.get(row_index + 1).copied().unwrap_or(line.len());
            ranges.push((start, end));
        }
        ranges
    }

    /// 返回按视觉顺序覆盖所选文本的包围盒矩形。
    /// Returns rectangles covering the selected text in visual order.
    ///
    /// Params：
    /// - `byte_range`（`Range<usize>`）：要覆盖的 UTF-8 字节范围 / UTF-8 byte range to cover
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    pub fn selection_bounds(
        &self,
        byte_range: Range<usize>,
        line_height: Pixels,
    ) -> SmallVec<[Bounds<Pixels>; 4]> {
        let mut result = SmallVec::new();
        if byte_range.is_empty() {
            return result;
        }

        for line_index in 0..self.lines.len() {
            let line = &self.lines[line_index];
            let line_start = self.line_starts[line_index];
            let line_y = self.line_y(line_index, line_height);
            let placed = line.placed(line_height, TextAlign::Left, line.width());

            for (row_index, (row_start, row_end)) in
                self.visual_row_ranges(line_index).into_iter().enumerate()
            {
                let row_document_start = line_start + row_start;
                let row_document_end = line_start + row_end;
                let start = byte_range.start.max(row_document_start);
                let end = byte_range.end.min(row_document_end);
                if start >= end {
                    continue;
                }

                let local_start = start - line_start;
                let local_end = end - line_start;
                let start_affinity = if local_start == row_start {
                    WrapAffinity::Downstream
                } else {
                    WrapAffinity::Upstream
                };
                let end_affinity = if local_end == row_end {
                    WrapAffinity::Upstream
                } else {
                    WrapAffinity::Downstream
                };
                let Some(start_position) = placed.position_for_index(local_start, start_affinity)
                else {
                    continue;
                };
                let Some(end_position) = placed.position_for_index(local_end, end_affinity) else {
                    continue;
                };
                let left = start_position.x.min(end_position.x);
                let right = start_position.x.max(end_position.x);
                if right <= left {
                    continue;
                }
                result.push(Bounds::new(
                    point(left, line_y + line_height * row_index as f32),
                    size(right - left, line_height),
                ));
            }
        }

        result
    }

    /// 绘制每条视觉行的字形与装饰。
    /// Paints the glyphs and decorations of every visual line.
    ///
    /// Params：
    /// - `origin`（`Point<Pixels>`）：布局原点 / layout origin
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    /// - `align`（`TextAlign`）：水平对齐方式 / horizontal alignment
    /// - `bounds`（`Option<Bounds<Pixels>>`）：可选绘制包围盒 / optional paint bounds
    /// - `window`（`&mut Window`）：绘制目标窗口 / window being painted into
    /// - `cx`（`&mut App`）：应用上下文 / application context
    pub fn paint(
        &self,
        origin: Point<Pixels>,
        line_height: Pixels,
        align: TextAlign,
        bounds: Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) -> anyhow::Result<()> {
        let mut y = Pixels::ZERO;
        for line in &self.lines {
            line.paint(
                origin + point(Pixels::ZERO, y),
                line_height,
                align,
                bounds,
                window,
                cx,
            )?;
            y += line.size(line_height).height;
        }
        Ok(())
    }

    /// 在前景之前绘制每条视觉行的背景颜色。
    /// Paints the background colors of every visual line before the foreground.
    ///
    /// Params：
    /// - `origin`（`Point<Pixels>`）：布局原点 / layout origin
    /// - `line_height`（`Pixels`）：布局行高 / layout line height
    /// - `align`（`TextAlign`）：水平对齐方式 / horizontal alignment
    /// - `bounds`（`Option<Bounds<Pixels>>`）：可选绘制包围盒 / optional paint bounds
    /// - `window`（`&mut Window`）：绘制目标窗口 / window being painted into
    /// - `cx`（`&mut App`）：应用上下文 / application context
    pub fn paint_background(
        &self,
        origin: Point<Pixels>,
        line_height: Pixels,
        align: TextAlign,
        bounds: Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) -> anyhow::Result<()> {
        let mut y = Pixels::ZERO;
        for line in &self.lines {
            line.paint_background(
                origin + point(Pixels::ZERO, y),
                line_height,
                align,
                bounds,
                window,
                cx,
            )?;
            y += line.size(line_height).height;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, font};

    /// 构造测试用成形文档。 / Builds a shaped test document.
    fn document(cx: &TestAppContext, text: &str, wrap_width: Option<Pixels>) -> ShapedText {
        let text_system = WindowTextSystem::new(cx.text_system().clone());
        let text = SharedString::from(text);
        let run = TextRun {
            len: text.len(),
            font: font("Test Font"),
            ..Default::default()
        };
        ShapedText::shape_with_text_system(
            text,
            px(18.),
            &[run],
            TextLayoutOptions {
                wrap_width,
                ..Default::default()
            },
            px(24.),
            &text_system,
        )
        .expect("test document should shape")
    }

    /// 验证水平字素移动不会因亲和性而停滞。 / Verifies horizontal cluster movement does not stick on affinity.
    #[gpui::test]
    fn horizontal_cluster_movement_advances_without_sticking_on_affinity(cx: &mut TestAppContext) {
        let document = document(cx, "abc", None);
        let mut caret = CaretPosition::attached_to_next_cluster(0);

        for expected in [1, 2, 3] {
            let movement = document.caret_movement(
                caret,
                TextDirection::Right.with_boundary(TextBoundary::Cluster),
                None,
            );
            assert_eq!(movement.result.index, expected);
            caret = movement.result;
        }

        assert_eq!(caret.affinity, CaretAffinity::Upstream);
        let movement = document.caret_movement(
            caret,
            TextDirection::Right.with_boundary(TextBoundary::Cluster),
            None,
        );
        assert_eq!(movement.result, caret);
    }

    /// 验证水平移动使用 Unicode 字素簇。 / Verifies horizontal movement uses Unicode grapheme clusters.
    #[gpui::test]
    fn horizontal_cluster_movement_uses_grapheme_clusters(cx: &mut TestAppContext) {
        let text = "a\u{1f469}\u{1f3fd}\u{200d}\u{1f4bb}b";
        let document = document(cx, text, None);
        let first = document.caret_movement(
            CaretPosition::attached_to_next_cluster(0),
            TextDirection::Right.with_boundary(TextBoundary::Cluster),
            None,
        );
        assert_eq!(first.result.index, 1);

        let second = document.caret_movement(
            first.result,
            TextDirection::Right.with_boundary(TextBoundary::Cluster),
            None,
        );
        assert_eq!(
            second.result.index,
            "a\u{1f469}\u{1f3fd}\u{200d}\u{1f4bb}".len()
        );
    }

    /// 验证硬行起点亲和性选择正确的视觉行。 / Verifies hard-line start affinity selects the correct visual line.
    #[gpui::test]
    fn hard_line_start_affinity_selects_the_visual_line(cx: &mut TestAppContext) {
        let document = document(cx, "ab\ncd", None);
        let line_height = px(24.);
        assert_eq!(document.line_count(), 2);

        let downstream = document
            .visual_position_for_caret(CaretPosition::attached_to_next_cluster(3), line_height)
            .unwrap();
        assert_eq!(downstream.x, Pixels::ZERO);
        assert_eq!(downstream.y, line_height);

        let upstream = document
            .visual_position_for_caret(CaretPosition::attached_to_previous_cluster(3), line_height)
            .unwrap();
        assert_eq!(upstream.y, Pixels::ZERO);
    }

    /// 验证垂直移动可以到达软回绕行。 / Verifies vertical movement reaches a soft-wrapped row.
    #[gpui::test]
    fn vertical_movement_reaches_a_soft_wrapped_row(cx: &mut TestAppContext) {
        let document = document(cx, "aaaa bbbb cccc dddd", Some(px(44.)));
        assert!(document.line_count() > 1);

        let movement = document.caret_movement(
            CaretPosition::attached_to_next_cluster(0),
            TextDirection::Down.with_boundary(TextBoundary::VisualLine),
            None,
        );
        assert!(movement.result.index > 0);
        assert!(movement.vertical_navigation_x.is_some());
        let position = document
            .visual_position_for_caret(movement.result, px(24.))
            .unwrap();
        assert_eq!(position.y, px(24.));
    }

    /// 验证选区包围盒覆盖请求范围。 / Verifies selection bounds cover the requested range.
    #[gpui::test]
    fn selection_bounds_cover_the_requested_range(cx: &mut TestAppContext) {
        let document = document(cx, "abcd", None);
        let bounds = document.selection_bounds(1..3, px(24.));
        assert_eq!(bounds.len(), 1);
        assert!(bounds[0].size.width > Pixels::ZERO);
        assert_eq!(bounds[0].size.height, px(24.));
    }
}
