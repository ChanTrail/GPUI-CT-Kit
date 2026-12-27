//! 空状态占位 / Empty-state placeholder
//!
//! 轻量空状态组件：可选图标 + 标题 + 可选说明文本，居中呈现。
//! 用于列表无内容、搜索结果为空、功能未就绪等"这里什么都没有"
//! 的场景。组件无状态、无交互；需要动作按钮时由调用方自行在
//! 下方拼接（保持组件单一职责）。
//!
//! A lightweight empty-state component: optional icon + title +
//! optional description, rendered centered. For "nothing here"
//! scenarios — empty lists, no search results, unready features.
//! The component is stateless and non-interactive; callers compose
//! action buttons below it themselves (single responsibility).
//!
//! 用法 / Usage：
//! ```ignore
//! EmptyState::new()
//!     .icon(IconName::Folder.path())
//!     .title("暂无文件")
//!     .description("点击“添加”开始转码")
//!     .w_full()
//! ```

use crate::theme::ActiveTheme;
use crate::theme::tokens;
use gpui::prelude::*;
use gpui::{App, SharedString, StyleRefinement, Styled, Window, div, svg};

/// 图标尺寸（基准像素）。 / Icon size (base pixels).
const ICON_SIZE: f32 = 32.0;
/// 图标与标题间距（基准像素）。 / Icon-to-title gap (base pixels).
const SECTION_GAP: f32 = 8.0;
/// 标题与说明间距（基准像素）。 / Title-to-description gap (base pixels).
const TEXT_GAP: f32 = 4.0;
/// 纵向留白（基准像素）。 / Vertical breathing room (base pixels).
const PADDING_Y: f32 = 24.0;

/// 空状态占位。 / Empty-state placeholder.
///
/// 垂直居中堆叠：图标（弱化色）+ 标题（正文色中字重）+ 说明
/// （弱化色小字）。宽度策略由调用方经 [`Styled`] 链决定。
/// A vertically centered stack: icon (muted), title (foreground,
/// medium weight), description (muted, small). The width policy is
/// the caller's [`Styled`] chain.
#[derive(IntoElement)]
pub struct EmptyState {
    /// 样式覆盖（[`Styled`] 链写入，最后应用可推翻默认）。
    /// Style overrides (written by the [`Styled`] chain, applied last to
    /// override the defaults).
    style: StyleRefinement,
    /// 可选图标（svg 资产路径）。 / Optional icon (svg asset path).
    icon: Option<&'static str>,
    /// 标题文本。 / Title text.
    title: Option<SharedString>,
    /// 说明文本。 / Description text.
    description: Option<SharedString>,
}

impl EmptyState {
    /// 创建空状态占位（全部链式指定）。 / Create an empty-state
    /// placeholder (everything is chained).
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            icon: None,
            title: None,
            description: None,
        }
    }

    /// 设置图标（svg 资产路径，弱化色渲染）。 / Set the icon (svg asset
    /// path, rendered in the muted color).
    ///
    /// Params：
    /// - `path`（`&'static str`）：svg 资产路径 / svg asset path
    #[must_use]
    pub fn icon(mut self, path: &'static str) -> Self {
        self.icon = Some(path);
        self
    }

    /// 设置标题文本。 / Set the title text.
    ///
    /// Params：
    /// - `title`（`impl Into<SharedString>`）：标题文本 / title text
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// 设置说明文本。 / Set the description text.
    ///
    /// Params：
    /// - `description`（`impl Into<SharedString>`）：说明文本 / description text
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl Default for EmptyState {
    /// 默认构造等同 [`EmptyState::new`]。 / Default construction matches
    /// [`EmptyState::new`].
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for EmptyState {
    /// 暴露样式覆盖存储（`.w()` / `.h()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.w()` / `.h()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EmptyState {
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .py(tokens::ui_rem(PADDING_Y))
            .gap(tokens::ui_rem(SECTION_GAP));
        if let Some(icon) = self.icon {
            root = root.child(
                svg()
                    .path(icon)
                    .size(tokens::ui_rem(ICON_SIZE))
                    .text_color(theme.muted_foreground),
            );
        }
        // 先记录标题是否存在再移动字段，说明段距判断依赖该布尔值。
        // Record title presence before moving the field — the description
        // gap decision depends on this boolean.
        let has_title = self.title.is_some();
        if let Some(title) = self.title {
            root = root.child(
                div()
                    .text_size(tokens::ui_rem(tokens::TEXT_TITLE_SIZE))
                    .font_weight(tokens::TEXT_WEIGHT_MEDIUM)
                    .text_color(theme.foreground)
                    .child(title),
            );
        }
        if let Some(description) = self.description {
            root = root.child(
                div()
                    // 说明紧贴标题：标题缺席时退回标准段距，避免顶端突兀。
                    // The description hugs the title: when the title is
                    // absent the standard section gap still applies, so
                    // nothing looks cramped.
                    .mt(if has_title {
                        tokens::ui_rem(TEXT_GAP - SECTION_GAP)
                    } else {
                        tokens::ui_rem(0.0)
                    })
                    .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
                    .text_color(theme.muted_foreground)
                    .child(description),
            );
        }
        // 调用方样式覆盖最后应用（宽度/高度等可整体推翻默认）。
        // Caller style refinement applies last (width/height etc. can
        // override the defaults wholesale).
        root.refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::EmptyState;

    /// 验证链式配置正确落位（图标/标题/说明）。
    /// Verify chained configuration lands correctly (icon/title/description).
    #[test]
    fn chain_records_configuration() {
        let state = EmptyState::new()
            .icon("icons/folder.svg")
            .title("暂无文件")
            .description("点击添加");
        assert_eq!(state.icon, Some("icons/folder.svg"));
        assert_eq!(state.title.as_deref(), Some("暂无文件"));
        assert_eq!(state.description.as_deref(), Some("点击添加"));
    }

    /// 验证缺省构造各槽位为空（只渲染居中留白容器）。
    /// Verify a fresh instance leaves every slot empty (rendering only
    /// the centered whitespace container).
    #[test]
    fn default_state_is_empty() {
        let state = EmptyState::new();
        assert!(state.icon.is_none());
        assert!(state.title.is_none());
        assert!(state.description.is_none());
    }
}
