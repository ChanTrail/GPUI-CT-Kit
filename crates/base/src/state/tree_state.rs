//! 树展开行为状态机 / Tree-expansion behavior state machine
//!
//! 自 ui-kit `navigation/tree_list` 提炼为纯逻辑：展开集合、关闭淡出
//! 保留（代际计数）、按展开状态把递归树压平成可见行。不依赖 GPUI
//! 实体系统——组件层把它内嵌进实体并自行派发事件。 / Distilled from
//! ui-kit `navigation/tree_list` into pure logic: the expansion set,
//! close-fadeout retention (generation counting), and flattening a
//! recursive tree into visible rows per expansion state. Independent of
//! GPUI's entity system — the component layer embeds it into entities and
//! dispatches events itself.

use std::collections::{HashMap, HashSet};

/// 树节点的行为侧描述：状态机只需要 id、分支标记与子节点结构。
/// The behavior-side description of a tree node: the state machine only
/// needs the id, branch marker and child structure.
///
/// 组件层的完整节点类型（含 label/icon/disabled 等）通过 `AsRef<str>`
/// 与迭代适配本接口；为保持基础层零依赖，这里使用泛型适配函数而非
/// 直接引用组件类型。 / The component layer's full node type (with
/// label/icon/disabled etc.) adapts to this interface; to keep the base
/// layer dependency-free, generic adapter functions are used instead of
/// referencing component types directly.
pub trait TreeBehaviorNode {
    /// 节点稳定唯一 id。 / The node's stable unique id.
    fn id(&self) -> &str;
    /// 是否分支（可展开）。 / Whether the node is a branch (expandable).
    fn is_branch(&self) -> bool;
    /// 子节点。 / Child nodes.
    fn children(&self) -> &[Self]
    where
        Self: Sized;
    /// 首次进入状态时的默认展开值。 / Default expansion when first entering state.
    fn default_expanded(&self) -> bool {
        false
    }
}

/// 可见行：压平后的一个渲染单元。 / One visible row: a render unit after flattening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleRow<'a, N: TreeBehaviorNode> {
    /// 节点引用 / node reference
    pub node: &'a N,
    /// 缩进深度（根为 0） / indent depth (0 at root)
    pub depth: usize,
}

/// 树展开行为：展开集合 + 关闭淡出代际跟踪。
/// Tree-expansion behavior: the expansion set plus close-fadeout generation tracking.
#[derive(Clone, Debug, Default)]
pub struct TreeExpansion {
    /// 已展开节点 id。 / Expanded node ids.
    expanded: HashSet<String>,
    /// 正在淡出但仍需挂载的节点 id → 代际。 / Closing-but-still-mounted node ids mapped to generations.
    closing: HashMap<String, u64>,
    /// 全局代际计数；识别快速反向后的过期计时器。
    /// Global generation counter; identifies stale timers after fast reversal.
    serial: u64,
}

impl TreeExpansion {
    /// 从节点快照构造：收集 `default_expanded` 作为初始展开集合。
    /// Construct from a node snapshot: collects `default_expanded` into the
    /// initial expansion set.
    ///
    /// Params：
    /// - `items`（`&[N]`）：根节点 / root nodes
    #[must_use]
    pub fn from_items<N: TreeBehaviorNode>(items: &[N]) -> Self {
        let mut expansion = Self::default();
        collect_default_expanded(items, &mut expansion.expanded);
        expansion
    }

    /// 是否展开。 / Whether a node is expanded.
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    #[must_use]
    pub fn is_expanded(&self, id: &str) -> bool {
        self.expanded.contains(id)
    }

    /// 是否仍处于关闭淡出保留期。 / Whether a node is still retained for close fade-out.
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    #[must_use]
    pub fn is_closing(&self, id: &str) -> bool {
        self.closing.contains_key(id)
    }

    /// 子树是否应继续挂载（展开中或正在淡出）。
    /// Whether a subtree should stay mounted (expanded or fading out).
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    #[must_use]
    pub fn is_subtree_mounted(&self, id: &str) -> bool {
        self.is_expanded(id) || self.is_closing(id)
    }

    /// 设置展开状态；返回 `Some(generation)` 表示这是一次有效翻转，
    /// 调用方若为关闭方向应安排保留期计时器并在触发时比对代际。
    /// Set expansion; returns `Some(generation)` when this was an effective
    /// flip — the caller should schedule a retention timer for the closing
    /// direction and compare generations when it fires.
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    /// - `expanded`（`bool`）：目标展开状态 / target expansion
    pub fn set_expanded(&mut self, id: &str, expanded: bool) -> Option<u64> {
        if expanded {
            if self.expanded.insert(id.to_owned()) {
                self.closing.remove(id);
                self.serial += 1;
                return Some(self.serial);
            }
            return None;
        }
        if self.expanded.remove(id) {
            self.serial += 1;
            self.closing.insert(id.to_owned(), self.serial);
            return Some(self.serial);
        }
        None
    }

    /// 保留期计时器触发时调用：仅当代际仍新鲜才结束挂载。
    /// Call when a retention timer fires: unmounts only when the generation
    /// is still current.
    ///
    /// Params：
    /// - `id`（`&str`）：节点 id / node id
    /// - `generation`（`u64`）：翻转时记录的代际 / generation recorded at the flip
    ///
    /// 返回 / Returns: 是否真正结束了保留 / whether retention actually ended
    pub fn finish_closing(&mut self, id: &str, generation: u64) -> bool {
        if self.closing.get(id) == Some(&generation) {
            self.closing.remove(id);
            true
        } else {
            false
        }
    }

    /// 剪除快照中已不存在节点的展开/关闭残留。 / Prune expansion/closing
    /// state left behind by nodes no longer in the snapshot.
    ///
    /// Params：
    /// - `items`（`&[N]`）：当前节点快照 / current node snapshot
    pub fn prune<N: TreeBehaviorNode>(&mut self, items: &[N]) {
        self.expanded
            .retain(|id| find_node(items, id).is_some_and(TreeBehaviorNode::is_branch));
        self.closing.retain(|id, _| find_node(items, id).is_some());
    }

    /// 按当前展开状态把树压平为可见行序列（先序遍历）。
    /// Flatten the tree into a visible-row sequence per current expansion
    /// (pre-order traversal).
    ///
    /// Params：
    /// - `items`（`&[N]`）：根节点 / root nodes
    #[must_use]
    pub fn flatten<'a, N: TreeBehaviorNode>(&self, items: &'a [N]) -> Vec<VisibleRow<'a, N>> {
        let mut rows = Vec::new();
        self.flatten_into(items, 0, &mut rows);
        rows
    }

    /// 压平递归实现。 / Recursive flattening implementation.
    ///
    /// Params：
    /// - `items`（`&[N]`）：当前层节点 / nodes at this level
    /// - `depth`（`usize`）：当前深度 / current depth
    /// - `rows`（`&mut Vec<VisibleRow<'a, N>>`）：输出行 / output rows
    fn flatten_into<'a, N: TreeBehaviorNode>(
        &self,
        items: &'a [N],
        depth: usize,
        rows: &mut Vec<VisibleRow<'a, N>>,
    ) {
        for node in items {
            rows.push(VisibleRow { node, depth });
            if node.is_branch() && self.is_subtree_mounted(node.id()) {
                self.flatten_into(node.children(), depth + 1, rows);
            }
        }
    }
}

/// 在节点快照中按 id 深度优先查找。 / Depth-first lookup by id in a node snapshot.
///
/// Params：
/// - `items`（`&[N]`）：节点层 / node level
/// - `id`（`&str`）：目标 id / target id
#[must_use]
pub fn find_node<'a, N: TreeBehaviorNode>(items: &'a [N], id: &str) -> Option<&'a N> {
    for node in items {
        if node.id() == id {
            return Some(node);
        }
        if let Some(found) = find_node(node.children(), id) {
            return Some(found);
        }
    }
    None
}

/// 模块内便捷入口：收集默认展开。 / Module-internal convenience: collect
/// default expansion.
///
/// Params：
/// - `items`（`&[N]`）：节点层 / node level
/// - `out`（`&mut HashSet<String>`）：输出集合 / output set
fn collect_default_expanded<N: TreeBehaviorNode>(items: &[N], out: &mut HashSet<String>) {
    for node in items {
        if node.is_branch() && node.default_expanded() {
            out.insert(node.id().to_owned());
        }
        collect_default_expanded(node.children(), out);
    }
}

#[cfg(test)]
mod tests {
    use super::{TreeBehaviorNode, TreeExpansion, find_node};

    /// 测试用最小节点。 / Minimal test node.
    struct TestNode {
        id: &'static str,
        branch: bool,
        default_expanded: bool,
        children: Vec<TestNode>,
    }

    impl TestNode {
        fn leaf(id: &'static str) -> Self {
            Self {
                id,
                branch: false,
                default_expanded: false,
                children: Vec::new(),
            }
        }
        fn branch(id: &'static str, children: Vec<TestNode>) -> Self {
            Self {
                id,
                branch: true,
                default_expanded: false,
                children,
            }
        }
        fn expanded(mut self) -> Self {
            self.default_expanded = true;
            self
        }
    }

    impl TreeBehaviorNode for TestNode {
        fn id(&self) -> &str {
            self.id
        }
        fn is_branch(&self) -> bool {
            self.branch
        }
        fn children(&self) -> &[Self] {
            &self.children
        }
        fn default_expanded(&self) -> bool {
            self.default_expanded
        }
    }

    /// 默认展开收集与压平行序。 / Default-expansion collection and
    /// flattened row order.
    #[test]
    fn flatten_respects_expansion() {
        let tree = vec![
            TestNode::branch("a", vec![TestNode::leaf("a1")]).expanded(),
            TestNode::branch("b", vec![TestNode::leaf("b1")]),
        ];
        let expansion = TreeExpansion::from_items(&tree);
        assert!(expansion.is_expanded("a"));
        assert!(!expansion.is_expanded("b"));
        let rows = expansion.flatten(&tree);
        let ids: Vec<&str> = rows.iter().map(|row| row.node.id()).collect();
        assert_eq!(ids, vec!["a", "a1", "b"]);
        assert_eq!(rows[1].depth, 1);
    }

    /// 关闭后子树在保留期内仍然挂载，代际过期后结束。
    /// After closing, the subtree stays mounted during retention and ends
    /// once the generation goes stale.
    #[test]
    fn closing_retention_generation() {
        let tree = vec![TestNode::branch("a", vec![TestNode::leaf("a1")]).expanded()];
        let mut expansion = TreeExpansion::from_items(&tree);
        let generation = expansion.set_expanded("a", false).expect("flip reported");
        assert!(expansion.is_closing("a"));
        assert!(expansion.is_subtree_mounted("a"));
        // 过期代际不应结束保留 / stale generation must not end retention
        assert!(!expansion.finish_closing("a", generation + 1));
        assert!(expansion.finish_closing("a", generation));
        assert!(!expansion.is_subtree_mounted("a"));
    }

    /// 快速反向：关闭后立刻重开，旧计时器不得卸载子树。
    /// Fast reversal: reopening right after closing must keep the subtree
    /// mounted despite the stale timer.
    #[test]
    fn fast_reversal_invalidates_timer() {
        let tree = vec![TestNode::branch("a", vec![TestNode::leaf("a1")]).expanded()];
        let mut expansion = TreeExpansion::from_items(&tree);
        let close_gen = expansion.set_expanded("a", false).unwrap();
        expansion.set_expanded("a", true);
        assert!(!expansion.finish_closing("a", close_gen));
        assert!(expansion.is_subtree_mounted("a"));
    }

    /// 剪除移除节点的残留状态。 / Pruning drops state of removed nodes.
    #[test]
    fn prune_removes_stale_ids() {
        let tree = vec![TestNode::branch("a", vec![]).expanded()];
        let mut expansion = TreeExpansion::from_items(&tree);
        assert!(expansion.is_expanded("a"));
        expansion.prune::<TestNode>(&[]);
        assert!(!expansion.is_expanded("a"));
    }

    /// 深度优先查找命中嵌套节点。 / Depth-first lookup hits nested nodes.
    #[test]
    fn find_nested_node() {
        let tree = vec![TestNode::branch(
            "a",
            vec![TestNode::branch("b", vec![TestNode::leaf("c")])],
        )];
        assert_eq!(find_node(&tree, "c").map(|n| n.id()), Some("c"));
        assert!(find_node(&tree, "missing").is_none());
    }
}
