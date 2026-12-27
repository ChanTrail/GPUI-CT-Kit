//! 树节点数据模型 / Tree-node data model
//!
//! [`TreeNode`] 是不可变渲染快照用的递归数据结构。节点 id 必须在整棵
//! 树内唯一；组件只保存 id 与展开/选中状态，不接管业务数据所有权。
//!
//! [`TreeNode`] is the recursive data structure used as an immutable render
//! snapshot. Node ids must be unique within the tree; the component stores
//! only ids plus expansion/selection state and does not take ownership of
//! business data semantics.

use gpui::SharedString;

/// 一个递归树节点。 / One recursive tree node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    /// 稳定唯一 id。 / Stable unique id.
    pub id: SharedString,
    /// 显示文本。 / Display label.
    pub label: SharedString,
    /// 可选文本图标（Emoji、单字符或字体 glyph）。
    /// Optional text icon (emoji, one character, or a font glyph).
    pub icon: Option<SharedString>,
    /// 子节点。 / Child nodes.
    pub children: Vec<TreeNode>,
    /// 显式分支标记（允许暂为空目录/异步分支）。 / Explicit branch marker (permits temporarily empty or async branches).
    pub branch: bool,
    /// 首次进入状态时的默认展开值。 / Default expansion when first entering state.
    pub default_expanded: bool,
    /// 是否禁用交互。 / Whether interaction is disabled.
    pub disabled: bool,
}

impl TreeNode {
    /// 创建叶节点。 / Create a leaf node.
    ///
    /// Params：
    /// - `id`（`impl Into<SharedString>`）：稳定唯一 id / stable unique id
    /// - `label`（`impl Into<SharedString>`）：显示文本 / display label
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            children: Vec::new(),
            branch: false,
            default_expanded: false,
            disabled: false,
        }
    }

    /// 创建带子节点的分支节点。 / Create a branch node with children.
    ///
    /// Params：
    /// - `id`（`impl Into<SharedString>`）：稳定唯一 id / stable unique id
    /// - `label`（`impl Into<SharedString>`）：显示文本 / display label
    /// - `children`（`Vec<TreeNode>`）：子节点 / child nodes
    pub fn branch(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        children: Vec<TreeNode>,
    ) -> Self {
        Self::new(id, label).as_branch().children(children)
    }

    /// 显式标记为分支；空目录也能绘制展开指示器。
    /// Explicitly mark as a branch so even an empty directory draws a disclosure indicator.
    pub fn as_branch(mut self) -> Self {
        self.branch = true;
        self
    }

    /// 设置子节点。 / Set child nodes.
    ///
    /// Params：
    /// - `children`（`Vec<TreeNode>`）：子节点 / child nodes
    pub fn children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    /// 追加一个子节点。 / Append one child node.
    ///
    /// Params：
    /// - `child`（`TreeNode`）：子节点 / child node
    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    /// 设置可选文本图标。 / Set the optional text icon.
    ///
    /// Params：
    /// - `icon`（`impl Into<SharedString>`）：图标文本 / icon text
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 设置首次展开默认值。 / Set the initial expansion default.
    ///
    /// Params：
    /// - `expanded`（`bool`）：是否默认展开 / whether initially expanded
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// 设置禁用态。 / Set the disabled state.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 是否为分支节点。 / Whether this is a branch node.
    pub fn is_branch(&self) -> bool {
        self.branch || !self.children.is_empty()
    }
}

/// 行为层适配：树展开状态机只需要 id/分支/子结构。
/// Behavior-layer adaptation: the tree-expansion state machine only needs
/// id/branch/children.
impl gpui_ct_kit_base::state::TreeBehaviorNode for TreeNode {
    /// 节点 id。 / Node id.
    fn id(&self) -> &str {
        self.id.as_ref()
    }

    /// 是否分支。 / Whether a branch.
    fn is_branch(&self) -> bool {
        TreeNode::is_branch(self)
    }

    /// 子节点。 / Child nodes.
    fn children(&self) -> &[Self] {
        &self.children
    }

    /// 默认展开值。 / Default expansion.
    fn default_expanded(&self) -> bool {
        self.default_expanded
    }
}

/// 递归查找节点。 / Recursively find a node.
///
/// Params：
/// - `nodes`（`&[TreeNode]`）：节点切片 / node slice
/// - `id`（`&str`）：目标 id / target id
pub(crate) fn find_node<'a>(nodes: &'a [TreeNode], id: &str) -> Option<&'a TreeNode> {
    nodes.iter().find_map(|node| {
        if node.id.as_ref() == id {
            Some(node)
        } else {
            find_node(&node.children, id)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{TreeNode, find_node};

    /// 验证显式空分支仍保持分支语义（异步目录/未读取文件夹）。
    /// Verify an explicit empty branch keeps branch semantics (async
    /// directories/unread folders).
    #[test]
    fn empty_explicit_branch_is_branch() {
        let node = TreeNode::branch("empty-dir", "Empty", Vec::new());
        assert!(node.is_branch());
        assert!(node.children.is_empty());
    }

    /// 验证递归查找能找到深层节点且不会因兄弟提前命中。
    /// Verify recursive lookup finds deep nodes without stopping at siblings.
    #[test]
    fn find_node_recurses_depth_first() {
        let tree = vec![
            TreeNode::new("a", "A"),
            TreeNode::branch("b", "B", vec![TreeNode::new("c", "C")]),
        ];
        assert_eq!(
            find_node(&tree, "c").map(|node| node.label.as_ref()),
            Some("C")
        );
        assert!(find_node(&tree, "missing").is_none());
    }
}
