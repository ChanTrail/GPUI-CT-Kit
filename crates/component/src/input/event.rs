//! 输入框事件定义 / Input event definitions
//!
//! 本文件只定义 [`InputState`] 对外发出的事件枚举，并把该枚举接到
//! gpui 的实体事件系统；事件的产生时机由 `state/` 与 `view/` 中各自
//! 的单一职责模块决定。
//!
//! This file only defines the event enum emitted by [`InputState`] and
//! connects that enum to gpui's entity event system. The exact emission
//! timing is owned by the single-responsibility modules under `state/`
//! and `view/`.

use super::state::InputState;
use gpui::EventEmitter;

/// 输入框事件：订阅 [`InputState`] 实体后按枚举匹配处理。
/// Input events: subscribe to the [`InputState`] entity and match on
/// the enum.
///
/// 对齐 gpui-kit `InputEvent`（其 `PressEnter` 附带修饰键载荷；本实现
/// 单行输入只发裸回车，故无载荷）。 / Mirrors gpui-kit's `InputEvent`
/// (whose `PressEnter` carries modifier payloads; this single-line
/// implementation only reports bare Enter, hence no payload).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    /// 内容发生变化（每次编辑触发，含程序化 `set_value`）。
    /// The content changed (fires per edit, including programmatic
    /// `set_value`).
    Change,
    /// 输入框聚焦时按下回车。 / Enter was pressed while the input was focused.
    PressEnter,
    /// 输入框获得焦点。 / The input gained focus.
    Focus,
    /// 输入框失去焦点。 / The input lost focus.
    Blur,
}

impl EventEmitter<InputEvent> for InputState {}
