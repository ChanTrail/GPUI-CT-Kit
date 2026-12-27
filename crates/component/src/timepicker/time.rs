//! 时间选择器时/分/秒纯换算 / Pure hour/minute/second conversion for the time picker
//!
//! 本文件不依赖 gpui 实体或窗口环境，只承载可单元测试的数学口径。
//! 输入总秒数先按 UI 显示精度归一到厘秒，避免播放器位置中的二进制
//! 浮点尾数让秒字段出现 `1.259999...` 一类伪精度。 / This file depends
//! on neither gpui entities nor a windowed environment; it only carries
//! unit-testable mathematical semantics. Input total seconds normalize to
//! centiseconds at the UI display precision first, preventing binary
//! floating tails in player positions from producing false precision such
//! as `1.259999...` in the second field.

/// 一分钟秒数。 / Seconds in one minute.
const SECONDS_PER_MINUTE: f64 = 60.0;
/// 一小时秒数。 / Seconds in one hour.
const SECONDS_PER_HOUR: f64 = 3600.0;
/// 秒字段上限（厘秒精度）。 / Second-field ceiling (centisecond precision).
const SECOND_FIELD_MAX: f64 = 59.99;

/// 把总秒数拆分为时/分/秒三个字段。 / Split total seconds into hour,
/// minute and second fields.
///
/// 负值与非有限值先归零；小时字段最多到 `hour_max`，超出小时的余量
/// 仍受分钟/秒各自输入域钳制。字段值本身不在此取整——秒字段保留厘
/// 秒精度，由下层 SpinboxState 统一格式化。 / Negative and non-finite
/// values normalize to zero first; the hour field stops at `hour_max`,
/// while excess remainder still clamps into the minute/second input
/// domains. The field values themselves are not truncated here — the
/// second field retains centisecond precision and the underlying
/// SpinboxState owns uniform formatting.
///
/// Params：
/// - `seconds`（f64）：总秒数 / total seconds
/// - `hour_max`（f64）：小时字段上限 / hour-field ceiling
///
/// 返回 / Returns：`(小时, 分钟, 秒)` / `(hours, minutes, seconds)`
pub(super) fn split_seconds(seconds: f64, hour_max: f64) -> (f64, f64, f64) {
    let seconds = if seconds.is_finite() {
        seconds.max(0.0)
    } else {
        0.0
    };
    // 厘秒归一只消除二进制浮点尾数，不提高 UI 精度口径。 / Centisecond
    // normalization only removes binary floating tails; it does not raise
    // the UI precision beyond its declared centisecond semantics.
    let seconds = (seconds * 100.0).round() / 100.0;
    let hour = (seconds / SECONDS_PER_HOUR).floor().min(hour_max.max(0.0));
    let remainder = seconds - hour * SECONDS_PER_HOUR;
    let minute = (remainder / SECONDS_PER_MINUTE)
        .floor()
        .min(SECONDS_PER_MINUTE - 1.0);
    let second = (remainder - minute * SECONDS_PER_MINUTE).clamp(0.0, SECOND_FIELD_MAX);
    (hour, minute, second)
}

/// 把时/分/秒字段合成总秒数。 / Compose hour, minute and second fields
/// into total seconds.
///
/// Params：
/// - `hour`（f64）：小时 / hours
/// - `minute`（f64）：分钟 / minutes
/// - `second`（f64）：秒 / seconds
///
/// 返回 / Returns：总秒数 / total seconds
pub(super) fn compose_seconds(hour: f64, minute: f64, second: f64) -> f64 {
    hour * SECONDS_PER_HOUR + minute * SECONDS_PER_MINUTE + second
}

#[cfg(test)]
mod tests {
    use super::{compose_seconds, split_seconds};

    /// 常规拆分必须保持分钟/秒字段位于各自输入域。 / Ordinary splitting
    /// must keep minute/second fields inside their input domains.
    #[test]
    fn split_seconds_stays_in_field_domains() {
        assert_eq!(split_seconds(0.0, 999.0), (0.0, 0.0, 0.0));
        assert_eq!(split_seconds(3661.25, 999.0), (1.0, 1.0, 1.25));
        let (hour, minute, second) = split_seconds(3599.99, 999.0);
        assert_eq!((hour, minute), (0.0, 59.0));
        assert!(second <= 59.99);
    }

    /// 非法与超限输入必须收敛到可展示域，不向控件传播 NaN/负值。 /
    /// Invalid and excessive input must converge into the displayable
    /// domain without propagating NaN or negative values into controls.
    #[test]
    fn split_seconds_clamps_invalid_and_extreme_values() {
        assert_eq!(split_seconds(-5.0, 999.0), (0.0, 0.0, 0.0));
        assert_eq!(split_seconds(f64::NAN, 999.0), (0.0, 0.0, 0.0));
        let (hour, minute, second) = split_seconds(99999999.0, 999.0);
        assert_eq!(hour, 999.0);
        assert!(minute <= 59.0);
        assert!(second <= 59.99);
    }

    /// 拆分/合成在正常域内必须互逆。 / Splitting and composition must
    /// be inverse inside the normal domain.
    #[test]
    fn compose_seconds_inverts_split_in_normal_domain() {
        let (hour, minute, second) = split_seconds(3723.45, 999.0);
        assert!((compose_seconds(hour, minute, second) - 3723.45).abs() < 0.001);
    }
}
