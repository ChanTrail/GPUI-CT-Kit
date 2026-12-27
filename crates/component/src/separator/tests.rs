//! 分隔线配置模型单元测试 / Separator configuration-model unit tests
//!
//! 测试只验证方向构造、颜色覆盖与发丝厚度常量，不创建窗口。
//!
//! The tests only verify orientation construction, color overriding and
//! the hairline-thickness constant without creating a window.

use super::Separator;
use super::metrics::HAIRLINE;

/// 验证构造器的方向落位正确（横向/纵向互不串扰）。
/// Verify the constructors land on the right orientation
/// (horizontal/vertical never cross).
#[test]
fn constructors_set_orientation() {
    assert_eq!(Separator::horizontal().axis, gpui::Axis::Horizontal);
    assert_eq!(Separator::vertical().axis, gpui::Axis::Vertical);
}

/// 验证颜色覆盖链写入自定义颜色，缺省保持 `None`（渲染期回落
/// 主题边框令牌）。 / Verify the color chain records the custom
/// color while the default stays `None` (render falls back to the
/// theme border token).
#[test]
fn color_chain_records_override() {
    assert!(Separator::horizontal().color.is_none());
    let custom = gpui::transparent_black();
    let sep = Separator::vertical().color(custom);
    assert_eq!(sep.color, Some(custom));
}

/// 验证发丝厚度恒为 1 物理像素（hairline 语义不随缩放）。
/// Verify the hairline thickness stays 1 physical pixel
/// (hairline semantics never scale).
#[test]
fn hairline_is_one_physical_pixel() {
    assert_eq!(HAIRLINE, 1.0);
}
