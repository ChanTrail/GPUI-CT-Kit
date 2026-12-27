//! 按钮变体配色解析 / Button variant color resolution
//!
//! 本文件只把抽象按钮变体映射到主题颜色令牌，不构造任何元素；
//! 这样呈现层可以专注于布局与交互，主题取色规则也只有一个落点。
//!
//! This file only maps abstract button variants onto theme color tokens
//! and constructs no elements. The presentation layer can therefore
//! focus on layout and interaction, while theme-color rules have exactly
//! one home.

use super::variant::ButtonVariant;
use crate::theme::ThemeColor;
use gpui::Hsla;

/// 按钮变体解析后的颜色组。 / Resolved color set for a button variant.
pub(super) struct VariantPalette {
    /// 常态底色（无底色变体为 `None`）。 / Resting background (`None` for fill-less variants).
    pub(super) background: Option<Hsla>,
    /// 前景/文本颜色。 / Foreground/text color.
    pub(super) foreground: Hsla,
    /// 边框颜色。 / Border color.
    pub(super) border: Hsla,
    /// hover 底色。 / Hover background.
    pub(super) hover_background: Hsla,
}

/// 按变体解析主题颜色。 / Resolve theme colors for a variant.
///
/// `Theme` 经 `Deref` 直通颜色令牌组，因此这里只依赖 [`ThemeColor`]，
/// 不触碰主题对象私有字段。 / `Theme` derefs straight into the color
/// token set, so this function depends only on [`ThemeColor`] and never
/// touches private theme-object fields.
///
/// Params：
/// - `colors`（`&ThemeColor`）：主题颜色令牌组 / theme color token set
/// - `variant`（[`ButtonVariant`]）：目标按钮变体 / target button variant
pub(super) fn resolve(colors: &ThemeColor, variant: ButtonVariant) -> VariantPalette {
    let (background, foreground, border, hover_background) = match variant {
        ButtonVariant::Primary => (
            Some(colors.primary),
            colors.primary_foreground,
            colors.transparent,
            colors.button_primary_hover,
        ),
        ButtonVariant::Secondary => (
            Some(colors.secondary),
            colors.secondary_foreground,
            colors.transparent,
            colors.button_secondary_hover,
        ),
        // outline 边框取 `input` 而非 `border`：交互控件边框语义本就属于
        // input 令牌；hairline `border`（白色 10%）在暗色主题下近乎隐形，
        // 按钮视觉上"塌陷"成纯文字高度，与实心 primary 并排时高度观感
        // 严重不一致。 / The outline border uses `input` rather than
        // `border`: interactive-control outlines semantically belong to the
        // input token; the 10%-white hairline `border` is nearly invisible
        // in the dark theme, collapsing the button visually into bare text
        // height and reading far shorter than a solid primary beside it.
        ButtonVariant::Outline => (
            None,
            colors.foreground,
            colors.input,
            colors.button_ghost_hover,
        ),
        ButtonVariant::Ghost => (
            None,
            colors.foreground,
            colors.transparent,
            colors.button_ghost_hover,
        ),
        ButtonVariant::Destructive => (
            Some(colors.destructive),
            colors.destructive_foreground,
            colors.transparent,
            colors.button_danger_hover,
        ),
    };
    VariantPalette {
        background,
        foreground,
        border,
        hover_background,
    }
}
