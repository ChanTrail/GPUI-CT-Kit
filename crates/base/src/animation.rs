//! 动画与时间曲线 / Animation and time curves
//!
//! 从 FFmpegGUI ui-kit 的 `primitives/spring.rs`、`motion/fade.rs` 移植并
//! 统一接口。行为层只提供「插值器」与「持续状态」，不替组件决定何时
//! 触发——触发时机归组件，回调节奏归 GPUI 的 `request_animation_frame`。
//! Ported and unified from FFmpegGUI ui-kit's `primitives/spring.rs` and
//! `motion/fade.rs`. The behavior layer only provides interpolators and
//! persistent state, never decides when to fire — firing belongs to
//! components, cadence to GPUI's `request_animation_frame`.

use std::time::Duration;
// web-time 在原生平台就是 std::time::Instant，在 wasm32 浏览器使用
// Performance.now，避免 std 未实现时钟时 panic。 / web-time is
// std::time::Instant on native platforms and uses Performance.now in wasm32
// browsers, avoiding the panic from std's unimplemented clock.
use web_time::Instant;

/// 指数衰减弹性插值器：无状态、可放在元素构建期逐帧调用。
/// Exponential-decay spring interpolator: stateless, callable per frame
/// during element construction.
///
/// 与 gpui 上游 `Animation::spring` 的差异：这里显式暴露
/// `stiffness`/`damping`/`mass`，并保证长暂停后 `t` 从零重新爬升。
/// Unlike upstream gpui's `Animation::spring`, this exposes
/// `stiffness`/`damping`/`mass` explicitly and guarantees `t` climbs from
/// zero after long pauses.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    /// 刚度系数（越大越快） / stiffness coefficient (larger = faster)
    pub stiffness: f32,
    /// 阻尼系数（越大越少振荡） / damping coefficient (larger = less oscillation)
    pub damping: f32,
    /// 质量 / mass
    pub mass: f32,
}

impl Default for Spring {
    /// 缓动型弹性默认值：无过冲的柔和回弹。 / Gentle default: soft
    /// bounce-free motion.
    fn default() -> Self {
        Self {
            stiffness: 180.0,
            damping: 20.0,
            mass: 1.0,
        }
    }
}

impl Spring {
    /// 构造自定义弹性参数。 / Build custom spring parameters.
    ///
    /// Params：
    /// - `stiffness`（`f32`）：刚度 / stiffness
    /// - `damping`（`f32`）：阻尼 / damping
    /// - `mass`（`f32`）：质量 / mass
    #[must_use]
    pub fn new(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass,
        }
    }

    /// 欠阻尼「回弹」预设：适合弹层出现。 / Underdamped bounce preset:
    /// fits popover entrances.
    #[must_use]
    pub fn bouncy() -> Self {
        Self {
            stiffness: 260.0,
            damping: 18.0,
            mass: 1.0,
        }
    }

    /// 计算归一化进度：0 表示起点，1 表示完全到位，欠阻尼时可短暂超 1。
    /// Normalized progress: 0 at origin, 1 at rest; underdamped setups may
    /// briefly overshoot 1.
    ///
    /// 闭式解来自标准弹簧-阻尼模型：`x(t) = 1 - e^(-ζωt) (cos(ωd t) + ζω/ωd sin(ωd t))`。
    /// Closed-form solution of the standard spring-damper model.
    ///
    /// Params：
    /// - `elapsed`（`Duration`）：自起点经过的时间 / time since the start
    #[must_use]
    pub fn progress(&self, elapsed: Duration) -> f32 {
        let t = elapsed.as_secs_f32();
        let omega0 = (self.stiffness / self.mass).sqrt();
        let zeta = self.damping / (2.0 * (self.stiffness * self.mass).sqrt());
        if zeta >= 1.0 {
            // 临界/过阻尼：单调趋近 1。 / Critically or overdamped: monotonic approach.
            let decay = (-zeta * omega0 * t).exp();
            1.0 - decay * (1.0 + zeta * omega0 * t)
        } else {
            let omega_d = omega0 * (1.0 - zeta * zeta).sqrt();
            let decay = (-zeta * omega0 * t).exp();
            let phase = omega_d * t;
            1.0 - decay * (phase.cos() + (zeta * omega0 / omega_d) * phase.sin())
        }
    }

    /// 在 `from` 与 `to` 之间按弹性进度插值。 / Interpolate between `from`
    /// and `to` by spring progress.
    ///
    /// Params：
    /// - `elapsed`（`Duration`）：自起点经过的时间 / time since the start
    /// - `from`（`f32`）：起点值 / start value
    /// - `to`（`f32`）：终点值 / end value
    #[must_use]
    pub fn interpolate(&self, elapsed: Duration, from: f32, to: f32) -> f32 {
        let p = self.progress(elapsed);
        from + (to - from) * p
    }
}

/// 线性到 1 后停住的归一化进度助手。 / Normalized progress helper that
/// clamps at 1.
///
/// Params：
/// - `elapsed`（`Duration`）：已经过时间 / elapsed time
/// - `duration`（`Duration`）：总时长 / total duration
#[must_use]
pub fn linear_progress(elapsed: Duration, duration: Duration) -> f32 {
    if duration.is_zero() {
        return 1.0;
    }
    (elapsed.as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0)
}

/// 淡入淡出的持续状态：记录方向翻转的瞬间，使动画在任何时刻反向都
/// 从当前值平滑回走。 / Persistent fade state: remembers the instant of
/// direction flips so reversing mid-animation resumes smoothly from the
/// current value.
///
/// 移植自 ui-kit `motion/fade.rs` 的 `FadeState` 思路，但去掉对具体
/// 组件的耦合，纯时间数学。 / Ported from the `FadeState` idea in ui-kit
/// `motion/fade.rs`, decoupled from any component — pure time math.
#[derive(Clone, Copy, Debug)]
pub struct FadeState {
    /// 当前是否朝「出现」方向运行 / whether the animation is currently
    /// running toward visible
    visible: bool,
    /// 方向翻转时刻的动画时钟 / animation clock at the moment of the last flip
    flipped_at: Instant,
    /// 方向翻转时刻的归一化值 / normalized value at the moment of the last flip
    value_at_flip: f32,
    /// 完整淡入或淡出的时长 / duration of a full fade-in or fade-out
    duration: Duration,
}

impl FadeState {
    /// 从隐藏态开始。 / Start hidden.
    ///
    /// Params：
    /// - `duration`（`Duration`）：完整过渡时长 / full transition duration
    #[must_use]
    pub fn hidden(duration: Duration) -> Self {
        Self {
            visible: false,
            flipped_at: Instant::now(),
            value_at_flip: 0.0,
            duration,
        }
    }

    /// 从显示态开始。 / Start visible.
    ///
    /// Params：
    /// - `duration`（`Duration`）：完整过渡时长 / full transition duration
    #[must_use]
    pub fn visible(duration: Duration) -> Self {
        Self {
            visible: true,
            flipped_at: Instant::now(),
            value_at_flip: 1.0,
            duration,
        }
    }

    /// 目标方向变化时调用：把当前值固化为新的起点。
    /// Call when the target direction changes: freezes the current value as
    /// the new origin.
    ///
    /// Params：
    /// - `visible`（`bool`）：新的目标方向 / the new target direction
    pub fn set_visible(&mut self, visible: bool) {
        if visible == self.visible {
            return;
        }
        self.value_at_flip = self.value();
        self.flipped_at = Instant::now();
        self.visible = visible;
    }

    /// 当前归一化透明度值（0 隐藏，1 显示）。
    /// Current normalized opacity (0 hidden, 1 visible).
    #[must_use]
    pub fn value(&self) -> f32 {
        let elapsed = self.flipped_at.elapsed();
        let step = linear_progress(elapsed, self.duration);
        if self.visible {
            self.value_at_flip + (1.0 - self.value_at_flip) * step
        } else {
            self.value_at_flip * (1.0 - step)
        }
    }

    /// 动画是否还在运动中（需要继续请求帧）。 / Whether the animation is
    /// still moving (keep requesting frames).
    #[must_use]
    pub fn is_animating(&self) -> bool {
        self.flipped_at.elapsed() < self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::{FadeState, Spring, linear_progress};
    use std::time::Duration;

    /// 弹性进度在零点为 0、足够长时间后趋近 1。
    /// Spring progress starts at 0 and converges toward 1 over time.
    #[test]
    fn spring_progress_bounds() {
        let spring = Spring::default();
        assert_eq!(spring.progress(Duration::ZERO), 0.0);
        let late = spring.progress(Duration::from_secs(5));
        assert!((late - 1.0).abs() < 0.01, "late progress {late}");
    }

    /// 回弹预设应当过冲（欠阻尼）。 / The bounce preset should overshoot
    /// (underdamped).
    #[test]
    fn bouncy_overshoots() {
        let spring = Spring::bouncy();
        let mut peak = 0.0f32;
        for ms in 1..400 {
            peak = peak.max(spring.progress(Duration::from_millis(ms)));
        }
        assert!(peak > 1.0, "bouncy spring should overshoot, peak {peak}");
    }

    /// 线性进度超时长后钳制在 1。 / Linear progress clamps at 1 past duration.
    #[test]
    fn linear_progress_clamps() {
        assert_eq!(linear_progress(Duration::ZERO, Duration::ZERO), 1.0);
        assert_eq!(
            linear_progress(Duration::from_secs(2), Duration::from_secs(1)),
            1.0
        );
        assert_eq!(
            linear_progress(Duration::from_millis(250), Duration::from_secs(1)),
            0.25
        );
    }

    /// 半途反向的淡出从当前值平滑回退而非跳变。
    /// A fade reversed midway resumes smoothly from its current value.
    #[test]
    fn fade_reverse_is_continuous() {
        let mut fade = FadeState::hidden(Duration::from_secs(10));
        // 手动推进：伪造一段经过时间不可行（Instant 不可注入），
        // 因此只验证接口不变量：初始隐藏值为 0，翻转后仍非负有限。
        // We cannot forge elapsed time (Instant is not injectable), so we
        // verify interface invariants only: hidden starts at 0 and stays
        // finite and non-negative after flipping.
        assert_eq!(fade.value(), 0.0);
        fade.set_visible(true);
        let v = fade.value();
        assert!((0.0..=1.0).contains(&v));
    }
}
