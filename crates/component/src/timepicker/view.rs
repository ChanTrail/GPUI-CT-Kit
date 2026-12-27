//! 时间选择器呈现（[`gpui::RenderOnce`]）/ Time-picker presentation
//! ([`gpui::RenderOnce`])
//!
//! 三个 number-field 段按 `时 : 分 : 秒` 水平组合。字段宽度刻意不
//! 均分：小时需要三位数容量，分钟只需两位，秒字段额外容纳两位小数；
//! 这样既保持紧凑，又不把可编辑文本裁成不可读。 / Three number-field
//! segments compose horizontally as `hour : minute : second`. Their widths
//! deliberately differ: hours need three-digit capacity, minutes only two,
//! and the second field additionally carries two decimal places — compact
//! without clipping editable text into unreadability.

use gpui::{Entity, RenderOnce, SharedString, Window, div, prelude::*};

use crate::number_field::NumberField;
use crate::theme::tokens::ui_rem;
use crate::theme::{ActiveTheme, Disableable, ThemeColor};

use super::state::TimePickerState;

/// 小时字段总宽度（基准像素）/ hour-field total width (base pixels)
const HOUR_FIELD_WIDTH: f32 = 80.0;
/// 分钟字段总宽度（基准像素）/ minute-field total width (base pixels)
const MINUTE_FIELD_WIDTH: f32 = 78.0;
/// 秒字段总宽度（基准像素）/ second-field total width (base pixels)
const SECOND_FIELD_WIDTH: f32 = 104.0;
/// 字段与冒号间距（基准像素）/ spacing between fields and colons
/// (base pixels)
const SEGMENT_GAP: f32 = 4.0;

/// 时间选择器组件（实体绑定态）/ Time-picker component (entity-bound)
#[derive(gpui::IntoElement)]
pub struct TimePicker {
    /// 状态实体 / state entity
    state: Entity<TimePickerState>,
    /// 元素 id 前缀（同屏多实例的 hitbox 区分——静态 id 会冲突）。
    /// 使用 [`SharedString`] 而非 `&'static str`：分段编辑器这类动态
    /// 行列表必须用行 id 组成前缀，静态字符串无法表达。 / element id
    /// prefix (hitbox discrimination among coexisting instances — static
    /// ids would collide). This is a [`SharedString`] rather than
    /// `&'static str`: dynamic row lists such as the segment editor must
    /// compose prefixes from row ids, which static strings cannot express.
    id_prefix: SharedString,
    /// 渲染期禁用态（三个字段同步禁用）/ render-time disabled state
    /// (disables all three fields together)
    pub(crate) disabled: bool,
}

impl TimePicker {
    /// 构造时间选择器 / Construct the time picker
    ///
    /// Params：
    /// - `state`：`&Entity<TimePickerState>` 状态实体 / state entity
    /// - `id_prefix`：`impl Into<SharedString>` 元素 id 前缀（调用方保证
    ///   同屏唯一）/ element id prefix (the caller guarantees on-screen
    ///   uniqueness)
    ///
    /// 返回 / Returns：组件实例 / the component instance
    pub fn new(state: &Entity<TimePickerState>, id_prefix: impl Into<SharedString>) -> Self {
        Self {
            state: state.clone(),
            id_prefix: id_prefix.into(),
            disabled: false,
        }
    }
}

/// 渲染字段间冒号。 / Render the colon between fields.
///
/// Params：
/// - `colors`：&ThemeColor 主题色 / theme colors
///
/// 返回 / Returns：冒号元素 / the colon element
fn colon(colors: &ThemeColor) -> gpui::Div {
    div()
        .flex_none()
        .text_size(ui_rem(12.0))
        .text_color(colors.muted_foreground)
        .child(":")
}

impl RenderOnce for TimePicker {
    /// 渲染时间选择器为一次性元素。 / Render the time picker as a
    /// one-shot element.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用）/ window context (unused)
    /// - `cx`（`&mut gpui::App`）：应用上下文 / app context
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let colors = cx.theme();
        let snapshot = self.state.read(cx);
        let hour = snapshot.hour().clone();
        let minute = snapshot.minute().clone();
        let second = snapshot.second().clone();
        let disabled = self.disabled;

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(ui_rem(SEGMENT_GAP))
            .child(
                NumberField::new(&hour, format!("{}-hour", self.id_prefix))
                    .w(HOUR_FIELD_WIDTH)
                    .disabled(disabled),
            )
            .child(colon(colors))
            .child(
                NumberField::new(&minute, format!("{}-minute", self.id_prefix))
                    .w(MINUTE_FIELD_WIDTH)
                    .disabled(disabled),
            )
            .child(colon(colors))
            .child(
                NumberField::new(&second, format!("{}-second", self.id_prefix))
                    .w(SECOND_FIELD_WIDTH)
                    .disabled(disabled),
            )
    }
}
