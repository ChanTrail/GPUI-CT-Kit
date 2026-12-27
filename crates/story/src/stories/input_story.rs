//! 输入框故事 / Input story
//!
//! 单行输入：占位、默认值、禁用态、事件回读。 / Single-line inputs:
//! placeholder, default value, disabled state, event readback.

use gpui::{App, Context, Entity, Render, SharedString, Window, div, prelude::*};
use gpui_ct_kit::component::ActiveTheme;
use gpui_ct_kit::{Input, InputEvent, InputState};

use super::{make_story, page, row, section};

/// 输入框故事视图。 / Input story view.
pub struct InputStory {
    /// 基础输入 / basic input
    basic: Entity<InputState>,
    /// 禁用输入 / disabled input
    disabled: Entity<InputState>,
    /// 事件回显文本 / event echo text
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
        let basic = cx.new(|cx| InputState::new(window, cx).placeholder("Type something…"));
        let disabled = cx.new(|cx| {
            let mut state = InputState::new(window, cx).default_value("disabled content");
            state.set_disabled(true, cx);
            state
        });
        // 事件订阅：把变更/回车回显到故事页。 / Event subscription: echo
        // changes/enter back onto the story page.
        let mut subscriptions = Vec::new();
        subscriptions.push(
            cx.subscribe(&basic, |this: &mut InputStory, state, event, cx| {
                match event {
                    InputEvent::Change => {
                        this.echo = format!("change: {}", state.read(cx).value(cx)).into();
                    }
                    InputEvent::PressEnter => {
                        this.echo = format!("enter: {}", state.read(cx).value(cx)).into();
                    }
                    InputEvent::Focus => this.echo = "focus".into(),
                    InputEvent::Blur => this.echo = "blur".into(),
                }
                cx.notify();
            }),
        );
        InputStory {
            basic,
            disabled,
            echo: "events echo here".into(),
            _subscriptions: subscriptions,
        }
    })
}

impl Render for InputStory {
    /// 渲染输入框矩阵。 / Render the input matrix.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors: gpui_ct_kit::ThemeColor = **cx.theme();
        page()
            .child(section("Basic"))
            .child(row().child(Input::new(&self.basic).w_64()))
            .child(section("Disabled"))
            .child(row().child(Input::new(&self.disabled).w_64()))
            .child(section("Events"))
            .child(
                div()
                    .text_sm()
                    .text_color(colors.muted_foreground)
                    .child(self.echo.clone()),
            )
    }
}
