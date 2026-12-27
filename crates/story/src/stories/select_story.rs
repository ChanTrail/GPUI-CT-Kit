//! 下拉选择故事 / Select story
//!
//! 候选替换、选中回读、禁用态。 / Candidate replacement, selection
//! readback, disabled state.

use gpui::{App, Context, Entity, Render, SharedString, Window, div, prelude::*};
use gpui_ct_kit::component::ActiveTheme;
use gpui_ct_kit::{Select, SelectEvent, SelectItem, SelectState};

use super::{make_story, page, row, section};

/// 选择器故事视图。 / Select story view.
pub struct SelectStory {
    /// 编解码器选择 / codec selection
    codec: Entity<SelectState>,
    /// 禁用选择器 / disabled select
    disabled: Entity<SelectState>,
    /// 选中回显 / selection echo
    echo: SharedString,
    /// 事件订阅保活 / event-subscription keepalive
    _subscriptions: Vec<gpui::Subscription>,
}

/// 构造候选项。 / Build candidate items.
///
/// Params：
/// - `pairs`（`&[(&str, &str)]`）：id/文本对 / id/label pairs
fn items(pairs: &[(&str, &str)]) -> Vec<SelectItem> {
    pairs
        .iter()
        .map(|(id, label)| SelectItem {
            id: (*id).into(),
            label: (*label).into(),
        })
        .collect()
}

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, cx| {
        let codec = cx.new(|_| {
            SelectState::new(
                items(&[
                    ("h264", "H.264 / AVC"),
                    ("hevc", "H.265 / HEVC"),
                    ("av1", "AV1"),
                    ("vp9", "VP9"),
                ]),
                Some("h264".into()),
                "pick a codec".into(),
            )
        });
        let disabled = cx.new(|_| {
            SelectState::new(
                items(&[("fixed", "Fixed")]),
                Some("fixed".into()),
                "".into(),
            )
        });
        let subscriptions =
            vec![
                cx.subscribe(&codec, |this: &mut SelectStory, _state, event, cx| {
                    let SelectEvent::Changed(id) = event;
                    this.echo = format!("selected: {id}").into();
                    cx.notify();
                }),
            ];
        SelectStory {
            codec,
            disabled,
            echo: "selection echoes here".into(),
            _subscriptions: subscriptions,
        }
    })
}

impl Render for SelectStory {
    /// 渲染选择器矩阵。 / Render the select matrix.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors: gpui_ct_kit::ThemeColor = **cx.theme();
        page()
            .child(section("Codec"))
            .child(row().child(Select::new(&self.codec).w(220.0)))
            .child(section("Disabled"))
            .child(row().child(Select::new(&self.disabled).w(220.0).disabled(true)))
            .child(
                div()
                    .text_sm()
                    .text_color(colors.muted_foreground)
                    .child(self.echo.clone()),
            )
    }
}
