//! 按钮配置模型 / Button configuration model
//!
//! [`Button`] 是无状态、受控的呈现配置：调用方在每次渲染时传入
//! 标签、图标、变体、尺寸、禁用/选中态与点击回调，组件自身不保存
//! 跨帧业务状态。本文件只负责配置存储与链式写入；共享 trait 的实现
//! 位于 `traits.rs`，最终绘制位于 `view.rs`。
//!
//! [`Button`] is a stateless, controlled presentation configuration:
//! the caller supplies the label, icon, variant, size, disabled/selected
//! states and click callback on every render, while the component itself
//! stores no cross-frame business state. This file only owns configuration
//! storage and fluent writes; shared-trait implementations live in
//! `traits.rs`, and final painting lives in `view.rs`.
//!
//! 用法 / Usage：
//! ```ignore
//! Button::new("ok")
//!     .primary()
//!     .label("确定")
//!     .on_click(cx.listener(|this, _, _, _| this.confirm()))
//! ```

use super::types::ButtonClickHandler;
use super::variant::ButtonVariant;
use crate::theme::{Size, tokens};
use gpui::prelude::*;
use gpui::{ElementId, SharedString, StyleRefinement};

/// 无状态按钮。 / Stateless button.
///
/// 配置在调用方 `render` 中链式构造并随 `RenderOnce` 一次性消费；
/// 点击行为只通过回调向外通知，状态写回永远由宿主视图完成。
/// The configuration is built fluently in the caller's `render` and
/// consumed once through `RenderOnce`; clicks only notify outward through
/// the callback, and state write-back is always performed by the host view.
#[derive(IntoElement)]
pub struct Button {
    /// 元素 id（交互态需要）。 / Element id (required for interactivity).
    pub(super) id: ElementId,
    /// 样式覆盖（[`gpui::Styled`] 链写入）。 / Style overrides (written by the [`gpui::Styled`] chain).
    pub(super) style: StyleRefinement,
    /// 标签文本。 / Label text.
    pub(super) label: Option<SharedString>,
    /// 可选图标（svg 路径）。 / Optional icon (svg path).
    pub(super) icon: Option<&'static str>,
    /// 图标尺寸覆盖（基准像素；`None` 使用组件默认 14px）。 /
    /// Icon-size override in base pixels (`None` uses the component
    /// default of 14px).
    pub(super) icon_size: Option<f32>,
    /// 变体。 / Variant.
    pub(super) variant: ButtonVariant,
    /// 尺寸档位。 / Size step.
    pub(super) size: Size,
    /// 禁用态。 / Disabled state.
    pub(super) disabled: bool,
    /// 选中态（幽灵/工具类按钮的持续激活表现）。 / Selected state (persistent active look for ghost/tool buttons).
    pub(super) selected: bool,
    /// 点击回调（不带视图泛型）。 / Click callback (view-agnostic).
    pub(super) on_click: Option<ButtonClickHandler>,
}

impl Button {
    /// 创建按钮（仅元素 id；其余全部链式指定）。
    /// Create a button (element id only; everything else is chained).
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：元素 id / element id
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            label: None,
            icon: None,
            icon_size: None,
            variant: ButtonVariant::default(),
            size: Size::default(),
            disabled: false,
            selected: false,
            on_click: None,
        }
    }

    /// 设置标签文本。 / Set the label text.
    ///
    /// Params：
    /// - `label`（`impl Into<SharedString>`）：按钮文本 / button label
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 加图标（svg 路径，与标签间距 6px）。 / Add an icon (svg path, 6px gap to the label).
    ///
    /// Params：
    /// - `path`（`&'static str`）：svg 路径数据 / svg path data
    #[must_use]
    pub fn icon(mut self, path: &'static str) -> Self {
        self.icon = Some(path);
        self
    }

    /// 覆盖图标尺寸（基准像素）。 / Override the icon size in base
    /// pixels.
    ///
    /// 默认 14px 服务普通表单/菜单按钮；播放器工具按钮等具有独立
    /// 视觉网格的场景可显式统一为领域尺寸。未设置图标时该配置仅被
    /// 保留，不产生额外布局。 / The default 14px serves ordinary form
    /// and menu buttons; scenes with their own optical grid, such as
    /// player tool buttons, can explicitly unify on a domain-specific
    /// size. Without an icon this configuration is merely retained and
    /// produces no extra layout.
    ///
    /// Params：
    /// - `size`（`f32`）：图标边长（基准像素）/ square icon side length in base pixels
    #[must_use]
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = Some(size);
        self
    }

    /// 注册点击回调（gpui-kit 语义：不带视图泛型；需要宿主视图时由
    /// 调用方以 `cx.listener` 适配）。
    /// Register the click callback (gpui-kit semantics: view-agnostic;
    /// callers adapt with `cx.listener` when the host view is needed).
    ///
    /// Params：
    /// - `on_click`（`impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static`）：点击回调 / click callback
    #[must_use]
    pub fn on_click(
        mut self,
        on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(on_click));
        self
    }

    /// 解析尺寸档位为控件高度（基准像素）。
    /// Resolve the size step into a control height (base pixels).
    pub(super) fn control_height(&self) -> f32 {
        match self.size {
            Size::XSmall => tokens::CONTROL_HEIGHT * 0.6,
            Size::Small => tokens::CONTROL_HEIGHT * 0.8,
            Size::Medium => tokens::CONTROL_HEIGHT,
            Size::Large => tokens::CONTROL_HEIGHT * 1.2,
            Size::Size(px) => f32::from(px),
        }
    }
}
