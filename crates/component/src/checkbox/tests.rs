//! 复选框配置模型单元测试 / Checkbox configuration-model unit tests
//!
//! 测试只验证资产完整性、受控链式写入与 `Selectable` 别名契约；
//! 鼠标交互在 `interactive_tests.rs` 中单独覆盖。
//!
//! The tests only verify asset integrity, controlled fluent writes and
//! the `Selectable` alias contract; mouse interaction is covered separately
//! in `interactive_tests.rs`.

use super::Checkbox;
use super::metrics::CHECK_SVG;
use crate::theme::{Disableable, Selectable};

/// 验证对勾 svg 资产内容完整（lucide `check` 的路径数据在位——
/// 与旧版资产逐字节一致的文件副本，防止后续误编辑破坏视觉等价）。
/// Verify the checkmark asset is intact (the lucide `check` path data
/// is present — the file is a byte-identical copy of the legacy asset,
/// and this guards visual equivalence against accidental edits).
#[test]
fn check_svg_asset_is_intact() {
    let text =
        std::str::from_utf8(CHECK_SVG).expect("svg 应为合法 UTF-8 / svg must be valid UTF-8");
    assert!(text.starts_with("<svg"));
    assert!(text.contains("stroke=\"currentColor\""));
    assert!(text.contains("M20 6 9 17l-5-5"));
}

/// 验证勾选态经由 [`Selectable`] 别名双向一致。
/// Verify the checked state round-trips through the [`Selectable`] alias.
#[test]
fn selectable_aliases_checked() {
    let checkbox = Checkbox::new("probe").selected(true);
    assert!(checkbox.is_selected());

    let checkbox = Checkbox::new("probe").checked(true).selected(false);
    assert!(!checkbox.is_selected());
}

/// 验证链式构建的状态落点（checked/label/disabled）。
/// Verify the fluent chain lands its state (checked/label/disabled).
#[test]
fn fluent_chain_lands_state() {
    let checkbox = Checkbox::new("probe")
        .checked(true)
        .label("标签")
        .disabled(true);
    assert!(checkbox.checked);
    assert!(checkbox.disabled);
    assert_eq!(checkbox.label.as_deref(), Some("标签"));
}
