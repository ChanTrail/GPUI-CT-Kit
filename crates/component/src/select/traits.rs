//! 下拉共享 trait 落位 / Select shared-trait placement
//!
//! 本文件集中实现下拉视图对库内共享 trait 的适配：尺寸档位覆盖。
//! 实现只写入 [`Select`] 的单帧呈现配置，不改变状态实体。 /
//! This file centralizes the select view's adapters for library-wide
//! shared traits: the size-step override. The implementation only
//! writes [`Select`]'s one-frame presentation configuration and
//! never mutates the state entity.

use super::view::Select;
use crate::theme::Sizable;

impl Sizable for Select {
    /// 设置尺寸档位（`Size::Size(px)` 精确像素覆盖——与行内输入框
    /// 对齐场景的主用例）/ set the size step (`Size::Size(px)` overrides
    /// exactly — the primary use case for aligning with inline inputs)
    ///
    /// Params：
    /// - `size`（`impl Into<crate::theme::Size>`）：尺寸档位 / size step
    fn with_size(mut self, size: impl Into<crate::theme::Size>) -> Self {
        self.size = size.into();
        self
    }
}
