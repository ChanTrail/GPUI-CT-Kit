//! 复选框配置模型 / Checkbox configuration model
//!
//! [`Checkbox`] 是无状态、受控的呈现配置：当前勾选态由宿主持有，
//! 点击回调只向外报告目标勾选态，是否写回以及何时写回都由调用方
//! 决定。本文件只负责配置存储与链式写入；共享 trait 的实现位于
//! `traits.rs`，最终绘制位于 `view.rs`。
//!
//! [`Checkbox`] is a stateless, controlled presentation configuration:
//! the host owns the current checked state, while click callbacks only
//! report the target checked state outward. Whether and when to write it
//! back is always the caller's decision. This file only owns configuration
//! storage and fluent writes; shared-trait implementations live in
//! `traits.rs`, and final painting lives in `view.rs`.
//!
//! 用法 / Usage：
//! ```ignore
//! // 事件类型须显式标注（gpui 的 listener 泛型不回推，闭包内未使用
//! // 出值时尤甚）。 / The event type must be annotated explicitly
//! // (gpui's generic listener does not back-propagate inference,
//! // especially when the closure never uses the emission).
//! Checkbox::new("mode-basic")
//!     .checked(self.mode == EncodeMode::Basic)
//!     .label("基本模式")
//!     .on_change(cx.listener(|this, _checked: &bool, _window, cx| {
//!         this.mode = EncodeMode::Basic;
//!         cx.notify();
//!     }))
//! ```

use super::types::CheckboxEmitter;
use gpui::prelude::*;
use gpui::{ElementId, SharedString, StyleRefinement};

/// 无状态复选框。 / Stateless checkbox.
///
/// 紧凑的通用复选框：方盒 + 可选标签，整行是点击命中区。组件不携带
/// 业务逻辑；单选组语义（如编码模式）由调用方在一组回调中互斥赋值
/// （此时勾选态可经 [`crate::theme::Selectable::selected`] 链入）。
///
/// A compact generic checkbox: a box plus an optional label, the whole
/// row acting as the click target. The component carries no business
/// logic; radio-group semantics (such as encoding modes) are the caller's
/// job inside the callbacks (the checked state can then be chained in via
/// [`crate::theme::Selectable::selected`]).
#[derive(IntoElement)]
pub struct Checkbox {
    /// 元素 id（交互态需要）。 / Element id (required for interactivity).
    pub(super) id: ElementId,
    /// 样式覆盖（[`gpui::Styled`] 链写入）。 / Style overrides (written by the [`gpui::Styled`] chain).
    pub(super) style: StyleRefinement,
    /// 标签文本（可选，缺省渲染裸方盒）。 / Label text (optional — a bare box renders when unset).
    pub(super) label: Option<SharedString>,
    /// 当前勾选态。 / Current checked state.
    pub(super) checked: bool,
    /// 禁用态。 / Disabled state.
    pub(super) disabled: bool,
    /// 切换回调（不带视图泛型，收到目标勾选态）。
    /// Toggle callback (view-agnostic, receives the target checked state).
    pub(super) on_change: Option<CheckboxEmitter>,
}

impl Checkbox {
    /// 创建复选框（仅元素 id；其余全部链式指定）。
    /// Create a checkbox (element id only; everything else is chained).
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：元素 id / element id
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            label: None,
            checked: false,
            disabled: false,
            on_change: None,
        }
    }

    /// 设置当前勾选态（受控：宿主持有状态，回调写回后随重绘回流）。
    /// Set the current checked state (controlled — the host owns the
    /// state, writes it back inside the callback, and it flows back in on
    /// re-render).
    ///
    /// Params：
    /// - `checked`（`bool`）：当前勾选态 / current checked state
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// 设置标签文本；缺省不渲染标签（裸方盒行）。
    /// Set the label text; no label renders when unset (a bare-box row).
    ///
    /// Params：
    /// - `label`（`impl Into<SharedString>`）：标签文本 / label text
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 注册切换回调（gpui-kit 语义：不带视图泛型；回调收到**目标**
    /// 勾选态——即当前态取反；需要宿主视图时由调用方以 `cx.listener`
    /// 适配）。
    /// Register the toggle callback (gpui-kit semantics: view-agnostic;
    /// the callback receives the **target** checked state — the inverse
    /// of the current one; callers adapt with `cx.listener` when the host
    /// view is needed).
    ///
    /// Params：
    /// - `on_change`（`impl Fn(&bool, &mut gpui::Window, &mut gpui::App) + 'static`）：切换回调 / toggle callback
    #[must_use]
    pub fn on_change(
        mut self,
        on_change: impl Fn(&bool, &mut gpui::Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(on_change));
        self
    }
}
