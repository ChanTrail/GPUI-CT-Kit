//! 树列表事件 / Tree-list events
//!
//! 事件均以节点 id 为载荷，而不是易随增删改失效的行号。宿主通过
//! `cx.subscribe` 或行级回调接入业务动作。
//!
//! Events carry node ids rather than row numbers that can go stale after
//! insertions or removals. Hosts connect business actions through
//! `cx.subscribe` or row-level callbacks.

use gpui::SharedString;

/// 树列表事件。 / Tree-list event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeListEvent {
    /// 单击选中节点。 / A node was selected by a single click.
    Selected(SharedString),
    /// 双击打开节点（通常是默认动作，如打开文件/应用预设）。
    /// A node was double-clicked to trigger its default action
    /// (such as opening a file or applying a preset).
    Opened(SharedString),
    /// 节点展开状态变化；布尔值为目标展开状态。
    /// A node's expansion changed; the boolean is the target expanded state.
    ExpansionChanged(SharedString, bool),
    /// 当前选择被清除。 / The current selection was cleared.
    SelectionCleared,
}
