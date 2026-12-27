//! 树列表呈现组件 / Tree-list presentation component
//!
//! 本文件只做递归呈现与输入接线；展开状态迁移在 `state.rs`，节点模型
//! 在 `node.rs`。子树容器始终通过共享 `fade_div` 弹簧控制透明度，折叠
//! 时由状态层保留一小段挂载时间完成淡出后再卸载。
//!
//! This file performs recursive presentation and input wiring only;
//! expansion transitions live in `state.rs` and the node model in
//! `node.rs`. Subtree containers always use the shared `fade_div` spring
//! for opacity, while the state layer keeps a collapsing subtree mounted
//! briefly so it can fade out before unmounting.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, Entity, IntoElement, MouseButton, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, svg,
};

use crate::fade::fade_div_ephemeral;

use crate::theme::ActiveTheme;
use crate::theme::tokens;

use super::node::TreeNode;
use super::state::TreeListState;
use gpui_ct_kit_assets::IconName;

/// 默认行高（基准像素）。 / Default row height in base pixels.
pub const DEFAULT_ROW_HEIGHT: f32 = 28.0;
/// 默认单层缩进宽度（基准像素）。 / Default indent width per depth in base pixels.
pub const DEFAULT_INDENT_WIDTH: f32 = 16.0;

/// 树节点点击回调。 / Tree-node click callback.
pub type TreeNodeCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// 提取统一鼠标/键盘/触摸点击次数。 / Extract the unified mouse/keyboard/touch click count.
///
/// Params：
/// - `event`（`&ClickEvent`）：通用点击事件 / generic click event
fn click_count(event: &ClickEvent) -> usize {
    match event {
        ClickEvent::Mouse(mouse) => mouse.down.click_count.max(1),
        ClickEvent::Keyboard(_) => 1,
        ClickEvent::Touch(touch) => touch.tap_count.max(1),
    }
}

/// 可复用递归树列表。 / Reusable recursive tree list.
///
/// 组件是受控状态实体 + 无状态视图的组合：宿主持有
/// [`Entity<TreeListState>`]，本组件只负责渲染和把点击写回实体。
/// / The component combines a controlled state entity with a stateless
/// view: the host owns [`Entity<TreeListState>`], while this component
/// renders it and writes clicks back into the entity.
#[derive(IntoElement)]
pub struct TreeList {
    /// 根元素 id。 / Root element id.
    id: ElementId,
    /// 跨帧状态实体。 / Cross-frame state entity.
    state: Entity<TreeListState>,
    /// 外部样式增量。 / External style refinement.
    style: StyleRefinement,
    /// 行高（基准像素）。 / Row height in base pixels.
    row_height: f32,
    /// 每层缩进宽度（基准像素）。 / Indent width per depth in base pixels.
    indent_width: f32,
    /// 是否绘制层级引导线。 / Whether hierarchy guide lines are drawn.
    show_guides: bool,
    /// 单击选择回调。 / Single-click selection callback.
    on_select: Option<TreeNodeCallback>,
    /// 双击打开回调。 / Double-click open callback.
    on_open: Option<TreeNodeCallback>,
}

impl TreeList {
    /// 创建树列表视图。 / Create a tree-list view.
    ///
    /// Params：
    /// - `state`（`&Entity<TreeListState>`）：跨帧状态实体 / cross-frame state entity
    pub fn new(state: &Entity<TreeListState>) -> Self {
        Self {
            id: ElementId::from(format!("tree-list-{}", state.entity_id())),
            state: state.clone(),
            style: StyleRefinement::default(),
            row_height: DEFAULT_ROW_HEIGHT,
            indent_width: DEFAULT_INDENT_WIDTH,
            show_guides: true,
            on_select: None,
            on_open: None,
        }
    }

    /// 覆盖根元素 id。多个树同时存在且节点 id 重叠时必须保证根 id 唯一。
    /// Override the root element id. It must be unique when several trees
    /// coexist and node ids overlap.
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：根元素 id / root element id
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// 设置行高（基准像素）。 / Set row height in base pixels.
    ///
    /// Params：
    /// - `height`（`f32`）：行高 / row height
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height.max(18.0);
        self
    }

    /// 设置单层缩进宽度（基准像素）。 / Set indent width per depth in base pixels.
    ///
    /// Params：
    /// - `width`（`f32`）：缩进宽度 / indent width
    pub fn indent_width(mut self, width: f32) -> Self {
        self.indent_width = width.max(4.0);
        self
    }

    /// 设置是否绘制层级引导线。 / Set whether hierarchy guide lines are drawn.
    ///
    /// Params：
    /// - `show`（`bool`）：是否显示 / whether to show
    pub fn guides(mut self, show: bool) -> Self {
        self.show_guides = show;
        self
    }

    /// 注册单击选择回调。 / Register the single-click selection callback.
    ///
    /// Params：
    /// - `callback`（`impl Fn(&SharedString, &mut Window, &mut App) + 'static`）：节点回调 / node callback
    pub fn on_select(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }

    /// 注册双击打开回调。 / Register the double-click open callback.
    ///
    /// Params：
    /// - `callback`（`impl Fn(&SharedString, &mut Window, &mut App) + 'static`）：节点回调 / node callback
    pub fn on_open(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open = Some(Rc::new(callback));
        self
    }
}

impl Styled for TreeList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TreeList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let background = cx.theme().background;
        let mut body = div()
            .id((self.id.clone(), "scroll"))
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .py(tokens::ui_rem(4.0));
        // 读取引用贯穿递归构建，避免每帧深克隆整棵树；闭包仍克隆
        // `Entity` 句柄（低开销的引用计数句柄），而不是节点数据。
        // Hold the read reference throughout recursive construction to avoid
        // deep-cloning the whole tree every frame; closures still clone the
        // cheap reference-counted `Entity` handle, not node data.
        let state_snapshot = self.state.read(cx);
        for node in state_snapshot.items() {
            body = body.child(render_node(
                self.id.clone(),
                state_snapshot,
                self.state.clone(),
                node,
                0,
                self.row_height,
                self.indent_width,
                self.show_guides,
                self.on_select.clone(),
                self.on_open.clone(),
                cx,
            ));
        }

        // 产品决策：树不再自带边框与圆角——嵌进面板时外框线会与面板
        // 自身的皮肤边界叠加成"全是分割线"的噪音视觉；需要边框的场景
        // 可由使用方在外层包一层容器。滚动裁剪仍由 overflow_hidden 承担。
        // Product decision: the tree no longer carries its own border or
        // rounding — embedded in a panel, the frame line stacks with the
        // panel's own skin edge into noisy "separator lines everywhere";
        // consumers needing a frame can wrap the tree in their own
        // container. Scroll clipping is still handled by overflow_hidden.
        div()
            .id(self.id.clone())
            .size_full()
            .min_h_0()
            .bg(background)
            .overflow_hidden()
            .child(body)
            .refine_style(&self.style)
    }
}

/// 递归渲染一个节点及其子树。 / Recursively render one node and its subtree.
///
/// Params：
/// - `tree_id`（`ElementId`）：树根元素 id / tree root element id
/// - `snapshot`（`&TreeListState`）：当前帧只读状态快照 / read-only state snapshot for this frame
/// - `state`（`Entity<TreeListState>`）：树状态实体（事件闭包使用） / tree state entity (used by event closures)
/// - `node`（`&TreeNode`）：当前节点 / current node
/// - `depth`（`usize`）：缩进深度 / indentation depth
/// - `row_height`（`f32`）：行高 / row height
/// - `indent_width`（`f32`）：单层缩进宽度 / indent width per depth
/// - `show_guides`（`bool`）：是否绘制引导线 / whether guide lines are drawn
/// - `on_select`（`Option<TreeNodeCallback>`）：单击回调 / single-click callback
/// - `on_open`（`Option<TreeNodeCallback>`）：双击回调 / double-click callback
/// - `cx`（`&App`）：应用上下文 / app context
#[allow(clippy::too_many_arguments)]
fn render_node(
    tree_id: ElementId,
    snapshot: &TreeListState,
    state: Entity<TreeListState>,
    node: &TreeNode,
    depth: usize,
    row_height: f32,
    indent_width: f32,
    show_guides: bool,
    on_select: Option<TreeNodeCallback>,
    on_open: Option<TreeNodeCallback>,
    cx: &App,
) -> AnyElement {
    let id = node.id.clone();
    let selected = snapshot.selected.as_ref() == Some(&id);
    let expanded = snapshot.is_expanded(id.as_ref());
    let mounted = snapshot.is_subtree_mounted(id.as_ref());
    let branch = node.is_branch();
    let foreground = if selected {
        cx.theme().accent_foreground
    } else {
        cx.theme().foreground
    };
    let muted = cx.theme().muted_foreground;
    let accent = cx.theme().accent;
    let hover = cx.theme().muted;
    let border = cx.theme().border;

    let mut row = div()
        .id((tree_id.clone(), format!("row-{id}")))
        .flex_none()
        .h(tokens::ui_rem(row_height))
        .w_full()
        .flex()
        .items_center()
        .gap(tokens::ui_rem(5.0))
        .pl(tokens::ui_rem(6.0 + depth as f32 * indent_width))
        .pr(tokens::ui_rem(8.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
        .text_color(foreground)
        .when(selected, |element| element.bg(accent))
        .when(!selected && !node.disabled, |element| {
            element.hover(move |style| style.bg(hover))
        })
        .when(node.disabled, |element| element.opacity(0.45))
        .when(branch, |element| {
            element.font_weight(tokens::TEXT_WEIGHT_MEDIUM)
        });

    row = row.child(render_disclosure(
        tree_id.clone(),
        state.clone(),
        id.clone(),
        branch,
        expanded,
        node.disabled,
    ));

    if let Some(icon) = node.icon.as_ref() {
        row = row.child(
            div()
                .w(tokens::ui_rem(16.0))
                .flex_none()
                .text_center()
                .text_color(if selected { foreground } else { muted })
                .child(icon.clone()),
        );
    }
    row = row.child(
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .child(node.label.clone()),
    );

    if !node.disabled {
        let click_state = state.clone();
        let click_id = id.clone();
        let select_callback = on_select.clone();
        let open_callback = on_open.clone();
        row = row
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, window, _cx| {
                window.prevent_default();
            })
            .on_click(move |event: &ClickEvent, window, cx| {
                let count = click_count(event);
                click_state.update(cx, |state, cx| {
                    state.handle_click(click_id.clone(), count, cx);
                });
                if count >= 2 {
                    if let Some(callback) = open_callback.as_ref() {
                        callback(&click_id, window, cx);
                    }
                } else if let Some(callback) = select_callback.as_ref() {
                    callback(&click_id, window, cx);
                }
            });
    }

    let mut container = div().flex_none().w_full().flex().flex_col().child(row);
    if branch && mounted {
        let mut children = div().flex_none().w_full().flex().flex_col();
        if show_guides {
            children = children
                .ml(tokens::ui_rem(15.0 + depth as f32 * indent_width))
                .border_l_1()
                .border_color(border.opacity(0.45));
        }
        for child in &node.children {
            children = children.child(render_node(
                tree_id.clone(),
                snapshot,
                state.clone(),
                child,
                depth + 1,
                row_height,
                indent_width,
                show_guides,
                on_select.clone(),
                on_open.clone(),
                cx,
            ));
        }
        // 子树按需挂载/卸载，必须用 ephemeral 变体：首次展开从 0 透明度
        // 起步形成真实淡入；折叠期间状态层保持挂载，目标转为 0 形成淡出。
        // Subtrees mount/unmount on demand, so the ephemeral variant is
        // required: first expansion starts at opacity 0 for a real fade-in;
        // while collapsing the state layer keeps it mounted and the target
        // becomes 0 for a fade-out.
        container = container.child(fade_div_ephemeral(
            (tree_id.clone(), format!("children-{id}")),
            expanded,
            children,
        ));
    }
    container.into_any_element()
}

/// 渲染展开/折叠指示器。叶节点渲染同宽占位，保证文字基线对齐。
/// Render the expansion disclosure indicator. Leaf nodes render an equal-width
/// spacer so text baselines remain aligned.
///
/// Params：
/// - `tree_id`（`ElementId`）：树根元素 id / tree root element id
/// - `state`（`Entity<TreeListState>`）：树状态实体 / tree state entity
/// - `id`（`SharedString`）：节点 id / node id
/// - `branch`（`bool`）：是否分支 / whether this is a branch
/// - `expanded`（`bool`）：是否展开 / whether expanded
/// - `disabled`（`bool`）：是否禁用 / whether disabled
fn render_disclosure(
    tree_id: ElementId,
    state: Entity<TreeListState>,
    id: SharedString,
    branch: bool,
    expanded: bool,
    disabled: bool,
) -> AnyElement {
    if !branch {
        return div().w(tokens::ui_rem(16.0)).flex_none().into_any_element();
    }
    let mut indicator = div()
        .id((tree_id, format!("toggle-{id}")))
        .w(tokens::ui_rem(16.0))
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        // 展开指示统一使用 lucide chevron，而不是依赖字体私有区/几何符号。
        // Disclosure indicators consistently use lucide chevrons instead of
        // font-dependent geometric glyphs.
        .child(
            svg()
                .path(if expanded {
                    IconName::ChevronDown.path()
                } else {
                    IconName::ChevronRight.path()
                })
                .size(tokens::ui_rem(14.0)),
        );
    if !disabled {
        indicator = indicator
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_, _window, cx| {
                cx.stop_propagation();
                state.update(cx, |state, cx| {
                    state.toggle_expanded(id.clone(), cx);
                });
            });
    }
    indicator.into_any_element()
}
