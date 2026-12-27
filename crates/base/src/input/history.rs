//! 可编辑文本字段的撤销/重做历史 / Undo/redo history for editable text fields
//!
//! 以补丁（而非内容副本）形式记录编辑，按时间窗口将连续编辑归组为单条
//! 历史，并限制撤销栈长度。撤销/重做均为纯数据结构操作，不依赖 GPUI 元素树。
//! Records edits as patches (rather than copies of the content), groups
//! consecutive edits within a time window into single entries, and limits the
//! undo stack length. Undo/redo are pure data-structure operations,
//! independent of the GPUI element tree.
use crate::input::CaretSelection;
use std::{ops::Range, time::Duration};
// web-time 在原生平台就是 std::time::Instant，在 wasm32 浏览器使用
// Performance.now，避免 std 未实现时钟时 panic。 / web-time is
// std::time::Instant on native platforms and uses Performance.now in wasm32
// browsers, avoiding the panic from std's unimplemented clock.
use web_time::Instant;

/// [`EditableTextHistory::record`] 添加条目时强制的撤销栈上限。
/// 当栈已达上限时，记录会丢弃最旧的条目。
/// The undo stack limit enforced when [`EditableTextHistory::record`] adds an entry.
/// Recording drops the oldest entry when the stack is already at the limit.
pub const MAX_HISTORY_LEN: usize = 1000;

/// 连续编辑归组为单个撤销条目的默认时间窗口。
/// The default time window in which consecutive edits are grouped into one undo entry.
pub const DEFAULT_GROUP_INTERVAL: Duration = Duration::from_millis(300);

// TODO: 历史是否应直接挂到存储上？目前它按字段存在，同时操作存储与选区。
// TODO: Should history attach directly to storage? It is currently per field and
// operates on both the storage and the selection.

/// 单个可编辑文本字段的撤销栈与重做栈。
/// The undo and redo stacks of one editable text field.
pub struct EditableTextHistory {
    /// 对 `content` 的更改可归组为历史日志中单条目的最大时间间隔。
    /// The maximum duration between changes to `content` that can be grouped together as a single entry in the history log.
    grouping_interval: Duration,
    /// 用于撤销的先前状态栈。 / Stack of previous states for undo.
    undo_stack: Vec<HistoryEntry>,
    /// 用于重做的已撤销状态栈。 / Stack of undone states for redo.
    redo_stack: Vec<HistoryEntry>,
}
impl Default for EditableTextHistory {
    fn default() -> Self {
        Self {
            grouping_interval: DEFAULT_GROUP_INTERVAL,
            undo_stack: Vec::with_capacity(MAX_HISTORY_LEN),
            redo_stack: Vec::with_capacity(MAX_HISTORY_LEN),
        }
    }
}

/// 一次已记录的编辑，以补丁而非内容副本的形式存储。
///
/// 该条目仅保存此次编辑所替换掉的文本，因此可以逆转该编辑。
/// One recorded edit, stored as a patch rather than a copy of the content.
///
/// The entry holds only the text that the edit replaced, so it can reverse the edit.
#[derive(Clone, Debug)]
pub struct HistoryEntry {
    /// 被修改的字节范围（撤销时取编辑后的范围，重做时取编辑前的范围）。
    /// The byte range that was modified (after the edit, for undo; before the edit, for redo).
    pub range: Range<usize>,
    /// 被替换掉的文本（撤销时用于还原）。 / The text that was replaced (to restore on undo).
    pub old_text: String,
    /// 替换 old_text 的新文本长度（用于得知撤销时应移除多少内容）。
    /// The length of the new text that replaced old_text (to know how much to remove on undo).
    pub new_text_len: usize,
    /// 编辑前的选区范围。 / The selection range before the edit.
    pub selected_range: CaretSelection,
    /// 用于归组连续编辑的时间戳。 / Timestamp for grouping consecutive edits.
    pub timestamp: Instant,
}

/// 选择撤销栈或重做栈。 / Selects the undo stack or the redo stack.
#[derive(Clone, Debug)]
pub enum HistoryKind {
    /// 可撤销的编辑栈。 / The stack of edits that can be undone.
    Undo,
    /// 已撤销且可重做的编辑栈。 / The stack of edits that were undone and can be redone.
    Redo,
}

impl EditableTextHistory {
    /// 设置在一次编辑的首次更改之后多长时间内，后续编辑仍会并入该编辑。
    /// Sets how long after an edit's first change later edits still join it.
    ///
    /// Params：
    /// - `interval`（`Duration`）：归组间隔 / grouping interval
    pub fn set_grouping_interval(&mut self, interval: Duration) {
        self.grouping_interval = interval;
    }

    /// 记录一次编辑，使其可以被撤销。
    ///
    /// 该编辑把 `range` 处的 `old_text` 替换为 `new_text_len` 个字节。
    /// 若更改起始于最新条目的末尾，且距该条目首次更改的时间小于归组间隔，
    /// 则扩展该条目；其他更改开启新条目，并清空重做栈。
    /// Records an edit so that it can be undone.
    ///
    /// The edit replaced `old_text` at `range` with `new_text_len` bytes. A
    /// change that starts at the end of the latest entry extends it if the time
    /// since that entry's first change is less than the grouping interval.
    /// Other changes start a new entry, which clears the redo stack.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：本次编辑替换的字节范围 / byte range replaced by this edit
    /// - `old_text`（`&str`）：被替换掉的文本 / the text that was replaced
    /// - `new_text_len`（`usize`）：替换后新文本的字节长度 / byte length of the replacing new text
    /// - `selected_range`（`CaretSelection`）：编辑前的选区 / selection before the edit
    pub fn record(
        &mut self,
        range: Range<usize>,
        old_text: &str,
        new_text_len: usize,
        selected_range: CaretSelection,
    ) {
        let now = Instant::now();

        // 任何新编辑都会使重做栈失效，包括并入先前分组的编辑。
        // Any new edit invalidates the redo stack, including one that joins an earlier group.
        self.redo_stack.clear();

        // 检查是否应与最后一个条目归组
        // Check if we should group with the last entry
        if let Some(last) = self.undo_stack.last_mut()
            && now.duration_since(last.timestamp) < self.grouping_interval
        {
            // 本次更改发生在归组间隔之内。
            // 尝试扩展现有补丁（一次原地变更）。
            // 扩展成功即可提前返回；否则说明本次变更并不相邻。
            // The change was triggered within group interval timing.
            // Try to extend the existing patch (which is a mutation).
            // If extending succeeds, then we can early-out. Otherwise the mutation is non-contiguous.
            if last.extend(&range, old_text, new_text_len) {
                return;
            }
        }

        // 限制历史长度
        // Limit history size
        if self.undo_stack.len() >= MAX_HISTORY_LEN {
            self.undo_stack.remove(0);
        }

        self.push(
            HistoryKind::Undo,
            HistoryEntry {
                range: range.start..range.start + new_text_len,
                old_text: old_text.to_string(),
                new_text_len,
                selected_range,
                timestamp: now,
            },
        );
    }

    /// 按类别取对应栈的不可变引用。 / Immutable access to the stack of the given kind.
    ///
    /// Params：
    /// - `kind`（`HistoryKind`）：栈类别 / which stack
    fn stack(&self, kind: HistoryKind) -> &Vec<HistoryEntry> {
        // NOTE: 本可改为内部映射
        // NOTE: Could be an internal map
        match kind {
            HistoryKind::Undo => &self.undo_stack,
            HistoryKind::Redo => &self.redo_stack,
        }
    }

    /// 按类别取对应栈的可变引用。 / Mutable access to the stack of the given kind.
    ///
    /// Params：
    /// - `kind`（`HistoryKind`）：栈类别 / which stack
    fn stack_mut(&mut self, kind: HistoryKind) -> &mut Vec<HistoryEntry> {
        match kind {
            HistoryKind::Undo => &mut self.undo_stack,
            HistoryKind::Redo => &mut self.redo_stack,
        }
    }

    /// 若指定栈中至少有一个条目则返回 `true`。
    /// Returns `true` if the given stack has at least one entry.
    ///
    /// Params：
    /// - `kind`（`HistoryKind`）：要检查的栈 / the stack to check
    pub fn has_next(&self, kind: HistoryKind) -> bool {
        !self.stack(kind).is_empty()
    }

    /// 将 `entry` 压入指定栈。
    ///
    /// 对新编辑应改用 [`Self::record`]，以强制执行撤销上限并清空重做栈。
    /// Pushes `entry` onto the given stack.
    ///
    /// Use [`Self::record`] to enforce the undo limit and clear the redo stack for a new edit.
    ///
    /// Params：
    /// - `kind`（`HistoryKind`）：目标栈 / target stack
    /// - `entry`（`HistoryEntry`）：待压入的历史条目 / history entry to push
    pub fn push(&mut self, kind: HistoryKind, entry: HistoryEntry) {
        self.stack_mut(kind).push(entry);
    }

    /// 移除并返回指定栈中最新的一条目，栈为空时返回 `None`。
    /// Removes and returns the newest entry of the given stack, or `None` if it is empty.
    ///
    /// Params：
    /// - `kind`（`HistoryKind`）：目标栈 / target stack
    pub fn take(&mut self, kind: HistoryKind) -> Option<HistoryEntry> {
        self.stack_mut(kind).pop()
    }
}

impl HistoryEntry {
    /// 尝试把一次相邻更改并入本条目，成功时返回 `true`。
    /// Try to merge an adjacent change into this entry; returns `true` on success.
    ///
    /// Params：
    /// - `range`（`&Range<usize>`）：本次编辑替换的范围 / range replaced by this edit
    /// - `old_text`（`&str`）：本次被替换掉的文本 / text replaced by this edit
    /// - `new_text_len`（`usize`）：替换后新文本的字节长度 / byte length of the replacing new text
    fn extend(&mut self, range: &Range<usize>, old_text: &str, new_text_len: usize) -> bool {
        // NOTE: 本可做得更健壮。目前仅支持人工输入那样从前往后的扩展。
        // NOTE: Could be more robust. Currently only supports human-written extensions from start towards end.

        // 范围必须相邻才能并入/扩展
        // ranges must be contiguous in order to integrate/extend
        if self.range.end != range.start {
            return false;
        }

        self.range.end = range.start + new_text_len;
        self.new_text_len += new_text_len;
        self.old_text.push_str(old_text);

        true
    }

    /// 返回本条目在当前内容中覆盖的字节范围。
    ///
    /// 末端被钳制到 `max_len`。调用方必须保证起始端不越界，
    /// 且两个端点都是 UTF-8 字符边界，然后才能切片。
    /// Returns the byte range that this entry covers in the current content.
    ///
    /// The end is clamped to `max_len`. The caller must ensure the start is in
    /// bounds and both endpoints are UTF-8 character boundaries before slicing.
    ///
    /// Params：
    /// - `max_len`（`usize`）：末端钳制上限 / upper clamp for the end
    pub fn char_range(&self, max_len: usize) -> Range<usize> {
        let undo_start = self.range.start;
        let undo_end = (self.range.start + self.new_text_len).min(max_len);
        undo_start..undo_end
    }

    /// 返回逆转本条目的条目——被撤销的编辑正是以此进入重做栈。
    ///
    /// `prev_text_at_range` 是当前占据本条目范围的文本，
    /// 它将成为逆转后条目的 `old_text`。
    /// Returns the entry that reverses this one, which is how an undone edit
    /// goes onto the redo stack.
    ///
    /// `prev_text_at_range` is the text that currently occupies the entry's
    /// range, and it becomes the inverted entry's `old_text`.
    ///
    /// Params：
    /// - `prev_text_at_range`（`String`）：当前占据本条目范围的文本 / text currently occupying the entry's range
    pub fn as_inverted(self, prev_text_at_range: String) -> Self {
        HistoryEntry {
            range: self.range.start..self.range.start + self.old_text.len(),
            old_text: prev_text_at_range,
            new_text_len: self.old_text.len(),
            selected_range: self.selected_range,
            timestamp: self.timestamp,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 录制一次编辑的测试辅助：选区固定为空值。
    /// Test helper that records one edit with a fixed empty selection.
    ///
    /// Params：
    /// - `history`（`&mut EditableTextHistory`）：目标历史 / target history
    /// - `range`（`Range<usize>`）：替换范围 / replaced range
    /// - `old_text`（`&str`）：被替换掉的文本 / replaced text
    /// - `new_len`（`usize`）：新文本的字节长度 / byte length of the new text
    fn record_edit(
        history: &mut EditableTextHistory,
        range: Range<usize>,
        old_text: &str,
        new_len: usize,
    ) {
        history.record(range, old_text, new_len, 0.into());
    }

    /// 相邻替换保留全部被替换文本。 / Adjacent replacements preserve all replaced text.
    #[test]
    fn adjacent_replacements_preserve_all_replaced_text() {
        let mut history = EditableTextHistory::default();
        // "ab" 经两次替换变成 "xy"，归组间隔把这两次替换合并。
        // "ab" becomes "xy" through two replacements that the grouping interval merges.
        record_edit(&mut history, 0..1, "a", 1);
        record_edit(&mut history, 1..2, "b", 1);

        let entry = history.take(HistoryKind::Undo).unwrap();
        assert!(history.take(HistoryKind::Undo).is_none());
        assert_eq!(entry.old_text, "ab");
        assert_eq!(entry.char_range(usize::MAX), 0..2);
    }

    /// 连续向前删除保留全部被删文本。 / Consecutive forward deletions preserve all removed text.
    #[test]
    fn consecutive_forward_deletions_preserve_all_removed_text() {
        let mut history = EditableTextHistory::default();
        // 从同一偏移处先后向前删除 "a" 与 "b"。
        // Deleting "a" and then "b" forward from the same offset.
        record_edit(&mut history, 0..1, "a", 0);
        record_edit(&mut history, 0..1, "b", 0);

        let entry = history.take(HistoryKind::Undo).unwrap();
        assert!(history.take(HistoryKind::Undo).is_none());
        assert_eq!(entry.old_text, "ab");
    }

    /// 并入先前分组的编辑同样使重做失效。 / An edit joining an earlier group also invalidates redo.
    #[test]
    fn an_edit_that_joins_an_earlier_group_also_invalidates_redo() {
        let mut history = EditableTextHistory::default();
        record_edit(&mut history, 0..1, "a", 1);
        record_edit(&mut history, 5..6, "f", 1);
        let undone = history.take(HistoryKind::Undo).unwrap();
        history.push(HistoryKind::Redo, undone);
        assert!(history.has_next(HistoryKind::Redo));

        // 与第一个条目相邻，因此并入该分组而非压入新条目。
        // Contiguous with the first entry, so it joins that group instead of pushing a new one.
        record_edit(&mut history, 1..2, "b", 1);
        assert!(!history.has_next(HistoryKind::Redo));
    }
}
