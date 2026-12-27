//! 标题栏窗口控制图标字节 / Titlebar window-control icon bytes
//!
//! 窗口控制按钮（最小化/最大化/还原/关闭）的 svg 字节在编译期经
//! `include_bytes!` 内嵌，渲染时经 GPUI-CT [`gpui::Svg::data`] 直接
//! 解码，**不经资产系统**——标题栏是窗口核心铬件，必须在资产注册
//! 之前/缺失时也能正确绘制，且任何使用方不会漏配资产导致铬件空白。
//! 文件与 `primitives/assets/icons/` 中同名资产同源（lucide 图标），
//! 此处独立内嵌是有意的自包含取舍而非疏漏。
//!
//! The svg bytes of the window-control buttons (minimize/maximize/
//! restore/close) are embedded at compile time via `include_bytes!`
//! and decoded directly through GPUI-CT's [`gpui::Svg::data`] at render
//! time, **bypassing the asset system** — the titlebar is core window
//! chrome and must paint correctly before/without asset registration,
//! and no consumer can misconfigure assets into blank chrome. The files
//! share their lucide sources with the same-named assets in
//! `primitives/assets/icons/`; embedding them independently here is a
//! deliberate self-containment trade-off, not an oversight.

/// 最小化按钮图标字节（lucide `minus`）。 / Minimize button icon bytes (lucide `minus`).
pub(crate) const TITLEBAR_ICON_MINUS: &[u8] = include_bytes!("icons/minus.svg");
/// 最大化按钮图标字节（lucide `square`）。 / Maximize button icon bytes (lucide `square`).
pub(crate) const TITLEBAR_ICON_SQUARE: &[u8] = include_bytes!("icons/square.svg");
/// 还原按钮图标字节（lucide `restore`——最大化后取消最大化的双框图标）。
/// Restore button icon bytes (lucide `restore` — the overlapping-squares
/// glyph shown while maximized).
pub(crate) const TITLEBAR_ICON_RESTORE: &[u8] = include_bytes!("icons/restore.svg");
/// 关闭按钮图标字节（lucide `x`）。 / Close button icon bytes (lucide `x`).
pub(crate) const TITLEBAR_ICON_CLOSE: &[u8] = include_bytes!("icons/x.svg");

#[cfg(test)]
mod tests {
    use super::{
        TITLEBAR_ICON_CLOSE, TITLEBAR_ICON_MINUS, TITLEBAR_ICON_RESTORE, TITLEBAR_ICON_SQUARE,
    };

    /// 验证四个窗口控制图标字节均为合法 svg 文本且非空。
    /// Verify all four window-control icons are non-empty valid svg text.
    #[test]
    fn control_icons_are_valid_svgs() {
        for (name, bytes) in [
            ("minus", TITLEBAR_ICON_MINUS),
            ("square", TITLEBAR_ICON_SQUARE),
            ("restore", TITLEBAR_ICON_RESTORE),
            ("close", TITLEBAR_ICON_CLOSE),
        ] {
            assert!(!bytes.is_empty(), "{name} icon must not be empty");
            let text = std::str::from_utf8(bytes).expect("svg 应为合法 UTF-8 / svg must be utf-8");
            assert!(
                text.contains("<svg"),
                "{name} should look like an SVG document"
            );
            assert!(
                text.contains("stroke=\"currentColor\""),
                "{name} should use currentColor strokes"
            );
        }
    }
}
