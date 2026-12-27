//! 输入框实体状态 / Input entity state
//!
//! gpui-kit 同款 [`InputState`] 模式：状态本身是实体（`cx.new` 创建），
//! 以组合方式内嵌 `gpui-ct-elements` 的 `EditableTextState` 编辑引擎实体。
//! 本文件按段组织该实体的全部实现：字段模型、构造、订阅接线、链式/
//! 运行期配置、文本读写、焦点适配与编辑键绑定注册。
//!
//! The gpui-kit-style [`InputState`] pattern: the state is itself an
//! entity (created with `cx.new`) and composes the `gpui-ct-elements`
//! `EditableTextState` editing-engine entity. This file organizes the
//! entity's whole implementation in sections: field model, construction,
//! subscription wiring, fluent/runtime configuration, text access, focus
//! adaptation and editing-key-binding registration.
//!
//! 为什么保留 stateful 实体 / Why a stateful entity is kept:
//! 文本编辑本质是跨帧 mutable 状态（光标、选区、IME 组合、撤销栈），
//! 纯受控组件无法在不复制引擎的情况下表达；本实体只是编辑引擎的
//! 轻量适配器，不引入额外生命周期复杂度。
//! Text editing is inherently cross-frame mutable state (caret,
//! selection, IME composition, undo stack); a purely controlled component
//! cannot express it without re-implementing the engine. This entity is
//! only a thin adapter over the editing engine and adds no lifecycle
//! complexity of its own.

use crate::input::event::InputEvent;
use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable, SharedString, Subscription,
    Window,
};
use gpui_ct_kit_base::input::{EditableTextState, StringStorage, TextChanged};

/// 单行文本输入框的状态实体。 / The state entity of the single-line text input.
///
/// 构造（gpui-kit 同款实体构造器 + 链式配置）：
/// Construction (gpui-kit-style entity constructor + fluent configuration):
///
/// ```ignore
/// let input = cx.new(|cx| {
///     InputState::new(window, cx)
///         .placeholder("mirror.example.com")
///         .default_value(&settings.mirror_url)
/// });
/// // 事件订阅 / event subscription:
/// cx.subscribe(&input, |this, state, event, cx| match event {
///     InputEvent::Change => {
///         let text = state.read(cx).value(cx);
///         // ...
///     }
///     InputEvent::PressEnter => { /* 提交 / submit */ }
///     InputEvent::Focus | InputEvent::Blur => {}
/// });
/// ```
pub struct InputState {
    /// 底层编辑引擎实体（光标/选区/IME/剪贴板/撤销重做/横向滚动）。
    /// The underlying editing-engine entity (caret/selection/IME/
    /// clipboard/undo-redo/horizontal scrolling).
    pub(super) editor: Entity<EditableTextState>,
    /// 引擎焦点句柄的缓存克隆（构造时取一次，避免渲染期读取引擎实体的
    /// 可重入风险）。 / A cached clone of the engine's focus handle (taken
    /// once at construction, avoiding reentrancy risks of reading the
    /// engine entity during render).
    pub(super) focus_handle: FocusHandle,
    /// 占位文本（内容为空时显示）。 / Placeholder text (shown when empty).
    pub(super) placeholder: SharedString,
    /// 禁用态（禁用渲染静态文本镜像、整体半透明且无交互）。
    /// Disabled state (renders a static text mirror at half opacity with
    /// no interaction).
    pub(super) disabled: bool,
    /// 焦点跟踪标志（由窗口焦点事件维护，供焦点环与 `is_focused` 使用）。
    /// Focus tracking flag (maintained by window focus events, backing
    /// the focus ring and `is_focused`).
    pub(super) focused: bool,
    /// 待落地的初始文本：`.default_value()` 是纯链式方法（拿不到 cx），
    /// 文本实体化推迟到 [`crate::Input`] 首次渲染时完成
    /// （gpui-kit 对 cx 依赖型初始化亦采用同款推迟，见其 `_pending_update`）。
    /// The pending initial text: `.default_value()` is a pure chain method
    /// (without cx access), so materializing the text into the engine is
    /// deferred to the first render of [`crate::Input`]
    /// (gpui-kit defers cx-dependent initialization the same way — see
    /// its `_pending_update`).
    pub(super) pending_default_value: Option<SharedString>,
    /// 订阅保活：引擎 `TextChanged` 转发 + 窗口焦点/失焦监听。
    /// Subscription keepalive: engine `TextChanged` forwarding plus
    /// window focus/blur listeners.
    pub(super) _subscriptions: Vec<Subscription>,
}

impl InputState {
    /// 创建输入框状态（空内容）。必须经 `cx.new(|cx| InputState::new(window, cx))`
    /// 包装为实体使用；`window` 用于注册焦点/失焦监听。
    /// Create the input state (empty content). Must be wrapped into an
    /// entity via `cx.new(|cx| InputState::new(window, cx))`; `window` is
    /// needed to register the focus/blur listeners.
    ///
    /// Params：
    /// - `window`（`&mut Window`）：窗口上下文（焦点监听注册需要） / window context (for focus-listener registration)
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // 编辑引擎实体：空存储起步，初始文本由 `.default_value()` 推迟落地。
        // The editing-engine entity: starts with empty storage; initial
        // text is materialized later by `.default_value()`.
        let editor = cx.new(|ecx| EditableTextState::new(StringStorage::default(), ecx));
        // 焦点句柄缓存克隆：渲染期/事件期查询焦点不再触碰引擎实体。
        // Cached focus-handle clone: focus queries during render/dispatch
        // never touch the engine entity again.
        let focus_handle = editor.read(cx).focus_handle(cx);
        let subscriptions = wire(&editor, &focus_handle, window, cx);

        Self {
            editor,
            focus_handle,
            placeholder: SharedString::default(),
            disabled: false,
            focused: false,
            pending_default_value: None,
            _subscriptions: subscriptions,
        }
    }
}

/// 接线编辑引擎与窗口焦点订阅。 / Wire editing-engine and window-focus subscriptions.
///
/// Params：
/// - `editor`（`&Entity<EditableTextState>`）：底层编辑引擎实体 / underlying editing-engine entity
/// - `focus_handle`（`&FocusHandle`）：缓存焦点句柄 / cached focus handle
/// - `window`（`&mut Window`）：窗口上下文 / window context
/// - `cx`（`&mut Context<InputState>`）：输入框状态实体上下文 / input state entity context
pub(super) fn wire(
    editor: &Entity<EditableTextState>,
    focus_handle: &FocusHandle,
    window: &mut Window,
    cx: &mut Context<InputState>,
) -> Vec<Subscription> {
    let mut subscriptions = Vec::new();
    // 引擎内容变化 → InputEvent::Change 转发；cx.notify() 使读取
    // InputState 的宿主视图随文本长度等派生 UI 一并重绘。
    // Engine content changes → forwarded as InputEvent::Change;
    // cx.notify() repaints host views reading InputState for
    // text-length-dependent UI.
    subscriptions.push(
        cx.subscribe(editor, |_state, _editor, _: &TextChanged, cx| {
            cx.emit(InputEvent::Change);
            cx.notify();
        }),
    );
    // 窗口焦点事件 → 焦点跟踪标志 + InputEvent::Focus/Blur。
    // Window focus events → focus tracking flag + InputEvent::Focus/Blur.
    subscriptions.push(cx.on_focus(focus_handle, window, |state, _window, cx| {
        state.focused = true;
        cx.emit(InputEvent::Focus);
        cx.notify();
    }));
    subscriptions.push(cx.on_blur(focus_handle, window, |state, _window, cx| {
        state.focused = false;
        cx.emit(InputEvent::Blur);
        cx.notify();
    }));
    subscriptions
}

impl InputState {
    /// 设置占位文本（内容为空时以弱化色显示）。纯链式配置，仅可在
    /// 构造期消费。
    /// Set the placeholder text (shown in muted color when empty). A pure
    /// configuration chain, consumable only during construction.
    ///
    /// Params：
    /// - `placeholder`（`impl Into<SharedString>`）：占位文本 / placeholder text
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// 设置禁用态。纯链式配置，仅可在构造期消费；运行期切换见
    /// [`InputState::set_disabled`]。
    /// Set the disabled state. A pure configuration chain, consumable only
    /// during construction; see [`InputState::set_disabled`] for runtime
    /// toggling.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 当前是否禁用。 / Whether currently disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// 运行期切换禁用态并重绘。禁用后输入框从交互树消失（静态文本镜像），
    /// 已持焦时焦点随之释放。
    /// Toggle the disabled state at runtime and repaint. Once disabled the
    /// input leaves the interaction tree (static text mirror), and focus
    /// is released if it was held.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled == disabled {
            return;
        }
        self.disabled = disabled;
        cx.notify();
    }

    /// 当前占位文本。 / The current placeholder text.
    pub fn placeholder_text(&self) -> &SharedString {
        &self.placeholder
    }

    /// 运行期替换占位文本并重绘。 / Replace the placeholder at runtime and repaint.
    ///
    /// Params：
    /// - `placeholder`（`impl Into<SharedString>`）：新的占位文本 / new placeholder text
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }
}

impl InputState {
    /// 设置初始文本。纯链式配置，仅可在构造期消费：文本落地推迟到
    /// 首次渲染（见字段 `pending_default_value` 的说明）；落地前
    /// [`InputState::value`] 也直接返回该值。
    /// Set the initial text. A pure configuration chain, consumable only
    /// during construction: materialization is deferred to the first
    /// render (see the `pending_default_value` field); before that,
    /// [`InputState::value`] already reports this value.
    ///
    /// Params：
    /// - `value`（`impl Into<SharedString>`）：初始文本 / initial text
    #[must_use]
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.pending_default_value = Some(value.into());
        self
    }

    /// 读取当前全文本。 / Read the current full text.
    ///
    /// Params：
    /// - `cx`（`&App`）：应用上下文 / app context
    pub fn value(&self, cx: &App) -> String {
        // 初始文本未落地时以配置值为准（落地后引擎即权威）。
        // Before the initial text lands, the configured value is
        // authoritative (afterwards the engine is).
        if let Some(pending) = &self.pending_default_value {
            return pending.to_string();
        }
        self.editor.read(cx).as_str().to_string()
    }

    /// 程序化替换全文本（如目录选择器回填）。触发一次
    /// [`crate::InputEvent::Change`]，调用方无需手动同步派生状态。
    /// Programmatically replace the full text (e.g. backfilling a
    /// directory-picker result). Emits one
    /// [`crate::InputEvent::Change`], so callers need no
    /// manual derived-state synchronization.
    ///
    /// Params：
    /// - `value`（`impl Into<String>`）：新的全文本 / new full text
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.pending_default_value = None;
        let value = value.into();
        self.editor
            .update(cx, |editor, ecx| editor.emplace(&value, ecx));
    }

    /// 底层编辑引擎实体（呈现侧装配可编辑元素需要）。
    /// The underlying editing-engine entity (needed by the presentation
    /// side to assemble the editable element).
    pub(crate) fn editor(&self) -> &Entity<EditableTextState> {
        &self.editor
    }

    /// 落地待定的初始文本（幂等：仅首次调用生效）。由
    /// [`crate::Input`] 在首次渲染时调用——链式配置拿不到 cx，
    /// 实体化只能推迟到首个有 cx 的时机（gpui-kit 同款推迟）。
    /// Materialize the pending initial text (idempotent: only the first
    /// call has an effect). Invoked by [`crate::Input`] on its
    /// first render — the chain method has no cx access, so materialization
    /// is deferred to the first cx-bearing opportunity (the same deferral
    /// gpui-kit uses).
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub(crate) fn apply_pending_default_value(&mut self, cx: &mut Context<Self>) {
        if let Some(value) = self.pending_default_value.take() {
            self.editor
                .update(cx, |editor, ecx| editor.emplace(&value, ecx));
        }
    }
}

impl InputState {
    /// 当前是否持有焦点（由窗口焦点事件跟踪维护）。
    /// Whether the input currently holds focus (tracked from window focus
    /// events).
    pub fn is_focused(&self) -> bool {
        self.focused
    }
}

impl Focusable for InputState {
    /// 返回缓存的焦点句柄（`Entity<InputState>` 亦经 blanket impl 获得
    /// `focus_handle(cx)`，调用方可直接 `.focus(window, cx)` 编程聚焦）。
    /// Return the cached focus handle (`Entity<InputState>` also gains
    /// `focus_handle(cx)` through the blanket impl, so callers can
    /// `.focus(window, cx)` to focus programmatically).
    ///
    /// Params：
    /// - `_`（`&App`）：应用上下文（未使用，句柄已缓存） / app context (unused — the handle is cached)
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// 注册输入框编辑键绑定（退格/方向键/全选/剪贴板/撤销重做等）。
/// 应用启动时必须调用一次；测试中以 `cx.update(init)` 注册。
/// Register the input's editing key bindings (Backspace/arrows/
/// select-all/clipboard/undo-redo etc.). Must be called once at
/// application startup; tests register it via `cx.update(init)`.
///
/// Params：
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn init(cx: &mut App) {
    gpui_ct_kit_base::input::actions::init(cx);
}
