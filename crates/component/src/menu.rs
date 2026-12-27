//! 窗内菜单栏组件装配 / In-window menu-bar component assembly
//!
//! 无边框窗口无法依赖 OS 菜单栏，因此提供自绘菜单栏：顶层触发器 +
//! 单层下拉面板。组件只负责呈现与回调，打开哪个菜单、点击后执行什么
//! 动作均由调用方状态机决定。本文件只做模块装配与公共导出：数据模型
//! 位于 `model.rs`，事件载荷位于 `events.rs`，组件本体位于
//! `menu_bar.rs`，下拉面板逻辑位于 `popup.rs`。
//!
//! Frameless windows cannot rely on an OS menu bar, so this assembly
//! exposes a custom one: top-level triggers plus a single-level dropdown.
//! The component only renders and reports callbacks; which menu is open
//! and what each action does belong to the caller's state machine. This
//! file only assembles the module and re-exports the API: the data model
//! lives in `model.rs`, event payloads in `events.rs`, the component
//! itself in `menu_bar.rs`, and the dropdown panel logic in `popup.rs`.

mod events;
mod menu_bar;
mod model;
mod popup;

pub use events::{
    MenuAction, MenuActionHandler, MenuSubmenuToggle, MenuSubmenuToggleHandler, MenuToggle,
    MenuToggleHandler,
};
pub use menu_bar::{MENU_BAR_HEIGHT, MENU_EXIT_MS, MenuBar};
pub use model::{MenuEntry, MenuSpec};
pub use popup::{MenuPlacement, menu_dropdown};
