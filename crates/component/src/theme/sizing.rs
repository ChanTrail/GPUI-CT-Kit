//! 组件尺寸刻度 / Component size scale
//!
//! 对齐 gpui-kit 的 `Size` 设计：组件不各自定义尺寸枚举，统一在
//! `XSmall / Small / Medium / Large / Size(px)` 五级刻度上取值，
//! 由 [`Sizable`] trait 向所有组件提供一致的 `.small()` 等链式接口。
//!
//! Mirrors gpui-kit's `Size` design: components never define their own
//! size enums; they all resolve against the shared
//! `XSmall / Small / Medium / Large / Size(px)` scale, and the
//! [`Sizable`] trait gives every component the same `.small()`-style
//! fluent interface.

use gpui::Pixels;

/// 通用尺寸刻度。 / Universal size scale.
///
/// `Size::Size` 承载调用方给出的精确像素值；命名档位的具体像素映射
/// 由各组件按自身语义解释（对齐 gpui-kit 的行为）。
/// `Size::Size` carries an exact pixel value from the caller; the pixel
/// mapping of the named steps is interpreted by each component according
/// to its own semantics (same as gpui-kit).
#[derive(Clone, Default, Copy, PartialEq, Debug)]
pub enum Size {
    /// 精确像素尺寸。 / Exact pixel size.
    Size(Pixels),
    /// 超小。 / Extra small.
    XSmall,
    /// 小。 / Small.
    Small,
    /// 中（默认）。 / Medium (default).
    #[default]
    Medium,
    /// 大。 / Large.
    Large,
}

impl Size {
    /// 返回档位的静态名称。 / Return the static name of the step.
    ///
    /// 对齐 gpui-kit `Size::as_str`：`xs/sm/md/lg/custom`。
    /// Mirrors gpui-kit `Size::as_str`: `xs/sm/md/lg/custom`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Size::XSmall => "xs",
            Size::Small => "sm",
            Size::Medium => "md",
            Size::Large => "lg",
            Size::Size(_) => "custom",
        }
    }
}

impl From<Pixels> for Size {
    /// 精确像素自动落入 `Size::Size` 档位。
    /// Exact pixels automatically become the `Size::Size` step.
    ///
    /// Params：
    /// - `value`（`Pixels`）：像素尺寸 / pixel size
    fn from(value: Pixels) -> Self {
        Size::Size(value)
    }
}

/// 为组件提供统一尺寸链式接口的 trait。
/// Trait giving components a uniform fluent sizing interface.
///
/// 对齐 gpui-kit `Sizable`：实现者只需提供 [`Sizable::with_size`]，
/// `.xsmall()/.small()/.medium()/.large()` 由默认方法给出。
/// Mirrors gpui-kit's `Sizable`: implementors only provide
/// [`Sizable::with_size`]; `.xsmall()/.small()/.medium()/.large()` come
/// from the default methods.
pub trait Sizable: Sized {
    /// 设置组件尺寸档位。 / Set the component's size step.
    ///
    /// Params：
    /// - `size`（`impl Into<Size>`）：尺寸档位 / size step
    fn with_size(self, size: impl Into<Size>) -> Self;

    /// 超小尺寸。 / Extra-small size.
    fn xsmall(self) -> Self {
        self.with_size(Size::XSmall)
    }

    /// 小尺寸。 / Small size.
    fn small(self) -> Self {
        self.with_size(Size::Small)
    }

    /// 中尺寸（默认）。 / Medium size (default).
    fn medium(self) -> Self {
        self.with_size(Size::Medium)
    }

    /// 大尺寸。 / Large size.
    fn large(self) -> Self {
        self.with_size(Size::Large)
    }
}

#[cfg(test)]
mod tests {
    use super::{Sizable, Size};
    use gpui::px;

    /// 测试探针：记录最近一次设置的尺寸档位。
    /// Test probe recording the last size step it was given.
    struct Probe(Size);

    impl Sizable for Probe {
        fn with_size(mut self, size: impl Into<Size>) -> Self {
            self.0 = size.into();
            self
        }
    }

    /// 验证默认方法按 gpui-kit 语义映射到正确档位。
    /// Verify the default methods map to the correct steps per gpui-kit semantics.
    #[test]
    fn sizable_default_helpers() {
        assert_eq!(Probe(Size::Medium).xsmall().0, Size::XSmall);
        assert_eq!(Probe(Size::Medium).small().0, Size::Small);
        assert_eq!(Probe(Size::Medium).large().0, Size::Large);
        assert_eq!(Probe(Size::Medium).medium().0, Size::Medium);
    }

    /// 验证像素值经 `Into<Size>` 落入自定义档位。
    /// Verify pixel values land in the custom step through `Into<Size>`.
    #[test]
    fn pixels_into_custom_size() {
        assert_eq!(
            Probe(Size::Medium).with_size(px(20.)).0,
            Size::Size(px(20.))
        );
        assert_eq!(Size::Size(px(20.)).as_str(), "custom");
        assert_eq!(Size::Small.as_str(), "sm");
    }
}
