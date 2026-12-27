//! 表面面板 / Surface panel
//!
//! 轻量的表面容器：卡片底色 + 发丝边框 + 标准圆角，充当设置分组、
//! 内容区块等"一块表面"的通用底座。组件无状态、无交互，只提供
//! 一致的表面视觉与内边距默认值；尺寸/内边距/圆角等均可经
//! [`Styled`] 链覆盖。
//!
//! A lightweight surface container: card fill + hairline border +
//! standard radius, serving as the generic base for "one surface"
//! such as settings groups and content sections. The component is
//! stateless and non-interactive, offering only consistent surface
//! visuals and padding defaults; sizing/padding/radius can all be
//! overridden through the [`Styled`] chain.
//!
//! 用法 / Usage：
//! ```ignore
//! Panel::new()
//!     .child(row_one)
//!     .child(row_two)
//!     .p_4()
//!     .w_full()
//! ```

use crate::theme::ActiveTheme;
use crate::theme::tokens;
use gpui::prelude::*;
use gpui::{AnyElement, App, IntoElement, StyleRefinement, Styled, Window, div};

/// 面板默认内边距（基准像素）。 / Default panel padding (base pixels).
const PANEL_PADDING: f32 = 12.0;

/// 表面面板容器。 / Surface panel container.
///
/// 纵向 flex 布局的表面盒：默认卡片底色、边框色发丝描边、标准中圆角、
/// 四边 12px 内边距。子元素经 [`Panel::child`] / [`Panel::children`]
/// 追加；面板本身不带元素 id（无交互），需要交互/锚定时由调用方在
/// 外层包装。
/// A surface box with a vertical flex layout: card fill, border-token
/// hairline, standard medium radius and 12px padding on all sides by
/// default. Children are appended through [`Panel::child`] /
/// [`Panel::children`]; the panel itself carries no element id (no
/// interaction) — wrap it outside when interaction/anchoring is needed.
#[derive(IntoElement)]
pub struct Panel {
    /// 样式覆盖（[`Styled`] 链写入，最后应用可推翻默认）。
    /// Style overrides (written by the [`Styled`] chain, applied last to
    /// override the defaults).
    style: StyleRefinement,
    /// 子元素集合。 / Child elements.
    children: Vec<AnyElement>,
}

impl Panel {
    /// 创建空面板。 / Create an empty panel.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// 追加一个子元素。 / Append one child element.
    ///
    /// Params：
    /// - `child`（`impl IntoElement`）：子元素 / child element
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 批量追加子元素。 / Append child elements in bulk.
    ///
    /// Params：
    /// - `children`（`impl IntoIterator<Item = impl IntoElement>`）：子元素迭代器 / child iterator
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Default for Panel {
    /// 默认构造等同 [`Panel::new`]。 / Default construction matches [`Panel::new`].
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Panel {
    /// 暴露样式覆盖存储（`.p()` / `.w()` / `.rounded()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.p()` / `.w()` / `.rounded()` etc.
    /// write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Panel {
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .p(tokens::ui_rem(PANEL_PADDING))
            .bg(theme.card)
            .border_1()
            .border_color(theme.border)
            .rounded(tokens::ui_rem(tokens::RADIUS_MD))
            .children(self.children)
            // 调用方样式覆盖最后应用（内边距/圆角/底色等可整体推翻默认）。
            // Caller style refinement applies last (padding/radius/fill
            // etc. can override the defaults wholesale).
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use super::Panel;

    /// 验证子元素按追加顺序累计。 / Verify children accumulate in append order.
    #[test]
    fn children_accumulate_in_order() {
        let panel = Panel::new()
            .child("first")
            .children(["second", "third"])
            .child("fourth");
        assert_eq!(panel.children.len(), 4);
    }

    /// 验证默认面板无子元素。 / Verify a fresh panel has no children.
    #[test]
    fn default_panel_is_empty() {
        assert!(Panel::new().children.is_empty());
        assert!(Panel::default().children.is_empty());
    }
}
