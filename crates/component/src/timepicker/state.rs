//! 时间选择器状态实体与事件 / Time-picker state entity and events
//!
//! 本实体把时、分、秒三个 [`SpinboxState`] 组合为一个总秒数值对象。
//! 字段级数值域仍各归其位：小时按调用方上限、分钟 `0..=59`、秒
//! `0..=59.99` 且保留厘秒精度；消费方只看到总秒数与
//! [`TimePickerEvent::Changed`]。 / This entity composes three
//! [`SpinboxState`] values — hour, minute and second — into one
//! total-seconds value object. Field-level numeric domains stay in their
//! own lanes: hours use the caller's ceiling, minutes use `0..=59`, and
//! seconds use `0..=59.99` with centisecond precision; consumers only see
//! total seconds and [`TimePickerEvent::Changed`].

use gpui::{App, Context, Entity, EventEmitter, Subscription, Window, prelude::*};

use crate::spinbox::SpinboxState;

use super::time::{compose_seconds, split_seconds};

/// 时间选择器事件 / Time-picker event
#[derive(Debug, Clone)]
pub enum TimePickerEvent {
    /// 总秒数已变化（载荷为新总秒数）/ Total seconds changed (payload is
    /// the new total)
    Changed(f64),
}

/// 时间选择器状态实体 / Time-picker state entity
///
/// 不变量由内部三个 SpinboxState 分别维护：小时/分钟/秒永远位于各自
/// 输入域且文本规范化；本实体只负责组合、拆分与事件转发，不复制数值
/// 钳制逻辑。 / The invariants are maintained by the three internal
/// SpinboxState values: hours/minutes/seconds always stay inside their
/// input domains with normalized text; this entity only composes, splits
/// and forwards events without copying numeric clamping logic.
pub struct TimePickerState {
    /// 小时字段 / hour field
    hour: Entity<SpinboxState>,
    /// 分钟字段 / minute field
    minute: Entity<SpinboxState>,
    /// 秒字段 / second field
    second: Entity<SpinboxState>,
    /// 小时字段上限（程序化写入拆分时仍需同一域口径）/ hour-field
    /// ceiling (programmatic writes still need the same domain semantics
    /// while splitting)
    hour_max: f64,
    /// 订阅保活 / subscription keepalive
    #[allow(dead_code)]
    subs: Vec<Subscription>,
}

impl TimePickerState {
    /// 构造时间选择器状态实体。 / Construct the time-picker state entity.
    ///
    /// Params：
    /// - `window`：&mut Window 窗口句柄 / window handle
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    /// - `seconds`（f64）：初始总秒数（负值/非有限值归零，超出小时上限
    ///   的余量按字段域钳制）/ initial total seconds (negative/non-finite
    ///   values normalize to zero; excess beyond the hour ceiling clamps
    ///   into the field domains)
    /// - `hour_max`（f64）：小时字段上限 / hour-field ceiling
    /// - `second_step`（f64）：秒字段单次步进量 / single step amount of
    ///   the second field
    ///
    /// 返回 / Returns：状态实例 / the state instance
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        seconds: f64,
        hour_max: f64,
        second_step: f64,
    ) -> Self {
        // 防御性归一领域配置：组件调用方传错时不让 f64::clamp panic，
        // 而是退化为最小可用域。 / Defensively normalize the domain
        // configuration: rather than letting f64::clamp panic on a caller
        // mistake, degrade to the smallest usable domain.
        let hour_max = hour_max.max(0.0);
        let second_step = if second_step.is_finite() && second_step > 0.0 {
            second_step
        } else {
            1.0
        };
        let (hour, minute, second) = split_seconds(seconds, hour_max);
        let hour = cx.new(|cx| SpinboxState::new(window, cx, hour, 0.0, hour_max, 1.0, 0));
        let minute = cx.new(|cx| SpinboxState::new(window, cx, minute, 0.0, 59.0, 1.0, 0));
        let second = cx.new(|cx| SpinboxState::new(window, cx, second, 0.0, 59.99, second_step, 2));
        let fields = [hour.clone(), minute.clone(), second.clone()];
        // 任一字段变更都折算成唯一消费口径——总秒数事件。字段事件本身
        // 不外泄，避免消费方重复订阅三个内部实现细节。 / every field
        // change converts into the single consumer-facing semantic — a
        // total-seconds event. Field events themselves never leak, sparing
        // consumers triple subscriptions to internal implementation details.
        let subs = fields
            .into_iter()
            .map(|field| {
                cx.subscribe(&field, |this, _field, _event, cx| {
                    let seconds = this.seconds(cx);
                    cx.emit(TimePickerEvent::Changed(seconds));
                    cx.notify();
                })
            })
            .collect();
        Self {
            hour,
            minute,
            second,
            hour_max,
            subs,
        }
    }

    /// 小时字段实体（呈现层嵌入用）/ Hour field entity (for the
    /// presentation layer to embed)
    ///
    /// 返回 / Returns：小时字段实体 / the hour field entity
    pub(super) fn hour(&self) -> &Entity<SpinboxState> {
        &self.hour
    }

    /// 分钟字段实体（呈现层嵌入用）/ Minute field entity (for the
    /// presentation layer to embed)
    ///
    /// 返回 / Returns：分钟字段实体 / the minute field entity
    pub(super) fn minute(&self) -> &Entity<SpinboxState> {
        &self.minute
    }

    /// 秒字段实体（呈现层嵌入用）/ Second field entity (for the
    /// presentation layer to embed)
    ///
    /// 返回 / Returns：秒字段实体 / the second field entity
    pub(super) fn second(&self) -> &Entity<SpinboxState> {
        &self.second
    }

    /// 读取当前总秒数。 / Read the current total seconds.
    ///
    /// Params：
    /// - `cx`（`&App`）：应用上下文 / app context
    ///
    /// 返回 / Returns：总秒数 / total seconds
    pub fn seconds(&self, cx: &App) -> f64 {
        compose_seconds(
            self.hour.read(cx).value(),
            self.minute.read(cx).value(),
            self.second.read(cx).value(),
        )
    }

    /// 写入总秒数并拆分回三个字段。 / Write total seconds and split them
    /// back into the three fields.
    ///
    /// Params：
    /// - `seconds`（f64）：目标总秒数 / target total seconds
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_seconds(&mut self, seconds: f64, cx: &mut Context<Self>) {
        let previous = self.seconds(cx);
        let (hour, minute, second) = split_seconds(seconds, self.hour_max);
        // 三个字段静默写入后只在最终总秒数上外发一次组合事件。gpui
        // 事件延迟投递，若逐字段外发，订阅者会重复收到同一次程序化
        // 写入。 / write the three fields quietly, then emit one composite
        // event at the final total seconds. gpui events are delivered
        // lazily, so per-field emission would make subscribers receive the
        // same programmatic write repeatedly.
        self.hour
            .update(cx, |state, cx| state.set_value_quietly(hour, cx));
        self.minute
            .update(cx, |state, cx| state.set_value_quietly(minute, cx));
        self.second
            .update(cx, |state, cx| state.set_value_quietly(second, cx));
        let current = self.seconds(cx);
        if current != previous {
            cx.emit(TimePickerEvent::Changed(current));
            cx.notify();
        }
    }

    /// 提交三个字段中仍在编辑态的直输文本，不外发字段变更事件。 /
    /// Commit typed text still in edit state across the three fields
    /// without emitting field-change events.
    ///
    /// 对话框确认按钮必须先调用本方法，原因与 SpinboxState 的静默提交
    /// 相同：鼠标点击可能先于输入框失焦。 / Dialog confirm buttons must
    /// call this first for the same reason as SpinboxState's quiet commit:
    /// the mouse click can precede input blur.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn commit_pending_inputs(&mut self, cx: &mut Context<Self>) {
        for field in [self.hour.clone(), self.minute.clone(), self.second.clone()] {
            field.update(cx, |state, cx| state.commit_pending_input(cx));
        }
    }
}

impl EventEmitter<TimePickerEvent> for TimePickerState {}

#[cfg(test)]
mod tests {
    use super::{TimePickerEvent, TimePickerState};
    use crate::theme::Theme;
    use gpui::prelude::*;
    use gpui::{Context, Entity, Render, Subscription, TestAppContext};
    use std::cell::RefCell;
    use std::rc::Rc;

    /// 时间选择器状态探针视图。 / Time-picker state probe view.
    struct Harness {
        _picker: Entity<TimePickerState>,
        emissions: Rc<RefCell<Vec<f64>>>,
        _subscription: Subscription,
    }

    impl Render for Harness {
        /// 状态测试不需要可见控件，渲染空根节点即可。 / State tests need
        /// no visible control, so an empty root node is enough.
        ///
        /// Params：
        /// - `_window`（`&mut gpui::Window`）：窗口上下文（未使用） / window context (unused)
        /// - `_cx`（`&mut Context<Self>`）：视图上下文（未使用） / view context (unused)
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut Context<Self>,
        ) -> impl IntoElement {
            gpui::div()
        }
    }

    /// 搭建时间选择器状态探针。 / Build the time-picker state probe.
    ///
    /// Params：
    /// - `cx`（`&mut TestAppContext`）：测试应用上下文 / test app context
    /// - `seconds`（`f64`）：初始总秒数 / initial total seconds
    fn harness(
        cx: &mut TestAppContext,
        seconds: f64,
    ) -> (
        gpui::VisualTestContext,
        Entity<TimePickerState>,
        Rc<RefCell<Vec<f64>>>,
    ) {
        cx.update(Theme::init);
        let picker_slot = Rc::new(RefCell::new(None));
        let picker_fill = picker_slot.clone();
        let emissions = Rc::new(RefCell::new(Vec::new()));
        let emissions_for_view = emissions.clone();
        let (_view, cx) = cx.add_window_view(move |window, cx| {
            let picker = cx.new(|cx| TimePickerState::new(window, cx, seconds, 999.0, 0.1));
            let subscription =
                cx.subscribe(&picker, move |this: &mut Harness, _picker, event, _cx| {
                    let TimePickerEvent::Changed(value) = event;
                    this.emissions.borrow_mut().push(*value);
                });
            *picker_fill.borrow_mut() = Some(picker.clone());
            Harness {
                _picker: picker,
                emissions: emissions_for_view,
                _subscription: subscription,
            }
        });
        let picker = picker_slot.borrow().clone().expect("picker captured");
        (cx, picker, emissions)
    }

    /// 字段步进必须折算为一个总秒数事件。 / Field stepping must convert
    /// into one total-seconds event.
    #[gpui::test]
    fn field_step_emits_composed_total_seconds(cx: &mut TestAppContext) {
        let (mut cx, picker, emissions) = harness(cx, 3661.25);
        let hour = cx.read_entity(&picker, |picker, _| picker.hour().clone());
        cx.update_entity(&hour, |hour, cx| hour.increment(cx));
        cx.run_until_parked();

        assert_eq!(
            cx.read_entity(&picker, |picker, cx| picker.seconds(cx)),
            7261.25
        );
        assert_eq!(*emissions.borrow(), vec![7261.25]);
    }

    /// 程序化写入必须拆分三个字段且只外发一次组合事件。 / Programmatic
    /// writes must split across the three fields and emit only one composite
    /// event.
    #[gpui::test]
    fn programmatic_write_splits_fields_and_coalesces_event(cx: &mut TestAppContext) {
        let (mut cx, picker, emissions) = harness(cx, 0.0);
        cx.update_entity(&picker, |picker, cx| picker.set_seconds(3723.45, cx));
        cx.run_until_parked();

        let parts = cx.read_entity(&picker, |picker, cx| {
            (
                picker.hour().read(cx).value(),
                picker.minute().read(cx).value(),
                picker.second().read(cx).value(),
            )
        });
        assert_eq!(parts, (1.0, 2.0, 3.45));
        assert_eq!(*emissions.borrow(), vec![3723.45]);
    }

    /// 确认前静默提交必须读取未失焦文本且不制造额外组合事件。 /
    /// Pre-confirm quiet commits must read unblurred typed text without
    /// creating extra composite events.
    #[gpui::test]
    fn quiet_pending_commit_reads_typed_text_without_event(cx: &mut TestAppContext) {
        let (mut cx, picker, emissions) = harness(cx, 0.0);
        let hour = cx.read_entity(&picker, |picker, _| picker.hour().clone());
        let input = cx.read_entity(&hour, |hour, _| hour.input().clone());
        cx.update_entity(&input, |input, cx| input.set_value("2", cx));
        cx.update_entity(&picker, |picker, cx| picker.commit_pending_inputs(cx));

        assert_eq!(
            cx.read_entity(&picker, |picker, cx| picker.seconds(cx)),
            7200.0
        );
        assert!(
            emissions.borrow().is_empty(),
            "静默提交不得外发组合 Changed"
        );
    }
}
