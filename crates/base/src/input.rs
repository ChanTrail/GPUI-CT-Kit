//! 文本编辑输入引擎 / Text-editing input engine
//!
//! 自 `gpui-ct-elements` 内化移植：基于 gpui-ce 输入组件设计、运行在
//! 上游 GPUI `WrappedLine` 文本布局 API 上的文本编辑元素。它补齐光标
//! 亲和性、多行命中测试、选区几何与编辑动作绑定，是 input/number_field
//! 等组件的行为内核。引擎不做任何视觉决策，只暴露几何与状态。
//! Internalized from `gpui-ct-elements`: a text-editing element designed
//! after gpui-ce's input components while running on upstream GPUI's
//! `WrappedLine` text-layout API. It supplies caret affinity, multi-line
//! hit testing, selection geometry and editing-action bindings — the
//! behavior kernel of input/number_field and friends. The engine makes no
//! visual decisions; it exposes geometry and state only.

pub mod actions;
mod caret;
mod compat;
mod element;
mod history;
mod layout;
mod state;
mod storage;

pub use caret::*;
pub use compat::*;
pub use element::*;
pub use history::{
    DEFAULT_GROUP_INTERVAL, EditableTextHistory, HistoryEntry, HistoryKind, MAX_HISTORY_LEN,
};
pub use state::*;
pub use storage::*;
