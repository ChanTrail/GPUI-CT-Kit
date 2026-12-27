//! 复选框内部度量与资产 / Checkbox internal metrics and assets
//!
//! 本文件只存放复选盒几何常量与编译期内嵌的对勾字节。复选框有意
//! 不经运行期资产系统取对勾，保证资产注册之前也能渲染；资产文件
//! 仍与 `assets/icons/check.svg` 保持同一来源。
//!
//! This file only stores the checkbox geometry constants and the
//! compile-time embedded checkmark bytes. The checkbox intentionally
//! bypasses the runtime asset system for its checkmark so it can render
//! before asset registration, while the asset file still shares the same
//! source as `assets/icons/check.svg`.

/// 方盒尺寸（基准像素）。 / Box size (base pixels).
pub(super) const BOX_SIZE: f32 = 16.0;
/// 标签与方盒间距（基准像素）。 / Gap between box and label (base pixels).
pub(super) const BOX_GAP: f32 = 7.0;
/// 行高（对齐旧版 25px 控件行，基准像素）。
/// Row height (the legacy 25px control row, base pixels).
pub(super) const ROW_HEIGHT: f32 = 25.0;
/// 方盒圆角（基准像素）。 / Box corner radius (base pixels).
pub(super) const BOX_RADIUS: f32 = 3.0;
/// 对勾图标尺寸（基准像素）。 / Checkmark icon size (base pixels).
pub(super) const CHECK_ICON_SIZE: f32 = 11.0;

/// 对勾图标 svg 字节（lucide `check` 图标，与资产系统内嵌的
/// `assets/icons/check.svg` 同一文件；笔画色 `currentColor`，渲染时
/// 取元素文字颜色）。复选框不走资产系统，保证注册资产之前也能渲染。
/// Checkmark svg bytes (the lucide `check` icon — the same file as the
/// asset system's `assets/icons/check.svg`; strokes use `currentColor`,
/// resolved from the element's text color at paint time). The checkbox
/// bypasses the asset system so it renders even before asset registration.
pub(super) const CHECK_SVG: &[u8] = gpui_ct_kit_assets::IconName::Check.svg().as_bytes();
