//! WebAssembly 消费冒烟导出 / WebAssembly consumer-smoke exports
//!
//! 这些导出刻意只构造不依赖窗口、应用上下文或操作系统后端的值类型与
//! 纯逻辑结果。它们的价值在于迫使 Rust 链接器把 umbrella 门面及其三层
//! 库 crate 送入 wasm32 cdylib 产物，并让 wasm-bindgen 生成真实胶水；
//! Node 行为端 smoke 调用这些导出，确认产物可以实例化执行。 /
//! These exports deliberately construct only value types and pure-logic
//! results that need no window, application context or OS backend. Their
//! value is forcing the Rust linker to carry the umbrella facade and its
//! three library layers into a wasm32 cdylib, then letting wasm-bindgen
//! generate real glue; the Node-side smoke calls the exports and confirms
//! that the artifact instantiates and executes.

use gpui::{AssetSource, point, px};
use gpui_ct_kit::base::animation::FadeState;
use gpui_ct_kit::base::behavior::ClickCounter;
use gpui_ct_kit::base::input::{EditableTextHistory, HistoryKind};
use gpui_ct_kit::base::state::{RatioConstraints, clamp_ratio_for_length};
use gpui_ct_kit::{IconName, IconNamed, KitAssets, Theme, ThemeMode};
use std::time::Duration;
use wasm_bindgen::prelude::wasm_bindgen;

/// 验证 base 层纯比例数学生成并可执行。 / Verify that base-layer pure ratio
/// math is generated and executable.
///
/// Params：
/// - 无 / none
#[wasm_bindgen]
pub fn smoke_split_ratio() -> f32 {
    clamp_ratio_for_length(1.2, 200.0, RatioConstraints::default())
}

/// 验证依赖单调时钟的连击行为可在 Wasm 运行时执行。 / Verify that
/// click behavior depending on a monotonic clock executes in the Wasm runtime.
///
/// Params：
/// - 无 / none
#[wasm_bindgen]
pub fn smoke_click_counter_press() -> u32 {
    let mut counter = ClickCounter::default();
    counter.press(point(px(1.0), px(1.0)))
}

/// 验证动画持续状态使用的单调时钟可在 Wasm 运行时执行。 / Verify that
/// the monotonic clock used by persistent animation state executes in the
/// Wasm runtime.
///
/// Params：
/// - 无 / none
#[wasm_bindgen]
pub fn smoke_fade_state_clock() -> bool {
    let value = FadeState::hidden(Duration::from_millis(100)).value();
    (0.0..=1.0).contains(&value)
}

/// 验证输入历史归组时间戳可在 Wasm 运行时执行。 / Verify that input-history
/// grouping timestamps execute in the Wasm runtime.
///
/// Params：
/// - 无 / none
#[wasm_bindgen]
pub fn smoke_history_clock() -> bool {
    let mut history = EditableTextHistory::default();
    history.record(0..0, "", 1, 0.into());
    history.has_next(HistoryKind::Undo)
}

/// 验证 component 层主题值类型可在 Wasm 中构造。 / Verify that a
/// component-layer theme value can be constructed in Wasm.
///
/// Params：
/// - 无 / none
#[wasm_bindgen]
pub fn smoke_dark_theme_is_dark() -> bool {
    !Theme::new(ThemeMode::Dark).is_light()
}

/// 验证 assets 层类型化图标路径可跨 wasm-bindgen 返回。 / Verify that a
/// typed assets-layer icon path can be returned across wasm-bindgen.
///
/// Params：
/// - 无 / none
#[wasm_bindgen]
pub fn smoke_check_icon_path() -> String {
    IconNamed::path(IconName::Check).to_string()
}

/// 验证编译期内嵌 SVG 资产在 wasm32 链接产物中仍可读取。 / Verify that a
/// compile-time embedded SVG asset remains readable in the linked wasm32 artifact.
///
/// Params：
/// - 无 / none
#[wasm_bindgen]
pub fn smoke_embedded_check_svg_bytes() -> usize {
    KitAssets
        .load("icons/check.svg")
        .ok()
        .flatten()
        .map_or(0, |bytes| bytes.len())
}
