//! 文本光标的可见性与闪烁控制 / Caret visibility and blink control
//!
//! 本模块只决定光标是否显示、如何闪烁；光标的绘制位置由文本布局决定。
//! 光标通过订阅事件源感知用户操作：操作后保持一个完整间隔可见，再恢复闪烁。
//! This module decides only whether the caret shows and how it blinks; the
//! text layout decides where it is drawn. The caret senses user activity by
//! subscribing to an emitter: it stays visible for one full interval after
//! each action, then resumes blinking.
use gpui::{Context, Entity, EventEmitter, Subscription};
use smallvec::SmallVec;
use std::time::Duration;

/// 常规的光标闪烁间隔，500 毫秒。 / The usual caret blink interval, 500 milliseconds.
pub const BLINK_INTERVAL_500MS: Duration = Duration::from_millis(500);

/// 由 [`EditableTextState`](crate::input::EditableTextState) 之类的实体发出、
/// 供 [`Caret`] 监听的事件。
/// Events that an entity such as [`EditableTextState`](crate::input::EditableTextState)
/// emits for a [`Caret`] to hear.
pub enum CaretNotify {
    /// 用户进行了操作，例如输入或移动光标。光标在一个完整闪烁间隔内
    /// 保持可见，随后恢复闪烁。
    /// The user acted, such as by typing or moving the caret. The caret stays
    /// visible for one full blink interval, and then resumes blinking.
    PauseBlinking,
}

/// 控制光标是否可见以及是否闪烁。
///
/// 文本布局决定光标绘制在哪里，本类型只决定它是否显示。闪烁默认关闭，
/// 因此获得焦点的光标在你设置闪烁间隔之前一直保持可见。
///
/// 用 [`Caret::subscribe_to`] 把光标挂到元素的状态上，此后用户操作会
/// 重启闪烁周期。示例见[模块文档](crate::input)。
/// Controls whether the caret is visible and whether it blinks.
///
/// The text layout decides where the caret is drawn. This type decides only
/// whether it shows. Blinking is disabled by default, so a focused caret stays
/// visible until you set a blink interval.
///
/// Attach a caret to an element's state with [`Caret::subscribe_to`]. Then
/// user actions restart the blink cycle. See the
/// [module documentation](crate::input) for an example.
#[derive(Default)]
pub struct Caret {
    /// 闪烁时光标先可见、后不可见的时长。
    /// How long the caret is visible, and then invisible, while blinking.
    interval: Duration,
    /// 闪烁计时器代次，用于识别并作废过期的计时任务。
    /// Blink-ticker generation, used to identify and invalidate stale timer tasks.
    generation: usize,
    /// 光标在当前帧是否可见 / Whether the caret is presently visible in this frame
    visible: bool,
    /// 光标所在 EditableText 元素当前是否获得焦点。
    /// 只有处于焦点状态时光标才有资格闪烁。
    /// Whether the caret's EditableText element is currently focused.
    /// Caret is only eligible to be blinking if currently focused.
    has_focus: bool,
    /// 持有的订阅句柄，仅为维持订阅存活而存在（丢弃即退订）。
    /// Held subscription handles, kept only to keep subscriptions alive (dropping unsubscribes).
    #[allow(dead_code)]
    subscriptions: SmallVec<[Subscription; 2]>,
}

impl Caret {
    /// 返回闪烁时光标先可见、后不可见的时长。
    ///
    /// 时长为零表示光标不闪烁。
    /// Returns how long the caret is visible, and then invisible, while blinking.
    ///
    /// A zero duration means the caret doesn't blink.
    pub fn blink_interval(&self) -> Duration {
        self.interval
    }

    /// 设置闪烁时光标先可见、后不可见的时长。
    ///
    /// 时长为零则关闭闪烁。
    /// Sets how long the caret is visible, and then invisible, while blinking.
    ///
    /// A zero duration turns blinking off.
    ///
    /// Params：
    /// - `interval`（`Duration`）：闪烁间隔 / blink interval
    pub fn set_blink_interval(&mut self, interval: Duration) {
        self.interval = interval;
    }

    /// 返回把闪烁间隔设为 `interval` 的此光标。
    ///
    /// 时长为零则关闭闪烁。即使光标先于使用它的元素构造，该间隔也会生效。
    /// Returns this caret with the blink interval set to `interval`.
    ///
    /// A zero duration turns blinking off. The interval applies to the caret even when it is
    /// constructed before the element that uses it.
    ///
    /// Params：
    /// - `interval`（`Duration`）：闪烁间隔 / blink interval
    pub fn with_blink_interval(mut self, interval: Duration) -> Self {
        self.set_blink_interval(interval);
        self
    }

    /// 返回闪烁间隔为 [`BLINK_INTERVAL_500MS`] 的此光标。
    ///
    /// 默认光标不闪烁，常规闪烁频率请调用此方法。
    /// Returns this caret with a blink interval of [`BLINK_INTERVAL_500MS`].
    ///
    /// The default caret doesn't blink, so call this for the usual blink rate.
    pub fn with_blink_interval_500ms(self) -> Self {
        self.with_blink_interval(BLINK_INTERVAL_500MS)
    }

    /// 监听来自 `emitter` 的 [`CaretNotify`] 事件。
    ///
    /// 订阅与此光标同寿，丢弃光标即结束订阅。每个事件源只应调用一次，
    /// 因为每次调用都会新增一个订阅。
    /// Listens for [`CaretNotify`] events from `emitter`.
    ///
    /// The subscription lives as long as this caret. Dropping the caret ends it.
    /// Call this once per emitter, because each call adds another subscription.
    ///
    /// Params：
    /// - `emitter`（`&Entity<E>`）：发出 [`CaretNotify`] 事件的实体 / entity emitting [`CaretNotify`] events
    /// - `cx`（`&mut Context<Self>`）：光标实体的上下文 / context of the caret entity
    pub fn subscribe_to<E>(&mut self, emitter: &Entity<E>, cx: &mut Context<Self>)
    where
        E: EventEmitter<CaretNotify>,
    {
        let handle = cx.subscribe(emitter, |state, _emitter, event, cx| match event {
            CaretNotify::PauseBlinking => {
                if state.interval.is_zero() || !state.has_focus {
                    return;
                }

                // 用户操作后，让光标在一个完整间隔内保持可见。
                // Leave the caret visible for one complete interval after user activity.
                state.visible = true;
                state.restart_blink_ticker(cx);
                cx.notify();
            }
        });
        self.subscriptions.push(handle);
    }

    /// 在 prepaint 期间处理更新，并返回光标当前是否可见。
    /// Processes updates during prepaint and returns whether the caret is currently visible.
    ///
    /// Params：
    /// - `is_focused`（`bool`）：元素当前是否获得焦点 / whether the element is currently focused
    /// - `cx`（`&mut Context<Self>`）：光标实体的上下文 / context of the caret entity
    pub(super) fn update_focus(&mut self, is_focused: bool, cx: &mut Context<Self>) -> bool {
        if self.has_focus != is_focused {
            self.has_focus = is_focused;
            self.visible = is_focused;

            if is_focused && !self.interval.is_zero() {
                self.restart_blink_ticker(cx);
            } else {
                self.generation = self.generation.wrapping_add(1);
            }

            cx.notify();
        }

        is_focused && (self.interval.is_zero() || self.visible)
    }

    /// 重启闪烁计时器：推进代次，使旧的计时任务失效后再起一轮。
    /// Restart the blink ticker: bumps the generation so older timer tasks go stale.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：光标实体的上下文 / context of the caret entity
    fn restart_blink_ticker(&mut self, cx: &mut Context<Self>) {
        let generation = self.generation.wrapping_add(1);
        self.generation = generation;

        let interval = self.interval;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(interval).await;

            let Some(this) = this.upgrade() else { return };
            this.update(cx, |this, cx| {
                if this.generation != generation || !this.has_focus || this.interval.is_zero() {
                    return;
                }

                this.visible = !this.visible;
                cx.notify();
                this.restart_blink_ticker(cx);
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, TestAppContext};

    /// 测试用事件源。 / Test event emitter.
    struct CaretEventEmitter;
    impl EventEmitter<CaretNotify> for CaretEventEmitter {}

    /// 可见性跟随焦点、用户操作与失焦。 / Visibility tracks focus, user activity and blur.
    #[gpui::test]
    fn visibility_tracks_focus_activity_and_blur(cx: &mut TestAppContext) {
        let interval = Duration::from_millis(10);
        let emitter = cx.new(|_| CaretEventEmitter);
        let caret = cx.new(|cx| {
            let mut caret = Caret::default().with_blink_interval(interval);
            caret.subscribe_to(&emitter, cx);
            caret
        });

        caret.update(cx, |caret, cx| assert!(caret.update_focus(true, cx)));

        cx.run_until_parked();

        cx.advance_clock(interval);
        cx.run_until_parked();
        assert!(!cx.read(|cx| caret.read(cx).visible));

        emitter.update(cx, |_, cx| cx.emit(CaretNotify::PauseBlinking));

        cx.run_until_parked();
        assert!(cx.read(|cx| caret.read(cx).visible));

        cx.advance_clock(interval);
        cx.run_until_parked();
        assert!(!cx.read(|cx| caret.read(cx).visible));

        caret.update(cx, |caret, cx| assert!(!caret.update_focus(false, cx)));

        cx.advance_clock(interval);
        cx.run_until_parked();
        assert!(!cx.read(|cx| caret.read(cx).visible));
    }
}
