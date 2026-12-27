//! 数字字段滚轮方向纯逻辑 / Pure number-field wheel-direction logic
//!
//! 本文件不读取 gpui 事件类型，只消费已经换算成像素的水平/垂直增量，
//! 便于在无窗口环境中单元测试。方向口径与参考前端 number-field 一致：
//! 垂直占优时滚轮向上（gpui 正 Y——列表滚动语义中的回退方向）增大、
//! 滚轮向下（负 Y）减小；横向占优或零增量不触发数值变化。 / This file
//! does not read gpui event types; it consumes horizontal/vertical deltas
//! already converted to pixels so it can be unit-tested without a window.
//! The direction semantics match the reference frontend number-field: when
//! vertical motion dominates, wheel up (positive Y in gpui — the backward
//! direction in list-scroll semantics) increases and wheel down (negative
//! Y) decreases; horizontal-dominant or zero deltas never change the value.

/// 滚轮步进方向 / Wheel-step direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WheelStep {
    /// 减小数值 / decrease the value
    Decrement,
    /// 增大数值 / increase the value
    Increment,
}

/// 从像素增量推导垂直滚轮步进方向。 / Derive the vertical wheel-step
/// direction from a pixel delta.
///
/// Params：
/// - `x`（f32）：水平像素增量 / horizontal pixel delta
/// - `y`（f32）：垂直像素增量 / vertical pixel delta
///
/// 返回 / Returns：垂直占优时的方向；否则 `None` / the direction when
/// vertical motion dominates, otherwise `None`
pub(super) fn vertical_wheel_step(x: f32, y: f32) -> Option<WheelStep> {
    if y == 0.0 || y.abs() <= x.abs() {
        return None;
    }
    if y > 0.0 {
        Some(WheelStep::Increment)
    } else {
        Some(WheelStep::Decrement)
    }
}

#[cfg(test)]
mod tests {
    use super::{WheelStep, vertical_wheel_step};

    /// 垂直占优映射必须遵守前端参考：上滚增大、下滚减小；gpui
    /// Windows 输入翻译中上滚为正 Y（见列表 scroll-top 回退语义）。 /
    /// The vertical-dominant mapping must follow the frontend reference:
    /// wheel up increases and wheel down decreases; in gpui's Windows input
    /// translation wheel-up is positive Y (see the backward scroll-top
    /// semantics of lists).
    #[test]
    fn vertical_dominant_delta_maps_to_step_direction() {
        assert_eq!(vertical_wheel_step(0.0, 24.0), Some(WheelStep::Increment));
        assert_eq!(vertical_wheel_step(0.0, -24.0), Some(WheelStep::Decrement));
    }

    /// 横向占优、斜向不分明与零增量都不能误触发数值步进。 / Horizontal
    /// dominance, ambiguous diagonals and zero deltas must never trigger a
    /// numeric step accidentally.
    #[test]
    fn non_vertical_delta_is_ignored() {
        assert_eq!(vertical_wheel_step(24.0, 12.0), None);
        assert_eq!(vertical_wheel_step(12.0, 12.0), None);
        assert_eq!(vertical_wheel_step(0.0, 0.0), None);
    }
}
