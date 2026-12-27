//! GPUI-CT-Kit umbrella 门面 / GPUI-CT-Kit umbrella facade
//!
//! 应用唯一需要的依赖。分层 re-export：
//! The only dependency applications need. Layered re-exports:
//!
//! - [`assets`]：lucide 图标名录与资产源 / lucide icon registry & asset source
//! - [`base`]：无样式行为层 / unstyled behavior layer
//! - [`component`]：styled 组件层 / styled component layer
//!
//! 常用类型扁平再导出到根；初始化聚合于 [`init`]。 / Frequently used
//! types are flatly re-exported at the root; initialization aggregates in
//! [`init`].
//!
//! 使用注意 / Usage notes:
//! 资产源 [`assets::KitAssets`] 必须在 `Application` 构造期安装
//! （`with_assets`），早于任何 `App` 存在，因此不在 `init` 职责内。
//! The asset source [`assets::KitAssets`] must be installed while the
//! `Application` is constructed (`with_assets`) — before any `App` exists —
//! so it is deliberately outside `init`'s responsibilities.

pub use gpui_ct_kit_assets as assets;
pub use gpui_ct_kit_base as base;
pub use gpui_ct_kit_component as component;

pub use component::{
    ActiveTheme, Button, ButtonVariant, ButtonVariants, Checkbox, Disableable, EmptyState, Input,
    InputEvent, InputState, NumberField, Panel, PercentPlacement, Progress, ProgressBar, Select,
    SelectEvent, SelectItem, SelectState, Selectable, Separator, Sizable, Size, Spinbox,
    SpinboxEvent, SpinboxState, Stepper, StepperEvent, StepperState, Theme, ThemeColor, ThemeMode,
    TimePicker, TimePickerEvent, TimePickerState, Titlebar, TitlebarCloseAction,
    TitlebarControlState, TitlebarControls, TitlebarTitleAlign, TreeList, TreeListEvent,
    TreeListState, TreeNode, TreeNodeCallback, fade_div, fade_div_ephemeral, observe_appearance,
};
pub use component::{
    DEFAULT_INDENT_WIDTH, DEFAULT_ROW_HEIGHT, DEFAULT_SPLITTER_SIZE, MENU_BAR_HEIGHT, MENU_EXIT_MS,
    MenuAction, MenuBar, MenuEntry, MenuPlacement, MenuSpec, MenuSubmenuToggle, MenuToggle,
    SPLITTER_HIT_SLOP, Split, SplitDirection, SplitRatioCallback, menu_dropdown,
};
pub use gpui_ct_kit_assets::{IconName, IconNamed, KitAssets};

/// 一键初始化：聚合各层 `init`。 / One-call initialization aggregating
/// every layer's `init`.
///
/// Params：
/// - `cx`（`&mut gpui::App`）：应用上下文 / app context
pub fn init(cx: &mut gpui::App) {
    gpui_ct_kit_base::init(cx);
    gpui_ct_kit_component::init(cx);
}
