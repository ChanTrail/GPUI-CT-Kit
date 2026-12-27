//! 微调框按住重复节奏 / Spinbox press-and-hold repeat cadence
//!
//! 节奏常量对齐参考前端 number-field：首次按下立即步进一次，按住
//! 400ms 后开始重复，随后每 60ms 步进一次。独立成纯常量文件，既让
//! 状态机与测试共享同一口径，也避免把交互节奏散落在多个事件回调中。
//! / The cadence constants follow the reference frontend number-field:
//! the initial press steps once immediately, repetition begins after
//! holding for 400ms, and further steps repeat every 60ms. Keeping them
//! in a pure constant file lets the state machine and tests share one
//! authority instead of scattering interaction cadence across multiple
//! event callbacks.

use std::time::Duration;

/// 首次重复前的按住延迟 / hold delay before the first repetition
pub(super) const HOLD_DELAY: Duration = Duration::from_millis(400);

/// 持续按住时的重复间隔 / repeat interval while the press continues
pub(super) const REPEAT_INTERVAL: Duration = Duration::from_millis(60);

#[cfg(test)]
mod tests {
    use super::{HOLD_DELAY, REPEAT_INTERVAL};
    use std::time::Duration;

    /// 节奏契约必须与参考 number-field 保持一致。 / The cadence
    /// contract must stay aligned with the reference number-field.
    #[test]
    fn repeat_cadence_matches_reference() {
        assert_eq!(HOLD_DELAY, Duration::from_millis(400));
        assert_eq!(REPEAT_INTERVAL, Duration::from_millis(60));
    }
}
