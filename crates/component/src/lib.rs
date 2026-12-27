//! GPUI-CT-Kit styled 组件层 / GPUI-CT-Kit styled component layer
//!
//! gpui-kit 同款分层：本 crate 是「样式层」，全部视觉决策集中于此；
//! 行为内核（输入引擎、状态机、弹层几何、动画）来自
//! `gpui-ct-kit-base`，图标资产来自 `gpui-ct-kit-assets`。
//! The gpui-kit layering: this crate is the styled layer — every visual
//! decision lives here; behavior kernels (input engine, state machines,
//! popover geometry, animation) come from `gpui-ct-kit-base`, icon assets
//! from `gpui-ct-kit-assets`.
//!
//! 模块地图 / Module map:
//! - [`theme`]：颜色令牌、明暗模式、全局主题、尺寸排版、行为 trait /
//!   color tokens, light/dark modes, the global theme, sizing, behavior traits
//! - 基础组件 / basic components: [`button`] [`checkbox`] [`separator`]
//!   [`progress`] [`empty_state`] [`panel`] [`input`]
//! - 数值与选择 / numeric & selection: [`number_field`] [`spinbox`]
//!   [`stepper`] [`timepicker`] [`select`]
//! - 导航与布局 / navigation & layout: [`menu`] [`titlebar`] [`tree_list`]
//!   [`split`] [`fade`]

pub mod button;
pub mod checkbox;
pub mod empty_state;
pub mod fade;
pub mod image_viewer;
pub mod input;
pub mod menu;
pub mod number_field;
pub mod panel;
pub mod progress;
pub mod select;
pub mod separator;
pub mod spinbox;
pub mod split;
pub mod stepper;
pub mod theme;
pub mod timepicker;
pub mod titlebar;
pub mod tree_list;

pub use button::{Button, ButtonVariant, ButtonVariants};
pub use checkbox::Checkbox;
pub use empty_state::EmptyState;
pub use fade::{fade_div, fade_div_ephemeral};
pub use image_viewer::{
    IMAGE_MAX_ZOOM_PERCENT, IMAGE_MIN_ZOOM_PERCENT, IMAGE_ZOOM_STEP_PERCENT, ImageViewer,
    ImageViewerEvent, ImageViewerState,
};
pub use input::{Input, InputEvent, InputState};
pub use menu::{
    MENU_BAR_HEIGHT, MENU_EXIT_MS, MenuAction, MenuActionHandler, MenuBar, MenuEntry,
    MenuPlacement, MenuSpec, MenuSubmenuToggle, MenuSubmenuToggleHandler, MenuToggle,
    MenuToggleHandler, menu_dropdown,
};
pub use number_field::NumberField;
pub use panel::Panel;
pub use progress::{PercentPlacement, Progress, ProgressBar};
pub use select::{Select, SelectEvent, SelectItem, SelectState};
pub use separator::Separator;
pub use spinbox::{Spinbox, SpinboxEvent, SpinboxState};
pub use split::{
    DEFAULT_SPLITTER_SIZE, SPLITTER_HIT_SLOP, Split, SplitDirection, SplitRatioCallback,
};
pub use stepper::{Stepper, StepperEvent, StepperState};
pub use theme::{
    ActiveTheme, Disableable, Selectable, Sizable, Size, Theme, ThemeColor, ThemeMode,
    observe_appearance,
};
pub use timepicker::{TimePicker, TimePickerEvent, TimePickerState};
pub use titlebar::{
    Titlebar, TitlebarCloseAction, TitlebarControlState, TitlebarControls, TitlebarTitleAlign,
};
pub use tree_list::{
    DEFAULT_INDENT_WIDTH, DEFAULT_ROW_HEIGHT, TreeList, TreeListEvent, TreeListState, TreeNode,
    TreeNodeCallback,
};

/// 组件层初始化：注册主题观察与各组件动作。 / Component-layer
/// initialization: registers theme observation and per-component actions.
///
/// Params：
/// - `cx`（`&mut gpui::App`）：应用上下文 / app context
pub fn init(cx: &mut gpui::App) {
    input::init(cx);
}
