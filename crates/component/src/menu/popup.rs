//! 菜单下拉面板 / Menu dropdown panel
//!
//! 顶层菜单触发器正下方的下拉：动作项 + 分隔线 + 级联子菜单。子菜单
//! 以递归方式渲染：条目类型本身递归，任意深度级联共用同一套呈现与
//! 回调；展开状态是受控数据（`open_submenu`），悬停事件只向调用方
//! 状态机派发请求。面板只负责呈现与回调，打开状态与动作语义归调用方；
//! 淡出保留期（`open=false` 但仍挂载）内不接线任何事件，避免“正在
//! 消失”的菜单继续触发业务。
//!
//! The dropdown directly below a top-level trigger: action items plus
//! separators plus cascading submenus. Submenus render recursively — the
//! entry type itself is recursive, so arbitrary-depth cascading shares one
//! implementation of presentation and callbacks; expansion state is
//! controlled data (`open_submenu`) and hover events only dispatch
//! requests to the caller's state machine. The panel only renders and
//! reports; open state and action semantics belong to the caller. During
//! the fade-out retention period (`open=false` while still mounted) no
//! events are wired, so a disappearing menu cannot trigger business logic.
//!
//! 本文件只做模块装配与公共导出，不承载实现：尺寸度量常量位于
//! `metrics.rs`，悬停意图机制（代次+延迟派发）位于 `hover_intent.rs`，
//! 面板装配入口与定位模式位于 `panel.rs`，条目递归渲染与级联飞出
//! 位于 `entry.rs`。 / This file only assembles the modules and
//! re-exports the public API; it carries no implementation. The size
//! metric constants live in `metrics.rs`, the hover-intent mechanism
//! (generation plus delayed dispatch) lives in `hover_intent.rs`, the
//! panel assembly entry and placement mode live in `panel.rs`, and the
//! recursive entry rendering with cascade flyouts lives in `entry.rs`.

mod entry;
mod hover_intent;
mod metrics;
mod panel;

pub use panel::{MenuPlacement, menu_dropdown};
