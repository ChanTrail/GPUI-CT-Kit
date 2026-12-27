//! 按钮配置模型单元测试 / Button configuration-model unit tests
//!
//! 测试只验证链式配置与尺寸推导的内部契约，不创建窗口；交互行为
//! 仍由集成/实际窗口验证覆盖。
//!
//! The tests only verify the internal contract of fluent configuration
//! and size derivation without creating a window; interaction behavior
//! remains covered by integration or real-window verification.

use super::{Button, ButtonVariant, ButtonVariants};
use crate::theme::{Disableable, Selectable, Sizable, Size};

/// 验证变体链式接口按 gpui-kit 语义落位。
/// Verify the variant fluent interface lands per gpui-kit semantics.
#[test]
fn variant_chain_lands() {
    assert_eq!(Button::new("b").variant, ButtonVariant::Primary);
    assert_eq!(
        Button::new("b").secondary().variant,
        ButtonVariant::Secondary
    );
    assert_eq!(Button::new("b").outline().variant, ButtonVariant::Outline);
    assert_eq!(Button::new("b").ghost().variant, ButtonVariant::Ghost);
    assert_eq!(
        Button::new("b").destructive().variant,
        ButtonVariant::Destructive
    );
    assert_eq!(
        Button::new("b").ghost().primary().variant,
        ButtonVariant::Primary
    );
}

/// 验证共享 trait 的状态落位（禁用/选中/尺寸）。
/// Verify the shared-trait state placement (disabled/selected/size).
#[test]
fn shared_traits_land_state() {
    let button = Button::new("b").disabled(true).selected(true).small();
    assert!(button.disabled);
    assert!(button.is_selected());
    assert_eq!(button.size, Size::Small);
}

/// 验证图标尺寸覆盖链式落位且默认保持空值。 / Verify the icon-size
/// override lands fluently while the default remains unset.
#[test]
fn icon_size_override_lands() {
    assert!(Button::new("b").icon_size.is_none());
    assert_eq!(Button::new("b").icon_size(16.0).icon_size, Some(16.0));
}

/// 验证尺寸档位映射到标准控件高的比例刻度。
/// Verify size steps map onto the proportional scale of the standard
/// control height.
#[test]
fn size_steps_scale_control_height() {
    use crate::theme::tokens;
    assert_eq!(
        Button::new("b").medium().control_height(),
        tokens::CONTROL_HEIGHT
    );
    assert!(Button::new("b").xsmall().control_height() < tokens::CONTROL_HEIGHT);
    assert!(Button::new("b").large().control_height() > tokens::CONTROL_HEIGHT);
}
