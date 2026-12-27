//! 数值组件故事 / Numeric-component story
//!
//! Spinbox（浮点微调）、Stepper（整数步进）、NumberField（水平数字字段）、
//! TimePicker（时间选择）同页矩阵。 / Spinbox (float spinner), Stepper
//! (integer stepper), NumberField (horizontal number field) and TimePicker
//! on one matrix page.

use gpui::{App, Context, Entity, Render, SharedString, Window, div, prelude::*};
use gpui_ct_kit::component::ActiveTheme;
use gpui_ct_kit::{
    NumberField, Spinbox, SpinboxEvent, SpinboxState, Stepper, StepperEvent, StepperState,
    TimePicker, TimePickerEvent, TimePickerState,
};

use super::{make_story, page, row, section};

/// 数值组件故事视图。 / Numeric-component story view.
pub struct NumberStory {
    /// 浮点微调 / float spinbox
    spinbox: Entity<SpinboxState>,
    /// 整数步进 / integer stepper
    stepper: Entity<StepperState>,
    /// 水平数字字段 / horizontal number field
    number_field: Entity<SpinboxState>,
    /// 时间选择 / time picker
    timepicker: Entity<TimePickerState>,
    /// 事件回显 / event echo
    echo: SharedString,
    /// 事件订阅保活 / event-subscription keepalive
    _subscriptions: Vec<gpui::Subscription>,
}

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |window, cx| {
        let spinbox = cx.new(|cx| SpinboxState::new(window, cx, 2.5, 0.0, 10.0, 0.5, 2));
        let stepper = cx.new(|cx| StepperState::new(window, cx, 3, 0, 10));
        let number_field = cx.new(|cx| SpinboxState::new(window, cx, 1.0, 0.0, 100.0, 1.0, 1));
        let timepicker = cx.new(|cx| TimePickerState::new(window, cx, 3725.0, 99.0, 1.0));

        let mut subscriptions: Vec<gpui::Subscription> = Vec::new();
        subscriptions.push(
            cx.subscribe(&spinbox, |this: &mut NumberStory, _state, event, cx| {
                let SpinboxEvent::Changed(value) = event;
                this.echo = format!("spinbox: {value}").into();
                cx.notify();
            }),
        );
        subscriptions.push(
            cx.subscribe(&stepper, |this: &mut NumberStory, _state, event, cx| {
                let StepperEvent::Changed(value) = event;
                this.echo = format!("stepper: {value}").into();
                cx.notify();
            }),
        );
        subscriptions.push(cx.subscribe(
            &timepicker,
            |this: &mut NumberStory, _state, event, cx| {
                let TimePickerEvent::Changed(seconds) = event;
                this.echo = format!("timepicker: {seconds}s").into();
                cx.notify();
            },
        ));

        NumberStory {
            spinbox,
            stepper,
            number_field,
            timepicker,
            echo: "events echo here".into(),
            _subscriptions: subscriptions,
        }
    })
}

impl Render for NumberStory {
    /// 渲染数值组件矩阵。 / Render the numeric matrix.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors: gpui_ct_kit::ThemeColor = **cx.theme();
        page()
            .child(section("Spinbox (float, 0–10 step 0.5)"))
            .child(row().child(Spinbox::new(&self.spinbox, "story-spinbox")))
            .child(section("Stepper (integer, 0–10)"))
            .child(row().child(Stepper::new(&self.stepper, "story-stepper")))
            .child(section("NumberField (horizontal)"))
            .child(row().child(NumberField::new(&self.number_field, "story-numfield").w(220.0)))
            .child(section("TimePicker"))
            .child(row().child(TimePicker::new(&self.timepicker, "story-timepicker")))
            .child(
                div()
                    .text_sm()
                    .text_color(colors.muted_foreground)
                    .child(self.echo.clone()),
            )
    }
}
