//! 可编辑文本字段的文本存储。
//!
//! [`UnicodeTextStorage`] 是可编辑文本元素读取与修改文本所用的接口；
//! [`StringStorage`] 是默认实现。光标以 [`TextBoundary`] 为单位移动与选择，
//! 该单位可以是一个用户感知的字符、一个词、一个可视行、一个硬行或整个文档。
//! 默认存储将两种行变体都视为 `\n` 字符之间的文本，自身不做换行。
//!
//! Storage for the text of an editable text field.
//!
//! [`UnicodeTextStorage`] is the interface an editable text element uses to read
//! and change its text; [`StringStorage`] is the default implementation. The
//! caret moves and selects by a [`TextBoundary`], a unit such as one user-perceived
//! character, a word, a visual line, a hard line, or the whole document. The
//! default storage treats both line variants as the text between `\n`
//! characters, and doesn't wrap lines itself.

/// 光标移动或选择所依据的文本单位。
///
/// 输入兼容层定义的文本边界类型；各变体说明参见类型定义。
///
/// A unit of text that the caret moves or selects by.
///
/// A text-boundary type defined by the input compatibility layer; see the
/// type definition for its variants.
pub use crate::input::TextBoundary;
use crate::input::{utf8_to_utf16_offset, utf16_to_utf8_offset};
use gpui::NavigationDirection;
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

/// 存储可编辑文本字段的文本。
///
/// 若需以 [`String`] 之外的类型存储内容，请实现本 trait。
/// 例如 rope 更适合大文档，因为 [`StringStorage`] 计算 UTF-16 长度时
/// 会扫描整个字符串。可编辑文本元素默认使用 [`StringStorage`]。
///
/// 位置采用 UTF-8 字节偏移；之所以存在 UTF-16 转换，是因为平台的
/// 输入法以 UTF-16 码元报告位置。默认方法已提供导航与转换，
/// 因此实现方只需编写必需方法。
///
/// Stores the text of an editable text field.
///
/// Implement this trait to store the content in a type other than a
/// [`String`]. For example, a rope suits a large document better, because
/// [`StringStorage`] scans the whole string to compute UTF-16 lengths.
/// Editable text elements use [`StringStorage`] by default.
///
/// Positions are UTF-8 byte offsets, and the UTF-16 conversions exist because
/// the platform's input method reports positions in UTF-16 code units. The
/// default methods provide the navigation and conversions, so an
/// implementation needs only the required methods.
pub trait UnicodeTextStorage {
    /// 返回内容的版本。
    ///
    /// 每次变更都要递增版本，以便元素知道需要重新布局文本。
    /// 版本为 `u16`，超过 `u16::MAX` 后回绕；[`StringStorage`] 会为你处理回绕。
    ///
    /// Returns the version of the content.
    ///
    /// Increase the version on every change, so that the element knows to
    /// lay out the text again. The version is a `u16`, so it wraps after
    /// `u16::MAX`; [`StringStorage`] wraps it for you.
    fn version(&self) -> u16;

    /// 以 UTF-8 字符串返回内容。 / Returns the content as a UTF-8 string.
    fn content_utf8(&self) -> &str;

    /// 以 UTF-16 码元返回内容长度。 / Returns the length of the content in UTF-16 code units.
    fn len_utf16(&self) -> usize;

    /// 将 `range` 内的文本替换为 `text`。
    ///
    /// `range` 是 UTF-8 字节偏移范围。请按 [`Self::version`] 的要求递增版本，
    /// 以便元素重新布局文本。
    ///
    /// Replaces the text in `range` with `text`.
    ///
    /// `range` is a range of UTF-8 byte offsets. Increase the version, as
    /// [`Self::version`] requires, so the element lays the text out again.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：要替换的 UTF-8 字节偏移范围 / UTF-8 byte-offset range to replace
    /// - `text`（`&str`）：用于替换的新文本 / replacement text
    fn replace_range(&mut self, range: Range<usize>, text: &str);

    /// 将 UTF-8 字节偏移转换为 UTF-16 偏移。
    ///
    /// 位于或超出内容末尾的偏移返回 [`Self::len_utf16`]。
    ///
    /// Converts a UTF-8 byte offset to a UTF-16 offset.
    ///
    /// An offset at or past the end of the content returns [`Self::len_utf16`].
    ///
    /// Params：
    /// - `pos_uft8`（`usize`）：UTF-8 字节偏移 / UTF-8 byte offset
    fn utf_offset_8to16(&self, pos_uft8: usize) -> usize {
        // 快速路径：偏移为 0 时直接返回 0 / Fast path: if offset is 0, return 0
        if pos_uft8 == 0 {
            return 0;
        }

        // 快速路径：偏移位于或超出末尾时，返回缓存的长度 / Fast path: if offset is at or past end, return cached length
        if pos_uft8 >= self.content_utf8().len() {
            return self.len_utf16();
        }

        utf8_to_utf16_offset(self.content_utf8(), pos_uft8)
    }

    /// 返回 UTF-16 偏移 `pos_utf16` 对应的 UTF-8 偏移。 / Returns the UTF-8 offset for the UTF-16 offset `pos_utf16`.
    ///
    /// Params：
    /// - `pos_utf16`（`usize`）：UTF-16 码元偏移 / UTF-16 code-unit offset
    fn utf_offset_16to8(&self, pos_utf16: usize) -> usize {
        // 快速路径：偏移为 0 时直接返回 0 / Fast path: if offset is 0, return 0
        if pos_utf16 == 0 {
            return 0;
        }

        utf16_to_utf8_offset(self.content_utf8(), pos_utf16)
    }

    /// 将 UTF-8 偏移范围转换为 UTF-16 偏移范围。 / Converts a range of UTF-8 offsets into a range of UTF-16 offsets.
    ///
    /// Params：
    /// - `range_utf8`（`&Range<usize>`）：UTF-8 字节偏移范围 / UTF-8 byte-offset range
    fn utf_range_8to16(&self, range_utf8: &Range<usize>) -> Range<usize> {
        self.utf_offset_8to16(range_utf8.start)..self.utf_offset_8to16(range_utf8.end)
    }

    /// 将 UTF-16 偏移范围转换为 UTF-8 偏移范围。 / Converts a range of UTF-16 offsets into a range of UTF-8 offsets.
    ///
    /// Params：
    /// - `range_utf16`（`&Range<usize>`）：UTF-16 码元偏移范围 / UTF-16 code-unit offset range
    fn utf_range_16to8(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.utf_offset_16to8(range_utf16.start)..self.utf_offset_16to8(range_utf16.end)
    }

    /// 返回 `caret` 与沿 `direction` 按 `magnitude` 移动所达边界之间的范围。
    ///
    /// 范围是有序的：起始为较早的偏移，末尾为较晚的偏移。
    /// 光标已在边界上时范围为空。
    ///
    /// Returns the range between `caret` and the boundary reached by moving in
    /// `direction` by `magnitude`.
    ///
    /// The range is ordered: the start is the earlier offset and the end is the
    /// later one. The range is empty when the caret is already at the boundary.
    ///
    /// Params：
    /// - `caret`（`usize`）：光标所在的 UTF-8 字节偏移 / UTF-8 byte offset of the caret
    /// - `direction`（`NavigationDirection`）：移动方向 / movement direction
    /// - `magnitude`（`TextBoundary`）：移动幅度的边界单位 / boundary unit of the movement magnitude
    fn range_from_caret(
        &self,
        caret: usize,
        direction: NavigationDirection,
        magnitude: TextBoundary,
    ) -> Range<usize> {
        let offset = self.offset_from_caret(caret, direction, magnitude);
        match direction {
            NavigationDirection::Back => offset..caret,
            NavigationDirection::Forward => caret..offset,
        }
    }

    /// 返回将 `caret` 沿 `direction` 移动到下一个 `boundary` 后的偏移。
    ///
    /// 从起始处后退或从末尾处前进时返回原偏移。`boundary` 为 `Cluster` 时
    /// 移动一个字素簇，`Document` 时移动到内容起始或末尾。
    ///
    /// `caret` 必须位于 UTF-8 字符边界上，否则默认导航可能 panic。
    ///
    /// Returns the offset that moves `caret` in `direction` to the next `boundary`.
    ///
    /// Moving back from the start, or forward from the end, returns the same
    /// offset. A `boundary` of `Cluster` moves one grapheme cluster, and
    /// `Document` moves to the start or end of the content.
    ///
    /// Pass `caret` on a UTF-8 character boundary. The default navigation may panic otherwise.
    ///
    /// Params：
    /// - `caret`（`usize`）：光标所在的 UTF-8 字节偏移 / UTF-8 byte offset of the caret
    /// - `direction`（`NavigationDirection`）：移动方向 / movement direction
    /// - `boundary`（`TextBoundary`）：目标边界的单位 / boundary unit to move to
    fn offset_from_caret(
        &self,
        caret: usize,
        direction: NavigationDirection,
        boundary: TextBoundary,
    ) -> usize {
        use NavigationDirection::*;
        use TextBoundary::*;
        match (direction, boundary) {
            (Back, Cluster) => {
                if caret == 0 {
                    return 0;
                }

                let str = self.content_utf8();
                let iter = str[..caret.min(str.len())].grapheme_indices(true);
                iter.map(|(i, _)| i).next_back().unwrap_or(0)
            }
            (Forward, Cluster) => {
                let str = self.content_utf8();
                let len_utf8 = str.len();
                if caret >= len_utf8 {
                    return len_utf8;
                }

                let mut iter = str[caret..].grapheme_indices(true);
                iter.nth(1).map(|(i, _)| caret + i).unwrap_or(len_utf8)
            }
            (Back, Word) => {
                let text = self.content_utf8();
                let prefix = &text[..caret.min(text.len())];

                prefix
                    .unicode_word_indices()
                    .next_back()
                    .map_or(0, |(idx, _word)| idx)
            }
            (Forward, Word) => {
                let text = self.content_utf8();
                let len_utf8 = text.len();

                if caret >= len_utf8 {
                    return len_utf8;
                }

                text[caret..]
                    .unicode_word_indices()
                    .next()
                    .map_or(len_utf8, |(idx, word)| caret + idx + word.len())
            }
            // 返回 `pos` 之前第一个换行符之后首个字符的 UTF-8 字节偏移。
            // Returns the UTF-8 byte offset of the first character after the
            // first newline preceding `pos`.
            (Back, VisualLine | HardLine) => {
                let str = self.content_utf8();
                let iter = str[..caret.min(str.len())].rfind('\n');
                iter.map(|pos| pos + 1).unwrap_or(0)
            }
            // 返回 `pos` 之后第一个换行符紧前字符的 UTF-8 字节偏移。
            // Returns the UTF-8 byte offset of the character immediately before
            // the first newline after `pos`.
            (Forward, VisualLine | HardLine) => {
                let str = self.content_utf8();
                let iter = str[caret.min(str.len())..].find('\n');
                iter.map(|pos| caret + pos).unwrap_or(str.len())
            }
            (Back, Document) => 0,
            (Forward, Document) => self.content_utf8().len(),
        }
    }

    /// 返回包含 `position` 或以 `position` 结尾的词的范围。
    ///
    /// 若两个词共享该边界，返回靠前的一个。两种情况都不满足时，
    /// 返回 `position` 处的空范围。`position` 会被夹取到内容长度以内。
    ///
    /// Returns the range of the word containing `position` or ending at it.
    ///
    /// If two words share that boundary, returns the earlier one. If neither
    /// case applies, returns the empty range at `position`.
    /// `position` is clamped to the content length.
    ///
    /// Params：
    /// - `position`（`usize`）：目标位置的 UTF-8 字节偏移 / UTF-8 byte offset of the position
    fn word_range_at(&self, position: usize) -> Range<usize> {
        let offset = position.min(self.content_utf8().len());

        for (idx, word) in self.content_utf8().unicode_word_indices() {
            let word_end = idx + word.len();
            if offset >= idx && offset <= word_end {
                return idx..word_end;
            }
        }

        offset..offset
    }
}

/// 面向 [`String`] 的 [`UnicodeTextStorage`] 实现。
///
/// 它很简单，对文本字段足够好用。每次调用 `UnicodeTextStorage::len_utf16`
/// 都会扫描整个字符串，因此大文档请自行实现存储。
/// 可用 `StringStorage::from` 从任何 `Into<String>` 值构建。
///
/// [`UnicodeTextStorage`] implementation for [`String`].
///
/// It is simple and fine for a text field. Each call to
/// `UnicodeTextStorage::len_utf16` scans the whole string, so for large
/// documents implement your own storage. Build one from any `Into<String>`
/// value with `StringStorage::from`.
///
/// ```
/// use gpui_ct_kit_base::input::{StringStorage, UnicodeTextStorage};
///
/// let storage = StringStorage::from("héllo");
/// assert_eq!(storage.content_utf8(), "héllo");
/// assert_eq!(storage.len_utf16(), 5);
/// assert_eq!(storage.version(), 0);
/// ```
#[derive(Clone, Default)]
pub struct StringStorage {
    /// 文本内容。 / The text content.
    value: String,
    /// 内容版本号。 / The content version.
    version: u16,
}
impl<S> From<S> for StringStorage
where
    S: Into<String>,
{
    fn from(value: S) -> Self {
        Self {
            value: value.into(),
            version: u16::default(),
        }
    }
}
impl UnicodeTextStorage for StringStorage {
    fn version(&self) -> u16 {
        self.version
    }

    fn content_utf8(&self) -> &str {
        self.value.as_str()
    }

    fn len_utf16(&self) -> usize {
        self.value.chars().map(|c| c.len_utf16()).sum()
    }

    /// 若 `range` 越界，或起始与末尾不在字符边界上，则 panic。
    /// Panics if `range` is out of bounds or does not start and end on a
    /// character boundary.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：要替换的 UTF-8 字节偏移范围 / UTF-8 byte-offset range to replace
    /// - `text`（`&str`）：用于替换的新文本 / replacement text
    fn replace_range(&mut self, range: Range<usize>, text: &str) {
        self.value.replace_range(range, text);
        self.version = self.version.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_navigation_handles_boundaries_and_scripts() {
        for (text, caret, direction, expected) in [
            ("", 0, NavigationDirection::Back, 0),
            ("", 0, NavigationDirection::Forward, 0),
            ("   ", 3, NavigationDirection::Back, 0),
            ("   ", 0, NavigationDirection::Forward, 3),
            ("hello world", 11, NavigationDirection::Back, 6),
            ("hello world", 0, NavigationDirection::Forward, 5),
            ("hello world", 2, NavigationDirection::Forward, 5),
            (", hi!", 5, NavigationDirection::Back, 2),
            (", hi!", 0, NavigationDirection::Forward, 4),
            ("a 日本語 b", 11, NavigationDirection::Back, 8),
            ("a 日本語 b", 2, NavigationDirection::Forward, 5),
            ("hi", 100, NavigationDirection::Back, 0),
            ("hi", 100, NavigationDirection::Forward, 2),
        ] {
            let storage = StringStorage::from(text);

            assert_eq!(
                storage.offset_from_caret(caret, direction, TextBoundary::Word),
                expected,
                "text {text:?}, caret {caret}, direction {direction:?}",
            );
        }
    }
}
