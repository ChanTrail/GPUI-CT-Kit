//! 进度条原语 / Progress bar primitive
//!
//! gpui-kit 同款形态：[`ProgressBar`] 实现 [`RenderOnce`]，在调用方
//! `render` 中直接链式构造；配色全部在 `render` 内经 `cx.theme()`
//! 读取（secondary 轨道 + primary 填充，与旧实现逐色一致）；尺寸
//! 档位经共享 trait [`Sizable`] 暴露（高度 xs 4 / sm 6 / md 8 /
//! lg 10 / 精确像素），实现 [`Styled`] 故可直接链 `.w()` /
//! `.flex_1()` 等样式方法覆盖默认的满宽。
//!
//! The gpui-kit shape: [`ProgressBar`] implements [`RenderOnce`] and is
//! built fluently inside the caller's `render`; colors are read via
//! `cx.theme()` during render (a `secondary` track + `primary` fill,
//! color-identical to the old implementation); size steps come through
//! the shared [`Sizable`] trait (heights xs 4 / sm 6 / md 8 / lg 10 /
//! exact pixels); it implements [`Styled`] so `.w()` / `.flex_1()` etc.
//! can override the default full width inline.
//!
//! 语义要点 / semantics notes:
//!
//! - 进度值为 0.0–1.0 的分数（对齐旧实现的 `fraction` 语义），
//!   未设置（`None`）表示未知进度——空轨道，与旧实现一致
//!   the progress value is a 0.0–1.0 fraction (the old implementation's
//!   `fraction` semantics); unset (`None`) means unknown progress — an
//!   empty track, same as the old implementation
//! - 轨道/填充缺省为胶囊圆角；[`ProgressBar::radius_percent`] 按标准
//!   控件高解析百分比（与卡片同一约定）
//!   track/fill default to capsule corners;
//!   [`ProgressBar::radius_percent`] resolves a percentage against the
//!   standard control height (same convention as the card)
//!
//! 用法 / Usage：
//! ```ignore
//! ProgressBar::new("download").value(0.42)
//! ProgressBar::new("encode").value(0.8).small().flex_1()
//! ```

use crate::theme::tokens;
use crate::theme::{ActiveTheme, Sizable, Size};
use gpui::prelude::*;
use gpui::{App, ElementId, StyleRefinement, Styled, Window, div, relative};

/// 超小档条高（基准像素）。 / Extra-small bar height (base pixels).
const HEIGHT_XSMALL: f32 = 4.0;
/// 小档条高（基准像素）。 / Small bar height (base pixels).
const HEIGHT_SMALL: f32 = 6.0;
/// 中档条高（基准像素，缺省——与旧实现默认条高 8 一致）。
/// Medium bar height (base pixels, the default — same as the old
/// implementation's default bar height of 8).
const HEIGHT_MEDIUM: f32 = 8.0;
/// 大档条高（基准像素）。 / Large bar height (base pixels).
const HEIGHT_LARGE: f32 = 10.0;

/// 圆角百分比按标准控件高 [`tokens::CONTROL_HEIGHT`] 换算为绝对像素
/// （`50.0` → 20.5）：同一参数在所有组件上呈现同一视觉半径；负值/NaN
/// 视为 0。与旧 `ui::common::radius` 的解析逐像素一致。
/// Resolve a radius percentage into absolute pixels against the standard
/// control height [`tokens::CONTROL_HEIGHT`] (`50.0` → 20.5): one
/// parameter renders one identical visual radius on every component;
/// negative/NaN count as 0. Pixel-identical to the old
/// `ui::common::radius` resolution.
///
/// Params：
/// - `percent`（`f32`）：圆角百分比（`50.0` = 50%） / radius percentage (`50.0` = 50%)
fn radius_percent_to_px(percent: f32) -> f32 {
    if percent.is_finite() && percent > 0.0 {
        percent / 100.0 * tokens::CONTROL_HEIGHT
    } else {
        0.0
    }
}

/// 进度条原语（确定型条形）。 / Progress bar primitive (determinate bar).
///
/// 宽度缺省满宽（`.w_full()`）；在横向 flex 行内需要让位给行内元素
/// （如右侧百分比文本）时经 [`Styled`] 链 `.flex_1()` 覆盖。
/// The width defaults to full (`.w_full()`); inside a horizontal flex
/// row that must yield to inline elements (e.g. a percentage text on the
/// right), override with `.flex_1()` through the [`Styled`] chain.
#[derive(IntoElement)]
pub struct ProgressBar {
    /// 元素 id（挂载于轨道，供元素状态/跨帧身份使用）。
    /// Element id (attached to the track for element state / cross-frame identity).
    id: ElementId,
    /// 样式覆盖（[`Styled`] 链写入）。 / Style overrides (written by the [`Styled`] chain).
    style: StyleRefinement,
    /// 进度分数 0.0–1.0；`None` 表示未知（空轨道）。
    /// Progress fraction 0.0–1.0; `None` for unknown (empty track).
    value: Option<f32>,
    /// 尺寸档位（决定条高）。 / Size step (drives the bar height).
    size: Size,
    /// 圆角百分比（`None` 走胶囊全圆角）。 / Radius percentage (`None` means capsule).
    radius_percent: Option<f32>,
}

impl ProgressBar {
    /// 创建进度条（仅元素 id；其余全部链式指定）。
    /// Create a progress bar (element id only; everything else is chained).
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：元素 id / element id
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            value: None,
            size: Size::default(),
            radius_percent: None,
        }
    }

    /// 设置进度分数（0.0–1.0，越界钳制；不调用则保持未知——空轨道）。
    /// Set the progress fraction (0.0–1.0, clamped; when never called the
    /// bar stays unknown — an empty track).
    ///
    /// Params：
    /// - `value`（`f32`）：进度分数 / progress fraction
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value.clamp(0.0, 1.0));
        self
    }

    /// 圆角百分比（按标准控件高 [`tokens::CONTROL_HEIGHT`] 解析为绝对
    /// 像素；不设走胶囊全圆角）。
    /// Radius percentage (resolved to absolute pixels against the
    /// standard control height [`tokens::CONTROL_HEIGHT`]; capsule when
    /// unset).
    ///
    /// Params：
    /// - `percent`（`f32`）：圆角百分比（`50.0` = 50%） / radius percentage (`50.0` = 50%)
    #[must_use]
    pub fn radius_percent(mut self, percent: f32) -> Self {
        self.radius_percent = Some(percent);
        self
    }

    /// 解析尺寸档位为条高（基准像素）。
    /// Resolve the size step into a bar height (base pixels).
    fn bar_height(&self) -> f32 {
        match self.size {
            Size::XSmall => HEIGHT_XSMALL,
            Size::Small => HEIGHT_SMALL,
            Size::Medium => HEIGHT_MEDIUM,
            Size::Large => HEIGHT_LARGE,
            Size::Size(px) => f32::from(px),
        }
    }
}

impl Sizable for ProgressBar {
    /// 设置尺寸档位。 / Set the size step.
    ///
    /// Params：
    /// - `size`（`impl Into<Size>`）：尺寸档位 / size step
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for ProgressBar {
    /// 暴露样式覆盖存储（`.w()` / `.flex_1()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.w()` / `.flex_1()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressBar {
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let height = tokens::ui_rem(self.bar_height());
        let fraction = self.value.unwrap_or(0.0);
        // 轨道/填充同圆角：显式百分比按标准控件高解析，否则胶囊全圆角
        // （与旧实现逐像素一致）。 / Track and fill share one radius: an
        // explicit percentage resolves against the standard control
        // height, otherwise the capsule full roundness applies
        // (pixel-identical to the old implementation).
        let radius_percent = self.radius_percent;
        let track = div()
            .id(self.id)
            .w_full()
            .h(height)
            .bg(theme.secondary)
            .overflow_hidden();
        // 先落圆角再链填充：两条元素（轨道/填充）圆角同源。
        // Apply the radius before chaining the fill: both elements
        // (track/fill) share the same radius source.
        let track = match radius_percent {
            Some(percent) => track.rounded(tokens::ui_rem(radius_percent_to_px(percent))),
            None => track.rounded_full(),
        };
        let fill = div().h_full().w(relative(fraction)).bg(theme.primary);
        let fill = match radius_percent {
            Some(percent) => fill.rounded(tokens::ui_rem(radius_percent_to_px(percent))),
            None => fill.rounded_full(),
        };
        // 调用方样式覆盖最后应用（宽度/高度等可整体推翻默认）。
        // Caller style refinement applies last (width/height etc. can
        // override the defaults wholesale).
        track.child(fill).refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::{HEIGHT_LARGE, HEIGHT_MEDIUM, HEIGHT_SMALL, HEIGHT_XSMALL, ProgressBar};
    use crate::theme::{Sizable, Size};
    use gpui::px;

    /// 验证进度分数越界钳制到 0.0–1.0（与旧实现 `set_fraction` 的
    /// 钳制语义一致）。 / Verify out-of-range fractions clamp into
    /// 0.0–1.0 (same clamping semantics as the old implementation's
    /// `set_fraction`).
    #[test]
    fn value_clamps_into_unit_range() {
        assert_eq!(ProgressBar::new("p").value(0.42).value, Some(0.42));
        assert_eq!(ProgressBar::new("p").value(1.5).value, Some(1.0));
        assert_eq!(ProgressBar::new("p").value(-0.5).value, Some(0.0));
    }

    /// 验证缺省进度为未知（`None`——空轨道）。 / Verify the default
    /// progress is unknown (`None` — empty track).
    #[test]
    fn default_value_is_unknown() {
        assert_eq!(ProgressBar::new("p").value, None);
    }

    /// 验证尺寸档位映射：xs 4 / sm 6 / md 8 / lg 10 / 精确像素，
    /// 中档缺省 8 与旧实现默认条高一致。 / Verify the size-step
    /// mapping: xs 4 / sm 6 / md 8 / lg 10 / exact pixels; the medium
    /// default of 8 matches the old implementation's default bar height.
    #[test]
    fn size_steps_map_to_bar_heights() {
        assert_eq!(ProgressBar::new("p").xsmall().bar_height(), HEIGHT_XSMALL);
        assert_eq!(ProgressBar::new("p").small().bar_height(), HEIGHT_SMALL);
        assert_eq!(ProgressBar::new("p").bar_height(), HEIGHT_MEDIUM);
        assert_eq!(ProgressBar::new("p").large().bar_height(), HEIGHT_LARGE);
        assert_eq!(ProgressBar::new("p").with_size(px(20.)).bar_height(), 20.0);
        assert_eq!(HEIGHT_MEDIUM, 8.0);
    }

    /// 验证自定义尺寸落入 `Size::Size` 档位。 / Verify custom sizes
    /// land in the `Size::Size` step.
    #[test]
    fn custom_size_records_exact_pixels() {
        let bar = ProgressBar::new("p").with_size(Size::Size(px(12.)));
        assert_eq!(bar.size, Size::Size(px(12.)));
    }
}
