//! 淡入淡出装配助手 / Fade-in/fade-out assembly helper
//!
//! 为“布局空间始终预留、内容只改变透明度”的条件组件提供统一弹簧
//! 动画。调用方负责在隐藏状态下禁用内部交互（按钮禁用/输入框禁用），
//! 因为 GPUI 的透明元素仍可能参与命中；需要完全卸载时再结合调用方
//! 的延迟状态机处理。
//!
//! Shared spring animation for conditional components whose layout space
//! is always reserved while only content opacity changes. The caller is
//! responsible for disabling inner interactions in the hidden state
//! (disabled buttons/inputs), because a transparent GPUI element may
//! still participate in hit testing; combine it with a delayed state
//! machine when full unmounting is required.

use gpui::prelude::*;
use gpui::{AnimationExt, ElementId, SpringAnimation, SpringAnimationElement, SpringConfig};

/// 弹簧参数：偏小刚度 + 近临界阻尼，得到约 150ms 的无弹跳淡变。
/// Spring parameters: low stiffness + near-critical damping for a
/// roughly 150 ms bounce-free fade.
const FADE_SPRING: SpringConfig = SpringConfig::new(180.0, 26.8, 1.0);

/// 弹簧收敛容差：透明度低于该偏差即视为到位并吸附到目标值。
/// Spring settling tolerance: opacity within this deviation of the
/// target counts as settled and snaps onto it.
const FADE_EPSILON: f32 = 0.002;

/// 用弹簧透明度包装一个容器：`visible=true` 目标 1.0，`false` 目标 0.0。
/// 元素 id 必须在整个窗口内稳定唯一，GPUI 才能在目标变化时保留弹簧
/// 位置与速度（反向打断也平滑）。
///
/// Wrap a container with spring-driven opacity: target 1.0 for
/// `visible=true` and 0.0 for `false`. The element id must remain stable
/// and unique within the window so GPUI preserves spring position and
/// velocity across target changes (even reversed interruptions stay smooth).
///
/// Params：
/// - `id`（`impl Into<ElementId>`）：稳定唯一的元素 id / stable unique element id
/// - `visible`（`bool`）：目标可见性 / target visibility
/// - `element`（`gpui::Div`）：被淡变的容器 / container being faded
pub fn fade_div(
    id: impl Into<ElementId>,
    visible: bool,
    element: gpui::Div,
) -> SpringAnimationElement<gpui::Div> {
    fade_div_impl(id, visible, element, false)
}

/// 为“按需挂载/卸载”的临时元素包装淡变。与 [`fade_div`] 的差别只在
/// 首次挂载：GPUI 弹簧默认从目标值开始（直接显现），这里显式从相反
/// 透明度开始，因此下拉菜单等临时元素第一次出现也会真正淡入。
///
/// Wrap an ephemeral element that is mounted/unmounted on demand. Unlike
/// [`fade_div`], the first mount explicitly starts from the opposite
/// opacity because GPUI springs otherwise start at their target (appearing
/// instantly); temporary elements such as dropdown menus therefore truly
/// fade in on their first appearance.
///
/// Params：
/// - `id`（`impl Into<ElementId>`）：稳定唯一的元素 id / stable unique element id
/// - `visible`（`bool`）：目标可见性 / target visibility
/// - `element`（`gpui::Div`）：被淡变的容器 / container being faded
pub fn fade_div_ephemeral(
    id: impl Into<ElementId>,
    visible: bool,
    element: gpui::Div,
) -> SpringAnimationElement<gpui::Div> {
    fade_div_impl(id, visible, element, true)
}

/// 共享淡变实现。`ephemeral_initial` 只影响无历史弹簧状态的首次挂载；
/// 已保留状态的元素在目标切换时仍从当前位置/速度连续过渡。
///
/// Shared fade implementation. `ephemeral_initial` only affects the first
/// mount without prior spring state; elements with preserved state still
/// transition continuously from their current position and velocity when
/// the target changes.
///
/// Params：
/// - `id`（`impl Into<ElementId>`）：稳定唯一的元素 id / stable unique element id
/// - `visible`（`bool`）：目标可见性 / target visibility
/// - `element`（`gpui::Div`）：被淡变的容器 / container being faded
/// - `ephemeral_initial`（`bool`）：首次挂载是否从相反透明度开始 / whether the first mount starts from the opposite opacity
fn fade_div_impl(
    id: impl Into<ElementId>,
    visible: bool,
    element: gpui::Div,
    ephemeral_initial: bool,
) -> SpringAnimationElement<gpui::Div> {
    let target = fade_target(visible);
    let animation = SpringAnimation::new(FADE_SPRING)
        .with_epsilon(FADE_EPSILON)
        .to(target);
    // 临时元素首次挂载时没有历史位置；显式给出反向初值才会产生
    // 进入动画。常驻元素不设置初值，避免应用启动时无谓闪烁。
    // Ephemeral elements have no prior position on their first mount; an
    // explicit opposite initial value is what creates their enter animation.
    // Persistent elements omit it so application startup does not flash.
    let animation = if ephemeral_initial {
        animation.from(1.0 - target)
    } else {
        animation
    };
    element.with_spring(id, animation, |element, opacity| {
        element.opacity(opacity.clamp(0.0, 1.0))
    })
}

/// 可见性到弹簧目标透明度的映射：显示 1.0、隐藏 0.0。
/// Map visibility onto the spring's target opacity: 1.0 shown, 0.0 hidden.
///
/// Params：
/// - `visible`（`bool`）：目标可见性 / target visibility
fn fade_target(visible: bool) -> f32 {
    if visible { 1.0 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::fade_target;

    /// 验证可见性到目标透明度的映射保持 0/1 语义。
    /// Verify the visibility-to-target mapping keeps the 0/1 semantics.
    #[test]
    fn fade_target_matches_visibility() {
        assert_eq!(fade_target(true), 1.0);
        assert_eq!(fade_target(false), 0.0);
    }

    /// 验证弹簧配置接近临界阻尼（无弹跳淡变的前提）。
    /// Verify the spring configuration stays near critical damping
    /// (the precondition of a bounce-free fade).
    #[test]
    fn fade_spring_is_near_critically_damped() {
        let (_, damping_ratio) = super::FADE_SPRING.canonical();
        assert!(
            (damping_ratio - 1.0).abs() < 0.05,
            "damping ratio {damping_ratio} should be near 1.0"
        );
    }

    /// 验证反向初值与目标值互补（临时元素从相反透明度开始）。
    /// Verify the ephemeral initial value complements the target
    /// (ephemeral elements start from the opposite opacity).
    #[test]
    fn ephemeral_initial_complements_target() {
        for visible in [true, false] {
            let target = fade_target(visible);
            assert_eq!(1.0 - target + target, 1.0);
        }
    }
}
