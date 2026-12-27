//! 进度组合件 / Progress composite
//!
//! 下载/转码进度的标准组合：标题行（条左上）+ 进度条行（百分比可选
//! 条右侧同行）+ 文本行（左下自定义文本 + 右下可选百分比）+ 可选
//! 取消行（右对齐红色警告按钮）。布局与配色逐项对齐旧
//! `ui::common::progress` 弹窗的内容区；窗口外壳（标题栏/模态属主/
//! 跨线程轮询）属应用层装配，不在组件库范围。
//!
//! The standard composition for download/transcode progress: a heading
//! row (above the bar) + the progress-bar row (percentage optionally
//! inline at the bar's right) + a caption row (bottom-left custom text +
//! optional bottom-right percentage) + an optional cancel row (a
//! right-aligned destructive button). Layout and colors line up
//! item-for-item with the content area of the old
//! `ui::common::progress` dialog; the window shell (titlebar / modal
//! ownership / cross-thread polling) is application-level assembly and
//! out of the component library's scope.
//!
//! 受控语义 / controlled semantics:
//!
//! - 进度/标题/文本全部由调用方逐帧传入，组件不持有状态
//!   progress/heading/caption are all passed in by the caller every
//!   frame; the component holds no state
//! - 取消按钮点击仅触发 [`Progress::on_cancel`] 回调——中止管线由
//!   调用方负责；已请求取消的灰显由调用方以
//!   [`Progress::cancel_disabled`] 驱动
//!   clicking cancel only fires the [`Progress::on_cancel`] callback —
//!   aborting the pipeline is the caller's job; the greyed-out
//!   already-cancelled look is driven by the caller through
//!   [`Progress::cancel_disabled`]
//!
//! 用法 / Usage：
//! ```ignore
//! Progress::new("install-progress")
//!     .value(0.42)
//!     .heading("正在下载 FFmpeg…")
//!     .caption("83 MB / 198 MB · 15 MB/s")
//!     .percent(PercentPlacement::BottomRight)
//!     .cancel("取消")
//!     .on_cancel(cx.listener(|this, _, _, _| this.abort_install()))
//! ```

use super::bar::ProgressBar;
use crate::theme::tokens;
use crate::theme::{ActiveTheme, Disableable, Sizable, Size};
use crate::{Button, ButtonVariants};
use gpui::prelude::*;
use gpui::{App, ClickEvent, ElementId, SharedString, StyleRefinement, Styled, Window, div};
use std::sync::Arc;

/// 行间距（基准像素，对齐旧实现内容列 gap 12）。
/// Row gap (base pixels, matching the old implementation's content-column gap of 12).
const ROW_GAP: f32 = 12.0;
/// 进度条行内间距（条与右侧百分比，基准像素）。
/// Inner gap of the bar row (bar to inline percentage, base pixels).
const BAR_ROW_GAP: f32 = 10.0;
/// 百分比/左下文本字号（基准像素）。 / Percentage/caption text size (base pixels).
const CAPTION_TEXT_SIZE: f32 = 11.0;

/// 百分比显示位置。 / Percentage placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PercentPlacement {
    /// 右下：左下自定义文本同行的右侧。
    /// Bottom-right: the right end of the caption row.
    BottomRight,
    /// 进度条右侧：与进度条同行，进度条横向收缩让位。
    /// Right of the bar: inline with the bar, which shrinks to make room.
    BarRight,
}

/// 取消点击回调装箱类型（不带视图泛型；需要宿主视图时由调用方以
/// `cx.listener` 适配）。 / Boxed cancel click callback type
/// (view-agnostic; callers adapt with `cx.listener` when the host view
/// is needed).
type CancelCallback = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// 进度组合件。 / Progress composite.
///
/// 标题 + 进度条 + 文本 + 可选取消的组合；进度条部分委托
/// [`ProgressBar`] 原语，取消按钮委托 [`Button`]（destructive 变体）。
/// The heading + bar + caption + optional-cancel composition; the bar
/// part delegates to the [`ProgressBar`] primitive and the cancel
/// button to [`Button`] (destructive variant).
#[derive(IntoElement)]
pub struct Progress {
    /// 元素 id（派生进度条/取消按钮的子 id）。
    /// Element id (derives the child ids of the bar / cancel button).
    id: ElementId,
    /// 样式覆盖（[`Styled`] 链写入）。 / Style overrides (written by the [`Styled`] chain).
    style: StyleRefinement,
    /// 进度分数 0.0–1.0；`None` 表示未知（空轨道、百分比留空）。
    /// Progress fraction 0.0–1.0; `None` for unknown (empty track, blank percentage).
    value: Option<f32>,
    /// 条左上标题（`None` 不渲染标题行）。 / Heading above the bar (`None` skips the row).
    heading: Option<SharedString>,
    /// 左下自定义文本。 / Bottom-left custom caption.
    caption: Option<SharedString>,
    /// 百分比显示位置；`None` 不显示百分比。
    /// Percentage placement; `None` hides the percentage.
    percent: Option<PercentPlacement>,
    /// 取消按钮文本；`None` 不渲染取消行。
    /// Cancel button label; `None` skips the cancel row.
    cancel_label: Option<SharedString>,
    /// 取消按钮禁用态（已请求取消后由调用方置位驱动灰显）。
    /// Cancel button disabled state (driven by the caller once cancel
    /// has been requested).
    cancel_disabled: bool,
    /// 取消点击回调（不带视图泛型）。 / Cancel click callback (view-agnostic).
    on_cancel: Option<CancelCallback>,
    /// 进度条尺寸档位。 / Bar size step.
    size: Size,
    /// 进度条圆角百分比（`None` 走胶囊全圆角）。
    /// Bar radius percentage (`None` means capsule).
    radius_percent: Option<f32>,
}

impl Progress {
    /// 创建进度组合件（仅元素 id；其余全部链式指定）。
    /// Create a progress composite (element id only; everything else is chained).
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：元素 id（派生进度条/取消按钮子 id） / element id (derives bar/cancel child ids)
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            value: None,
            heading: None,
            caption: None,
            percent: None,
            cancel_label: None,
            cancel_disabled: false,
            on_cancel: None,
            size: Size::default(),
            radius_percent: None,
        }
    }

    /// 设置进度分数（0.0–1.0，越界钳制；不调用则保持未知——空轨道、
    /// 百分比留空）。 / Set the progress fraction (0.0–1.0, clamped;
    /// when never called the composite stays unknown — empty track,
    /// blank percentage).
    ///
    /// Params：
    /// - `value`（`f32`）：进度分数 / progress fraction
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value.clamp(0.0, 1.0));
        self
    }

    /// 设置条左上标题。 / Set the heading above the bar.
    ///
    /// Params：
    /// - `heading`（`impl Into<SharedString>`）：标题文本 / heading text
    #[must_use]
    pub fn heading(mut self, heading: impl Into<SharedString>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    /// 设置左下自定义文本。 / Set the bottom-left custom caption.
    ///
    /// Params：
    /// - `caption`（`impl Into<SharedString>`）：说明文本 / caption text
    #[must_use]
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// 开启百分比并指定位置。 / Enable the percentage at the given placement.
    ///
    /// Params：
    /// - `placement`（`PercentPlacement`）：百分比显示位置 / percentage placement
    #[must_use]
    pub fn percent(mut self, placement: PercentPlacement) -> Self {
        self.percent = Some(placement);
        self
    }

    /// 开启右下角取消按钮并指定文本。点击仅触发
    /// [`Progress::on_cancel`] 回调——中止管线由调用方负责。
    /// Enable the bottom-right cancel button with the given label.
    /// Clicking only fires the [`Progress::on_cancel`] callback —
    /// aborting the pipeline is the caller's job.
    ///
    /// Params：
    /// - `label`（`impl Into<SharedString>`）：按钮标签文本 / button label text
    #[must_use]
    pub fn cancel(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    /// 取消按钮禁用态（已请求取消后由调用方置位，按钮灰显且不再
    /// 响应点击）。 / Cancel button disabled state (set by the caller
    /// once cancel has been requested; the button greys out and stops
    /// responding).
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    #[must_use]
    pub fn cancel_disabled(mut self, disabled: bool) -> Self {
        self.cancel_disabled = disabled;
        self
    }

    /// 注册取消点击回调（gpui-kit 语义：不带视图泛型；需要宿主视图
    /// 时由调用方以 `cx.listener` 适配）。
    /// Register the cancel click callback (gpui-kit semantics:
    /// view-agnostic; callers adapt with `cx.listener` when the host
    /// view is needed).
    ///
    /// Params：
    /// - `on_cancel`（`impl Fn(&ClickEvent, &mut Window, &mut App) + 'static`）：取消回调 / cancel callback
    #[must_use]
    pub fn on_cancel(
        mut self,
        on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_cancel = Some(Box::new(on_cancel));
        self
    }

    /// 进度条圆角百分比（按标准控件高解析；不设走胶囊全圆角）。
    /// Bar radius percentage (resolved against the standard control
    /// height; capsule when unset).
    ///
    /// Params：
    /// - `percent`（`f32`）：圆角百分比（`50.0` = 50%） / radius percentage (`50.0` = 50%)
    #[must_use]
    pub fn radius_percent(mut self, percent: f32) -> Self {
        self.radius_percent = Some(percent);
        self
    }
}

impl Sizable for Progress {
    /// 设置进度条尺寸档位（透传给内部进度条原语）。
    /// Set the bar size step (forwarded to the inner bar primitive).
    ///
    /// Params：
    /// - `size`（`impl Into<Size>`）：尺寸档位 / size step
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for Progress {
    /// 暴露样式覆盖存储（`.w()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.w()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Progress {
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // 百分比文本：未知进度留空（对齐旧实现的空串语义）。
        // Percentage text: blank for unknown progress (the old
        // implementation's empty-string semantics).
        let percent_text = self
            .value
            .map(|f| format!("{}%", (f * 100.0).round() as u32))
            .unwrap_or_default();
        // 子 id 派生：进度条/取消按钮在组合件 id 命名空间下唯一。
        // Child id derivation: the bar / cancel button are unique under
        // the composite's id namespace.
        let bar_id = ElementId::NamedChild(Arc::new(self.id.clone()), SharedString::from("bar"));
        let cancel_id = ElementId::NamedChild(Arc::new(self.id), SharedString::from("cancel"));
        // 进度条：横向 flex 行内收缩让位（`flex_1` 覆盖原语默认的满宽；
        // flex-basis 为 0 时flex 算法决定主尺寸，宽度设置不参与）。
        // The bar: shrinks to make room inside the horizontal flex row
        // (`flex_1` overrides the primitive's default full width; with a
        // zero flex-basis the flex algorithm decides the main size and
        // the width setting does not participate).
        let mut bar = ProgressBar::new(bar_id).with_size(self.size).flex_1();
        if let Some(percent) = self.radius_percent {
            bar = bar.radius_percent(percent);
        }
        if let Some(value) = self.value {
            bar = bar.value(value);
        }
        // 进度条行：百分比在条右侧时同行拼接（11px 弱化文本）。
        // Bar row: the percentage joins inline when placed right of the
        // bar (11px muted text).
        let mut bar_row = div()
            .flex()
            .items_center()
            .gap(tokens::ui_rem(BAR_ROW_GAP))
            .child(bar);
        if self.percent == Some(PercentPlacement::BarRight) {
            bar_row = bar_row.child(
                div()
                    .flex_none()
                    .text_size(tokens::ui_rem(CAPTION_TEXT_SIZE))
                    .text_color(theme.muted_foreground)
                    .child(percent_text.clone()),
            );
        }
        // 文本行：左下自定义文本 + 右下可选百分比；两者皆无则整行
        // 不渲染。 / Caption row: bottom-left custom text + optional
        // bottom-right percentage; the whole row is skipped when both
        // are absent.
        let show_caption_row =
            self.caption.is_some() || self.percent == Some(PercentPlacement::BottomRight);
        // 组装内容列：行距 12，逐行条件追加。 / Assemble the content
        // column: 12px row gap, rows appended conditionally.
        let mut content = div()
            .flex()
            .flex_col()
            .gap(tokens::ui_rem(ROW_GAP))
            .refine_style(&self.style);
        if let Some(heading) = self.heading {
            content = content.child(
                div()
                    .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
                    .text_color(theme.foreground)
                    .child(heading),
            );
        }
        content = content.child(bar_row);
        if show_caption_row {
            let mut caption_row = div().flex().items_center().justify_between().child(
                div()
                    .text_size(tokens::ui_rem(CAPTION_TEXT_SIZE))
                    .text_color(theme.muted_foreground)
                    .child(self.caption.unwrap_or_default()),
            );
            if self.percent == Some(PercentPlacement::BottomRight) {
                caption_row = caption_row.child(
                    div()
                        .text_size(tokens::ui_rem(CAPTION_TEXT_SIZE))
                        .text_color(theme.muted_foreground)
                        .child(percent_text),
                );
            }
            content = content.child(caption_row);
        }
        // 取消行：独立于文本行之下，右对齐红色警告（destructive）样式；
        // 点击仅触发回调——中止管线由调用方负责。
        // Cancel row: a separate row below the caption, right-aligned in
        // the destructive style; clicking only fires the callback —
        // aborting the pipeline is the caller's job.
        if let Some(cancel_label) = self.cancel_label {
            let mut button = Button::new(cancel_id)
                .destructive()
                .label(cancel_label)
                .disabled(self.cancel_disabled);
            if let Some(on_cancel) = self.on_cancel {
                button = button.on_click(move |ev, window, cx| on_cancel(ev, window, cx));
            }
            content = content.child(div().flex().justify_end().child(button));
        }
        content
    }
}

#[cfg(test)]
mod tests {
    use super::{PercentPlacement, Progress};

    /// 验证进度分数越界钳制到 0.0–1.0。 / Verify out-of-range
    /// fractions clamp into 0.0–1.0.
    #[test]
    fn value_clamps_into_unit_range() {
        assert_eq!(Progress::new("p").value(0.42).value, Some(0.42));
        assert_eq!(Progress::new("p").value(2.0).value, Some(1.0));
        assert_eq!(Progress::new("p").value(-1.0).value, Some(0.0));
        assert_eq!(Progress::new("p").value, None);
    }

    /// 验证链式配置正确落位（标题/文本/百分比位置/取消）。
    /// Verify chained configuration lands correctly
    /// (heading/caption/percent placement/cancel).
    #[test]
    fn chain_records_configuration() {
        let progress = Progress::new("install")
            .value(0.5)
            .heading("正在下载")
            .caption("83 MB / 198 MB")
            .percent(PercentPlacement::BottomRight)
            .cancel("取消")
            .cancel_disabled(true);
        assert_eq!(progress.heading.as_deref(), Some("正在下载"));
        assert_eq!(progress.caption.as_deref(), Some("83 MB / 198 MB"));
        assert_eq!(progress.percent, Some(PercentPlacement::BottomRight));
        assert_eq!(progress.cancel_label.as_deref(), Some("取消"));
        assert!(progress.cancel_disabled);
    }

    /// 验证取消按钮缺省启用、无取消行。 / Verify the cancel button is
    /// enabled by default and no cancel row exists.
    #[test]
    fn cancel_defaults_off_and_enabled() {
        let progress = Progress::new("p");
        assert!(progress.cancel_label.is_none());
        assert!(!progress.cancel_disabled);
    }
}
