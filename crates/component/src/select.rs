//! 下拉选择控件装配 / Select select control assembly
//!
//! 触发器按钮（当前值+▼）+ 浮层列表的形态。闭合语义：选择即关闭、
//! 点击外部关闭（`on_mouse_down_out` 原生能力，无需背景捕获层）、
//! 重复点击触发器 toggle。选择变化经 [`SelectEvent::Changed`] 事件
//! 外发——调用方用 `cx.subscribe` 接联动逻辑。 / A trigger button
//! (current value + ▼) plus a floating list. Dismissal semantics:
//! selection closes, outside clicks close (the native
//! `on_mouse_down_out` capability — no backdrop layer needed), repeated
//! trigger clicks toggle. Selection changes emit
//! [`SelectEvent::Changed`] — callers wire linkage logic through
//! `cx.subscribe`.
//!
//! 浮层定位采用触发器内嵌绝对定位（`relative` 容器 + `absolute` 下拉
//! 层）——不涉窗口级坐标，天然跟随布局；z 序靠渲染顺序保证（浮层
//! 最后渲染压在后续行上方，同层叠放在 gpui 即后渲染者居上）。 /
//! The floating list positions itself inside the trigger (`relative`
//! container + `absolute` select) — no window-level coordinates
//! involved, so it follows layout naturally; z-order is guaranteed by
//! render order (the list renders last, and later-rendered siblings
//! paint on top in gpui).
//!
//! 本文件只做模块装配与公共导出，不承载实现：候选模型、事件与状态
//! 实体位于 `state.rs`，共享 trait 落位位于 `traits.rs`，
//! [`gpui::RenderOnce`] 呈现位于 `view.rs`，浮层面板构造位于
//! `popup.rs`，鼠标交互测试位于 `tests.rs`。 / This file only
//! assembles modules and re-exports the public API; it carries no
//! implementation. The candidate model, events and the state entity
//! live in `state.rs`, shared-trait placement lives in `traits.rs`,
//! the [`gpui::RenderOnce`] presentation lives in `view.rs`, the
//! overlay panel construction lives in `popup.rs`, and the mouse
//! interaction tests live in `tests.rs`.

mod popup;
mod state;
mod traits;
mod view;

#[cfg(test)]
mod tests;

pub use state::{SelectEvent, SelectItem, SelectState};
pub use view::Select;
