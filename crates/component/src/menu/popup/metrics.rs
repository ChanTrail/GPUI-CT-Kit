//! 菜单弹出面板度量 / Menu popup metrics
//!
//! 下拉面板与级联飞出共用的一组尺寸常量：面板宽度/圆角/内边距、条目
//! 高度/内边距、分隔线槽高/线宽、选中标记槽位、子菜单飞出宽度与指示
//! 图标尺寸。集中落位使面板装配（`panel.rs`）与条目渲染（`entry.rs`）
//! 共享同一套视觉度量，两处观感天然一致。 / The shared dimensions of
//! dropdown panels and cascade flyouts: panel width/radius/padding,
//! entry height/padding, separator slot/line metrics, the checkmark
//! slot, submenu flyout width and disclosure icon size. Centralizing
//! them lets panel assembly (`panel.rs`) and entry rendering
//! (`entry.rs`) share one set of visual metrics, keeping both views
//! naturally consistent.

/// 下拉面板宽度。 / Select panel width.
pub(super) const MENU_WIDTH: f32 = 220.0;
/// 菜单项高度。 / Menu item height.
pub(super) const MENU_ITEM_HEIGHT: f32 = 24.0;
/// 菜单项横向内边距。 / Menu item horizontal padding.
pub(super) const MENU_ITEM_PADDING_X: f32 = 10.0;
/// 下拉面板纵向内边距。 / Select panel vertical padding.
pub(super) const MENU_PANEL_PADDING_Y: f32 = 4.0;
/// 下拉面板圆角。 / Select panel corner radius.
pub(super) const MENU_PANEL_RADIUS: f32 = 6.0;
/// 分隔线槽高（含上下留白）。 / Separator slot height (including vertical whitespace).
pub(super) const MENU_SEPARATOR_HEIGHT: f32 = 6.0;
/// 分隔线线宽。 / Separator line thickness.
pub(super) const MENU_SEPARATOR_LINE: f32 = 1.0;
/// 子菜单展开指示图标尺寸。 / Submenu disclosure icon size.
pub(super) const SUBMENU_ICON_SIZE: f32 = 12.0;
/// 子菜单飞出面板宽度。 / Submenu flyout width.
pub(super) const SUBMENU_WIDTH: f32 = 200.0;
/// 选中标记槽宽（所有条目统一预留，无标记的条目保持文字对齐）。
/// Checkmark slot width (uniformly reserved on every entry so the text
/// of unchecked entries stays aligned).
pub(super) const CHECK_SLOT_WIDTH: f32 = 18.0;
/// 选中标记图标尺寸。 / Checkmark icon size.
pub(super) const CHECK_ICON_SIZE: f32 = 12.0;
