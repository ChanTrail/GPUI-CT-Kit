//! 树列表状态实体 / Tree-list state entity
//!
//! [`TreeListState`] 保存跨帧权威状态：递归节点快照、展开集合、正在
//! 淡出的临时集合与当前选中节点。视图组件每帧重建，不复制这些状态。
//!
//! [`TreeListState`] owns the cross-frame source of truth: the recursive
//! node snapshot, expansion set, transient closing set, and current
//! selection. The view component is rebuilt every frame and copies none
//! of that state.

use std::time::Duration;

use gpui::{Context, EventEmitter, SharedString};

use super::events::TreeListEvent;
use super::node::{TreeNode, find_node};
use gpui_ct_kit_base::state::TreeExpansion;

/// 折叠淡出保留时长（毫秒）。 / Collapse fade-out retention time in milliseconds.
pub(crate) const TREE_CLOSE_RETAIN_MS: u64 = 210;

/// 树列表跨帧状态。 / Cross-frame tree-list state.
pub struct TreeListState {
    /// 根节点快照。 / Root-node snapshot.
    items: Vec<TreeNode>,
    /// 展开簿记（行为层状态机）。 / Expansion bookkeeping (behavior-layer state machine).
    expansion: TreeExpansion,
    /// 当前选中节点 id。 / Currently selected node id.
    pub selected: Option<SharedString>,
}

impl EventEmitter<TreeListEvent> for TreeListState {}

impl TreeListState {
    /// 用根节点创建状态；节点的 `default_expanded` 会成为初始展开集合。
    /// Create state from root nodes; each node's `default_expanded` enters
    /// the initial expansion set.
    ///
    /// Params：
    /// - `items`（`Vec<TreeNode>`）：递归根节点 / recursive root nodes
    pub fn new(items: Vec<TreeNode>) -> Self {
        let expansion = TreeExpansion::from_items(&items);
        Self {
            items,
            expansion,
            selected: None,
        }
    }

    /// 读取根节点快照。 / Read the root-node snapshot.
    pub fn items(&self) -> &[TreeNode] {
        &self.items
    }

    /// 替换根节点快照，并移除已不存在节点的展开/选中残留。
    /// Replace the root-node snapshot and prune expansion/selection state
    /// left behind by removed nodes.
    ///
    /// Params：
    /// - `items`（`Vec<TreeNode>`）：新节点快照 / new node snapshot
    /// - `cx`（`&mut Context<Self>`）：状态上下文 / state context
    pub fn set_items(&mut self, items: Vec<TreeNode>, cx: &mut Context<Self>) {
        self.items = items;
        let items = self.items.clone();
        self.expansion.prune(&items);
        if self
            .selected
            .as_ref()
            .is_some_and(|id| find_node(&items, id.as_ref()).is_none())
        {
            self.selected = None;
            cx.emit(TreeListEvent::SelectionCleared);
        }
        cx.notify();
    }

    /// 是否展开。 / Whether a node is expanded.
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    pub fn is_expanded(&self, id: &str) -> bool {
        self.expansion.is_expanded(id)
    }

    /// 是否仍处于关闭淡出保留期。 / Whether a node is still retained for close fade-out.
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    pub fn is_closing(&self, id: &str) -> bool {
        self.expansion.is_closing(id)
    }

    /// 子树是否应继续挂载（展开中或正在淡出）。
    /// Whether a subtree should stay mounted (expanded or fading out).
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    pub fn is_subtree_mounted(&self, id: &str) -> bool {
        self.expansion.is_subtree_mounted(id)
    }

    /// 设置节点展开状态。重复设置同一状态是空操作。
    /// Set a node's expansion. Setting the same state again is a no-op.
    ///
    /// Params：
    /// - `id`（`impl Into<SharedString>`）：节点 id / node id
    /// - `expanded`（`bool`）：目标展开状态 / target expansion state
    /// - `cx`（`&mut Context<Self>`）：状态上下文 / state context
    pub fn set_expanded(
        &mut self,
        id: impl Into<SharedString>,
        expanded: bool,
        cx: &mut Context<Self>,
    ) {
        let id = id.into();
        let Some(generation) = self.expansion.set_expanded(id.as_ref(), expanded) else {
            return;
        };
        if !expanded {
            // 折叠时保留子树一小段时间，让 fade_div 有时间从 1 过渡到 0；
            // 代际防止快速重新展开后，旧计时器把新子树提前卸载。
            // Collapsing retains the subtree briefly so fade_div has time to
            // transition from 1 to 0; the generation prevents an old timer
            // from unmounting a quickly re-expanded subtree.
            let closing_id = id.clone();
            cx.spawn(async move |view, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(TREE_CLOSE_RETAIN_MS))
                    .await;
                view.update(cx, |state, cx| {
                    if state
                        .expansion
                        .finish_closing(closing_id.as_ref(), generation)
                    {
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.emit(TreeListEvent::ExpansionChanged(id, expanded));
        cx.notify();
    }

    /// 切换节点展开状态。 / Toggle a node's expansion.
    ///
    /// Params：
    /// - `id`（`impl Into<SharedString>`）：节点 id / node id
    /// - `cx`（`&mut Context<Self>`）：状态上下文 / state context
    pub fn toggle_expanded(&mut self, id: impl Into<SharedString>, cx: &mut Context<Self>) {
        let id = id.into();
        let next = !self.is_expanded(id.as_ref());
        self.set_expanded(id, next, cx);
    }

    /// 选中节点并发出 [`TreeListEvent::Selected`]。重复选中同一节点仍
    /// 会发事件，因为单击本身是一次用户意图。 / Select a node and emit
    /// [`TreeListEvent::Selected`]. Re-selecting the same node still emits
    /// because the click itself is a user intent.
    ///
    /// Params：
    /// - `id`（`impl Into<SharedString>`）：节点 id / node id
    /// - `cx`（`&mut Context<Self>`）：状态上下文 / state context
    pub fn select(&mut self, id: impl Into<SharedString>, cx: &mut Context<Self>) {
        let id = id.into();
        self.selected = Some(id.clone());
        cx.emit(TreeListEvent::Selected(id));
        cx.notify();
    }

    /// 清除选择。 / Clear the selection.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：状态上下文 / state context
    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if self.selected.take().is_some() {
            cx.emit(TreeListEvent::SelectionCleared);
            cx.notify();
        }
    }

    /// 处理统一鼠标/触摸/键盘点击次数：单击选择，双击发出打开事件。
    /// Handle the unified mouse/touch/keyboard click count: single-click
    /// selects, double-click emits the open event.
    ///
    /// Params：
    /// - `id`（`impl Into<SharedString>`）：节点 id / node id
    /// - `click_count`（`usize`）：统一点击次数 / unified click count
    /// - `cx`（`&mut Context<Self>`）：状态上下文 / state context
    pub fn handle_click(
        &mut self,
        id: impl Into<SharedString>,
        click_count: usize,
        cx: &mut Context<Self>,
    ) {
        let id = id.into();
        if click_count >= 2 {
            cx.emit(TreeListEvent::Opened(id));
            cx.notify();
        } else {
            self.select(id, cx);
        }
    }

    /// 查找节点。 / Find a node by id.
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    pub fn node(&self, id: &str) -> Option<&TreeNode> {
        find_node(&self.items, id)
    }
}

#[cfg(test)]
mod tests {
    use super::TreeListState;
    use super::TreeNode;
    use gpui::{AppContext as _, TestAppContext};

    /// 验证默认展开值只进入分支节点的初始展开集合。
    /// Verify defaults enter the initial expansion set only for branch nodes.
    #[test]
    fn default_expansion_applies_to_branches() {
        let state = TreeListState::new(vec![
            TreeNode::branch(
                "branch",
                "Branch",
                vec![TreeNode::new("leaf", "Leaf").expanded(true)],
            )
            .expanded(true),
        ]);
        assert!(state.is_expanded("branch"));
        assert!(!state.is_expanded("leaf"));
    }

    /// 验证折叠进入淡出保留期，快速重新展开会取消该保留并避免旧计时器误卸载。
    /// Verify collapsing enters the fade-out retention period and quick
    /// re-expansion cancels it, preventing stale timers from unmounting it.
    #[gpui::test]
    fn collapse_retains_then_reexpand_cancels_closing(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let entity = cx.new(|_| {
                TreeListState::new(vec![
                    TreeNode::branch("branch", "Branch", vec![TreeNode::new("leaf", "Leaf")])
                        .expanded(true),
                ])
            });
            entity.update(cx, |state, cx| {
                state.set_expanded("branch", false, cx);
                assert!(!state.is_expanded("branch"));
                assert!(state.is_closing("branch"));
                assert!(state.is_subtree_mounted("branch"));
                state.set_expanded("branch", true, cx);
                assert!(state.is_expanded("branch"));
                assert!(!state.is_closing("branch"));
            });
        });
    }
}
