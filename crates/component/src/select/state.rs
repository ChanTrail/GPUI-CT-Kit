//! 下拉状态实体与事件 / Select state entity and events
//!
//! [`SelectState`] 是实体状态：候选集合、当前选中、浮层开闭与占位
//! 文本自持，选择变化经 [`SelectEvent::Changed`] 外发——调用方用
//! `cx.subscribe` 接联动逻辑。`toggle`/`close`/`choose` 为组件内
//! 部状态机操作，仅呈现层（`view.rs`/`popup.rs`）可触达。 /
//! [`SelectState`] is the entity state: the candidate set, current
//! selection, overlay open flag and placeholder text are self-held,
//! and selection changes emit [`SelectEvent::Changed`] — callers
//! wire linkage logic through `cx.subscribe`. `toggle`/`close`/`choose`
//! are the component-internal state-machine operations, reachable only
//! from the presentation layer (`view.rs`/`popup.rs`).

use gpui::{Context, EventEmitter, SharedString};

/// 下拉项 / Select item
#[derive(Debug, Clone)]
pub struct SelectItem {
    /// 稳定标识（业务侧回读用）/ Stable slug (read back by the business side)
    pub id: SharedString,
    /// 显示文本 / Display label
    pub label: SharedString,
}

/// 下拉事件 / Select event
#[derive(Debug, Clone)]
pub enum SelectEvent {
    /// 选择已变化（载荷为新项 id）/ Selection changed (payload is the new item id)
    Changed(SharedString),
}

/// 下拉状态实体 / Select state entity
pub struct SelectState {
    /// 全部候选 / All candidates
    pub(super) items: Vec<SelectItem>,
    /// 当前选中 id（None=未选择——触发器显示占位）/ Currently
    /// selected id (None = unselected — the trigger shows a placeholder)
    pub(super) selected: Option<SharedString>,
    /// 浮层展开 / Floating list open
    pub(super) open: bool,
    /// 占位文本（未选择时）/ Placeholder text (when unselected)
    pub(super) placeholder: SharedString,
    /// 外部关闭的按下位置（toggle 竞态抑制槽）/ press position of the
    /// last outside dismissal (toggle race-suppression slot)
    ///
    /// 捕获阶段的外部关闭与目标阶段的触发器 toggle 会在同一次按下中
    /// 先后执行（触发器位于浮层外）：close 先把 open 翻 false，toggle
    /// 再翻回 true——开态点击触发器永远不收起。close 时记录按下位置，
    /// toggle 在相同位置（同一事件的 capture/target 传递相同坐标）时
    /// 抑制并消费；落在别处的残留永不匹配，天然无害。 / the capture-phase
    /// outside close and the target-phase trigger toggle both fire within
    /// a single press (the trigger sits outside the overlay): close flips
    /// open to false first, then toggle flips it back to true — clicking
    /// the trigger while open never collapses. Recording the press position
    /// at close lets toggle suppress itself at the same position (capture
    /// and target legs of one event carry identical coordinates) and consume
    /// the slot; residue recorded elsewhere never matches, so it is harmless.
    pub(super) suppress_toggle_at: Option<gpui::Point<gpui::Pixels>>,
}

impl EventEmitter<SelectEvent> for SelectState {}

impl SelectState {
    /// 构造状态 / Construct state
    ///
    /// Params：
    /// - `items`：`Vec<SelectItem>` 候选列表 / candidate list
    /// - `selected`：`Option<SharedString>` 初始选中 id / initially selected id
    /// - `placeholder`：SharedString 未选占位 / unselected placeholder
    pub fn new(
        items: Vec<SelectItem>,
        selected: Option<SharedString>,
        placeholder: SharedString,
    ) -> Self {
        Self {
            items,
            selected,
            open: false,
            placeholder,
            suppress_toggle_at: None,
        }
    }

    /// 当前选中 id / Current selected id
    pub fn selected(&self) -> Option<&SharedString> {
        self.selected.as_ref()
    }

    /// 浮层是否展开 / Whether the floating list is open
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// 程序化设置选中（不发事件——编辑器初始化回填用；用户点击路径
    /// 才发事件）/ Programmatic selection (emits no event — used for
    /// editor initialization backfill; only user clicks emit)
    ///
    /// Params：
    /// - `id`：`impl Into<SharedString>` 目标项 id / target item id
    /// - `cx`：`&mut Context<Self>` 上下文 / context
    pub fn set_selected(&mut self, id: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.selected = Some(id.into());
        cx.notify();
    }

    /// 整体替换候选集合并重置选中（编码器切换等方言变化场景——
    /// 旧候选集语义整体失效时用）/ Replace the whole candidate set
    /// and reset the selection (for dialect-shift scenarios like codec
    /// switches — when the old candidate set's semantics expire
    /// wholesale)
    ///
    /// Params：
    /// - `items`：`Vec<SelectItem>` 新候选 / new candidates
    /// - `selected`：`Option<SharedString>` 新选中 / new selection
    /// - `cx`：`&mut Context<Self>` 上下文 / context
    pub fn replace_items(
        &mut self,
        items: Vec<SelectItem>,
        selected: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.items = items;
        self.selected = selected;
        self.open = false;
        cx.notify();
    }

    /// 切换浮层 / Toggle the floating list
    pub(super) fn toggle(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        cx.notify();
    }

    /// 关闭浮层。 / Close the floating list.
    ///
    /// 宿主在卸载包含触发器的面板、虚拟化滚动或Escape分层时也需要主动
    /// 关闭浮层；该行为只属于状态收敛，不会伪造用户选择事件。 / hosts
    /// also need to close the overlay actively when unmounting the panel
    /// containing its trigger, virtualising a scroll row or digesting an
    /// Escape layer; this is state convergence only and never fabricates a
    /// user-selection event.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            cx.notify();
        }
    }

    /// 选中项并关闭+发事件 / Select an item, close and emit
    pub(super) fn choose(&mut self, id: SharedString, cx: &mut Context<Self>) {
        self.selected = Some(id.clone());
        self.open = false;
        cx.emit(SelectEvent::Changed(id));
        cx.notify();
    }
}
