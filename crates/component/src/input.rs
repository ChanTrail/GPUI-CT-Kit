//! 单行文本输入框组件装配 / Single-line text input component assembly
//!
//! gpui-kit 同款两段式架构：[`InputState`] 是实体状态（文本/光标/
//! 配置 + [`InputEvent`] 事件订阅），[`Input`] 是 [`gpui::RenderOnce`]
//! 呈现（只读状态、装配边框/焦点环/占位/禁用镜像）。编辑行为由
//! `gpui-ct-elements` 的 `EditableTextState` 引擎内嵌完成，与旧 ui crate
//! 输入框同一套用户可见行为。
//!
//! The gpui-kit two-piece architecture: [`InputState`] is the entity
//! state (text/caret/configuration plus the [`InputEvent`] subscription
//! stream) and [`Input`] is the [`gpui::RenderOnce`] presentation
//! (reading state only, assembling frame/focus-ring/placeholder/disabled
//! mirror). The editing behavior is embedded through the `gpui-ct-elements`
//! compatibility layer's `EditableTextState` engine — the same user-visible behavior as the
//! legacy ui crate input.
//!
//! 本文件只做模块装配与公共导出：事件定义位于 `event.rs`，实体状态
//! 位于 `state.rs`，呈现配置模型位于 `model.rs`，共享 trait 位于
//! `traits.rs`，内部度量位于 `metrics.rs`，几何推导位于
//! `geometry.rs`，呈现实现位于 `view.rs`。 / This file only assembles
//! modules and re-exports the public API: event definitions live in
//! `event.rs`, the entity state in `state.rs`, the presentation
//! configuration model in `model.rs`, shared traits in `traits.rs`,
//! internal metrics in `metrics.rs`, geometry derivation in
//! `geometry.rs`, and the presentation implementation in `view.rs`.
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
//!
//! 用法 / Usage：
//! ```ignore
//! // 视图构造 / view construction:
//! let input = cx.new(|cx| InputState::new(window, cx).placeholder("host"));
//! cx.subscribe(&input, |this, state, event, cx| {
//!     if let InputEvent::Change = event {
//!         this.text = state.read(cx).value(cx);
//!     }
//! }).detach();
//! // 渲染 / render:
//! Input::new(&input).flex_1()
//! ```

mod event;
mod geometry;
mod metrics;
mod model;
mod state;
mod traits;
mod view;

pub use event::InputEvent;
pub use model::Input;
pub use state::{InputState, init};
