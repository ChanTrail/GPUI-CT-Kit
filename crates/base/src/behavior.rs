//! 通用交互行为原语 / Generic interaction behavior primitives
//!
//! 聚焦、点击、悬停、键盘四类横切行为的可复用小块。这些不是组件，
//! 而是组件内部状态机反复用到的纯逻辑：它们不触碰样式，也不假设
//! 任何上层实体类型。 / Reusable pieces of the four cross-cutting
//! behaviors: focus, click, hover, keyboard. These are not components but
//! pure logic used repeatedly inside component state machines; they touch
//! no styling and assume nothing about upper-level entity types.

use gpui::{MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point, px};
use std::time::Duration;
// web-time 在原生平台就是 std::time::Instant，在 wasm32 浏览器使用
// Performance.now，避免 std 未实现时钟时 panic。 / web-time is
// std::time::Instant on native platforms and uses Performance.now in wasm32
// browsers, avoiding the panic from std's unimplemented clock.
use web_time::Instant;

/// 双击判定的时间窗。 / Time window for double-click detection.
pub const DOUBLE_CLICK_WINDOW: Duration = Duration::from_millis(500);

/// 双击判定的空间容差：指针移动超出此距离即不视为同一位置。
/// Spatial tolerance for double-click detection: movement beyond this
/// distance breaks positional identity.
pub const DOUBLE_CLICK_SLOP: Pixels = px(4.0);

/// 连击计数器：跟踪同一位置的连续点击次数（单击/双击/三击）。
/// Click-run counter: tracks consecutive click counts at the same position
/// (single/double/triple click).
///
/// 输入引擎的三击选行、树列表的双击展开都依赖这套判定。
/// Triple-click line selection in the input engine and double-click
/// expansion in tree lists both rely on this detection.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClickCounter {
    /// 上次点击时刻 / instant of the last click
    last_at: Option<Instant>,
    /// 上次点击位置 / position of the last click
    last_pos: Point<Pixels>,
    /// 当前连击数 / current run length
    count: u32,
}

impl ClickCounter {
    /// 登记一次按下并返回连击序号（1=单击，2=双击，3=三击）。
    /// Register one press and return the run ordinal (1 single, 2 double,
    /// 3 triple).
    ///
    /// Params：
    /// - `position`（`Point<Pixels>`）：按下位置 / press position
    pub fn press(&mut self, position: Point<Pixels>) -> u32 {
        let now = Instant::now();
        let consecutive = self.last_at.is_some_and(|at| {
            now.duration_since(at) <= DOUBLE_CLICK_WINDOW
                && (position.x - self.last_pos.x).abs() <= DOUBLE_CLICK_SLOP
                && (position.y - self.last_pos.y).abs() <= DOUBLE_CLICK_SLOP
        });
        self.count = if consecutive { self.count + 1 } else { 1 };
        self.last_at = Some(now);
        self.last_pos = position;
        self.count
    }

    /// 当前连击数（未点击时为 0）。 / Current run length (0 before any click).
    #[must_use]
    pub fn count(&self) -> u32 {
        self.count
    }
}

/// 拖拽会话的按下/抬起配对：只在「同按钮按下后未抬起」期间视为拖拽中。
/// Press/release pairing for drag sessions: a drag counts only while the
/// same button is still held after its press.
#[derive(Clone, Copy, Debug, Default)]
pub struct DragSession {
    /// 按下按钮与起点 / the pressed button and its origin
    active: Option<(MouseButton, Point<Pixels>)>,
}

impl DragSession {
    /// 按下时调用：开启会话。 / Call on press: opens the session.
    ///
    /// Params：
    /// - `event`（`&MouseDownEvent`）：按下事件 / the press event
    pub fn begin(&mut self, event: &MouseDownEvent) {
        self.active = Some((event.button, event.position));
    }

    /// 抬起时调用：同按钮则关闭会话并返回是否曾是活跃拖拽。
    /// Call on release: closes the session for the same button and reports
    /// whether a drag was active.
    ///
    /// Params：
    /// - `event`（`&MouseUpEvent`）：抬起事件 / the release event
    pub fn end(&mut self, event: &MouseUpEvent) -> bool {
        match self.active {
            Some((button, _)) if button == event.button => {
                self.active = None;
                true
            }
            _ => false,
        }
    }

    /// 是否处于拖拽中。 / Whether a drag is in progress.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// 拖拽起点（未激活时为 `None`）。 / The drag origin (`None` when inactive).
    #[must_use]
    pub fn origin(&self) -> Option<Point<Pixels>> {
        self.active.map(|(_, origin)| origin)
    }
}

#[cfg(test)]
mod tests {
    use super::{ClickCounter, DOUBLE_CLICK_WINDOW};
    use gpui::{point, px};
    use std::thread::sleep;

    /// 同位置快速连击应累计；超窗后重新计数。 / Rapid clicks at the same
    /// position accumulate; counts restart after the window lapses.
    #[test]
    fn click_run_accumulates_and_resets() {
        let mut counter = ClickCounter::default();
        let pos = point(px(10.0), px(10.0));
        assert_eq!(counter.press(pos), 1);
        assert_eq!(counter.press(pos), 2);
        assert_eq!(counter.press(pos), 3);
        sleep(DOUBLE_CLICK_WINDOW + std::time::Duration::from_millis(20));
        assert_eq!(counter.press(pos), 1);
    }

    /// 偏离位置视为新的连击。 / Position drift starts a new run.
    #[test]
    fn position_drift_breaks_run() {
        let mut counter = ClickCounter::default();
        assert_eq!(counter.press(point(px(10.0), px(10.0))), 1);
        assert_eq!(counter.press(point(px(40.0), px(10.0))), 1);
    }
}
