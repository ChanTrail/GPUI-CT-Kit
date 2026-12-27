//! 按钮变体定义 / Button variant definitions
//!
//! 本文件只描述按钮视觉变体及其链式选择接口，不读取主题也不参与
//! 呈现；具体配色由 `view.rs` 在渲染期按变体解析。
//!
//! This file only describes the button's visual variants and their
//! fluent selection interface. It neither reads the theme nor renders;
//! `view.rs` resolves concrete colors per variant at render time.

/// 按钮变体。 / Button variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// 实心主色（确认/主操作）。 / Solid primary (main actions).
    #[default]
    Primary,
    /// 次色实心（次级强调）。 / Solid secondary (secondary emphasis).
    Secondary,
    /// 描边（对话框次操作）。 / Outlined (secondary dialog actions).
    Outline,
    /// 幽灵（低强调，hover 才显底）。 / Ghost (low emphasis, hover reveals fill).
    Ghost,
    /// 红色警告（破坏性操作）。 / Red destructive (dangerous actions).
    Destructive,
}

/// 按钮变体链式接口 / Button variant fluent interface
///
/// gpui-kit 同款 trait：`.primary()` / `.outline()` 等变体方法统一走
/// [`ButtonVariants::with_variant`]。 / gpui-kit-style trait: `.primary()`
/// / `.outline()` etc. all funnel through [`ButtonVariants::with_variant`].
pub trait ButtonVariants: Sized {
    /// 设置按钮变体。 / Set the button variant.
    ///
    /// Params：
    /// - `variant`（[`ButtonVariant`]）：目标变体 / target variant
    fn with_variant(self, variant: ButtonVariant) -> Self;

    /// 实心主色变体。 / Solid primary variant.
    fn primary(self) -> Self {
        self.with_variant(ButtonVariant::Primary)
    }

    /// 次色实心变体。 / Solid secondary variant.
    fn secondary(self) -> Self {
        self.with_variant(ButtonVariant::Secondary)
    }

    /// 描边变体。 / Outlined variant.
    fn outline(self) -> Self {
        self.with_variant(ButtonVariant::Outline)
    }

    /// 幽灵变体。 / Ghost variant.
    fn ghost(self) -> Self {
        self.with_variant(ButtonVariant::Ghost)
    }

    /// 红色警告变体。 / Destructive variant.
    fn destructive(self) -> Self {
        self.with_variant(ButtonVariant::Destructive)
    }
}
