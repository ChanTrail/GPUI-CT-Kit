//! 树列表故事 / Tree-list story
//!
//! 递归节点、默认展开、选中/打开事件回读。 / Recursive nodes, default
//! expansion, selection/open event readback.

use gpui::{App, Context, Entity, Render, SharedString, Window, div, prelude::*};
use gpui_ct_kit::component::ActiveTheme;
use gpui_ct_kit::{TreeList, TreeListEvent, TreeListState, TreeNode};

use super::{make_story, page, section};

/// 树故事视图。 / Tree story view.
pub struct TreeStory {
    /// 树状态 / tree state
    tree: Entity<TreeListState>,
    /// 事件回显 / event echo
    echo: SharedString,
    /// 事件订阅保活 / event-subscription keepalive
    _subscriptions: Vec<gpui::Subscription>,
}

/// 演示树数据。 / Demo tree data.
fn demo_tree() -> Vec<TreeNode> {
    vec![
        TreeNode::branch(
            "src",
            "src",
            vec![
                TreeNode::branch(
                    "components",
                    "components",
                    vec![
                        TreeNode::new("button", "button.rs"),
                        TreeNode::new("input", "input.rs"),
                    ],
                )
                .expanded(true),
                TreeNode::new("lib", "lib.rs"),
            ],
        )
        .expanded(true),
        TreeNode::branch("assets", "assets", vec![TreeNode::new("icons", "icons/")]),
        TreeNode::new("cargo", "Cargo.toml"),
    ]
}

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, cx| {
        let tree = cx.new(|_| TreeListState::new(demo_tree()));
        let subscriptions = vec![
            cx.subscribe(&tree, |this: &mut TreeStory, _state, event, cx| {
                match event {
                    TreeListEvent::Selected(id) => this.echo = format!("selected: {id}").into(),
                    TreeListEvent::Opened(id) => this.echo = format!("opened: {id}").into(),
                    TreeListEvent::ExpansionChanged(id, expanded) => {
                        this.echo = format!("expansion: {id} → {expanded}").into();
                    }
                    TreeListEvent::SelectionCleared => this.echo = "selection cleared".into(),
                }
                cx.notify();
            }),
        ];
        TreeStory {
            tree,
            echo: "events echo here".into(),
            _subscriptions: subscriptions,
        }
    })
}

impl Render for TreeStory {
    /// 渲染树示例。 / Render the tree sample.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors: gpui_ct_kit::ThemeColor = **cx.theme();
        page()
            .child(section("Project tree"))
            .child(div().w_72().child(TreeList::new(&self.tree)))
            .child(
                div()
                    .text_sm()
                    .text_color(colors.muted_foreground)
                    .child(self.echo.clone()),
            )
    }
}
