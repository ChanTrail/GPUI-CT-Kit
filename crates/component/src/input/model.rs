//! 输入框呈现配置模型 / Input presentation configuration model
//!
//! [`Input`] 是每次渲染一次性消费的呈现配置：状态实体、元素 id、
//! 尺寸、内边距、禁用态覆盖与样式覆盖都由调用方链式传入。本文件
//! 只负责配置存储与链式写入，不做几何推导或绘制。
//!
//! [`Input`] is presentation configuration consumed once per render:
//! the state entity, element id, size, padding, disabled override and
//! style refinement are all supplied fluently by the caller. This file
//! only stores configuration and writes it fluently; it performs no
//! geometry derivation or painting.

use super::state::InputState;
use crate::theme::Size;
use gpui::prelude::*;
use gpui::{ElementId, Entity, StyleRefinement};

/// 单行文本输入框的呈现组件。 / The presentation component of the
/// single-line text input.
///
/// 用法 / Usage：
/// ```ignore
/// Input::new(&self.input_state).flex_1()
/// ```
///
/// 宽度策略由调用方经 [`gpui::Styled`] 链决定（`.flex_1()` / `.w()`），
/// 高度档位经 [`crate::theme::Sizable`]（默认 Medium = 标准控件高），
/// 禁用态默认取状态的受控值、可经 [`crate::theme::Disableable`] 在渲染期覆盖。
/// The width policy is the caller's [`gpui::Styled`] chain (`.flex_1()` /
/// `.w()`); the height step comes through [`crate::theme::Sizable`]
/// (Medium = standard control height by default); the disabled state
/// defaults to the state's controlled value and can be overridden per
/// render through [`crate::theme::Disableable`].
#[derive(IntoElement)]
pub struct Input {
    /// 状态实体（文本/光标/配置的唯一来源）。 / The state entity (single source of text/caret/configuration).
    pub(super) state: Entity<InputState>,
    /// 可编辑元素的 id 覆盖（缺省由实体 id 派生，天然唯一）。
    /// Editable-element id override (derived from the entity id by
    /// default — inherently unique).
    pub(super) id: Option<ElementId>,
    /// 样式覆盖（[`gpui::Styled`] 链写入）。 / Style overrides (written by the [`gpui::Styled`] chain).
    pub(super) style: StyleRefinement,
    /// 尺寸档位（决定高度，内边距按比例随动）。 / Size step (decides the height; padding follows proportionally).
    pub(super) size: Size,
    /// 显式统一内边距覆盖（基准像素；不设则按比例推导）。
    /// Explicit uniform-padding override (base pixels; derived
    /// proportionally when unset).
    pub(super) padding: Option<f32>,
    /// 显式水平内边距覆盖（优先于统一值）。 / Explicit horizontal-padding
    /// override (wins over the uniform value).
    pub(super) padding_x: Option<f32>,
    /// 显式垂直内边距覆盖（优先于统一值）。 / Explicit vertical-padding
    /// override (wins over the uniform value).
    pub(super) padding_y: Option<f32>,
    /// 渲染期禁用态覆盖（`Some` 时压过状态的受控值）。
    /// Render-time disabled override (`Some` wins over the state's
    /// controlled value).
    pub(super) disabled: Option<bool>,
    /// 无边框模式（嵌入步进器等一体成型容器的中段——自带边框/
    /// 圆角/背景会与外框重复，焦点环也不再自绘）。
    /// Borderless mode (for embedding as the middle segment of
    /// one-mold containers like the stepper — a native border, radius
    /// and background would double the outer frame, and the focus
    /// ring is no longer self-drawn).
    pub(super) borderless: bool,
    /// 文本居中（步进器数字区等窄框场景——缺省左对齐）。
    /// Centered text (for narrow frames like the stepper's numeric
    /// segment — left-aligned by default).
    pub(super) text_center: bool,
}

impl Input {
    /// 创建输入框呈现（仅绑定状态实体；其余全部链式指定）。
    /// Create the input presentation (binding the state entity only;
    /// everything else is chained).
    ///
    /// Params：
    /// - `state`（`&Entity<InputState>`）：输入框状态实体 / input state entity
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            id: None,
            style: StyleRefinement::default(),
            size: Size::default(),
            padding: None,
            padding_x: None,
            padding_y: None,
            disabled: None,
            borderless: false,
            text_center: false,
        }
    }

    /// 覆盖可编辑元素 id（缺省由状态实体 id 派生；调试/测试需要
    /// 可读 id 时使用）。 / Override the editable element id (derived
    /// from the state entity id by default; use when debugging/tests
    /// need a readable id).
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：元素 id / element id
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// 显式统一内边距（边框与文本的距离，基准像素；不设则按高度比例
    /// 推导，标准控件高下为 10px）。 / Explicit uniform padding
    /// (border-to-text distance, base pixels; derived proportionally
    /// from the height when unset — 10px at standard control height).
    ///
    /// Params：
    /// - `padding`（`f32`）：四边统一内边距（基准像素） / uniform padding on all sides (base px)
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    /// 显式水平/垂直内边距（基准像素）。单行输入常需要较宽的水平留白、
    /// 较小的垂直留白；未给出的轴回退到统一内边距或高度比例推导值。
    /// Explicit horizontal/vertical padding (base pixels). Single-line
    /// inputs often need wider horizontal padding and smaller vertical
    /// padding; an omitted axis falls back to the uniform override or the
    /// height-derived value.
    ///
    /// Params：
    /// - `horizontal`（`f32`）：左右内边距（基准像素） / left/right padding (base px)
    /// - `vertical`（`f32`）：上下内边距（基准像素） / top/bottom padding (base px)
    #[must_use]
    pub fn padding_xy(mut self, horizontal: f32, vertical: f32) -> Self {
        self.padding_x = Some(horizontal);
        self.padding_y = Some(vertical);
        self
    }

    /// 无边框模式（嵌入一体成型容器的中段——边框/圆角/背景全部
    /// 让位外框，焦点环不再自绘）。 / Borderless mode (for embedding
    /// as the middle segment of a one-mold container — border, radius
    /// and background all yield to the outer frame, and the focus
    /// ring is no longer self-drawn).
    ///
    /// 返回 / Returns：链式自身 / chained self
    #[must_use]
    pub fn borderless(mut self) -> Self {
        self.borderless = true;
        self
    }

    /// 文本居中（窄框数字输入等场景——缺省左对齐）。 / Centered
    /// text (for narrow numeric inputs and similar — left-aligned
    /// by default).
    ///
    /// 返回 / Returns：链式自身 / chained self
    #[must_use]
    pub fn text_center(mut self) -> Self {
        self.text_center = true;
        self
    }
}
