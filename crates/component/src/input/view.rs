//! 输入框呈现 / Input presentation
//!
//! [`Input`] 实现 [`gpui::RenderOnce`]，在调用方 `render` 中以
//! `Input::new(&state)` 直接构造，只读取 [`super::state::InputState`]
//! 实体、不持有状态。本文件按段组织呈现的全部实现：交互边框、启用态
//! 编辑元素、禁用态镜像与渲染编排；配置模型位于 `model.rs`，几何推导
//! 位于 `geometry.rs`。
//!
//! [`Input`] implements [`gpui::RenderOnce`] and is built inside the
//! caller's `render` as `Input::new(&state)`; it only reads the
//! [`super::state::InputState`] entity and never owns state. This file
//! organizes the whole presentation in sections: the interactive frame,
//! the enabled editable element, the disabled mirror and render
//! orchestration; the configuration model lives in `model.rs` and
//! geometry derivation in `geometry.rs`.

use super::event::InputEvent;
use super::geometry;
use super::geometry::InputGeometry;
use super::model::Input;
use super::state::InputState;
use crate::theme::{ActiveTheme, ThemeColor, tokens};
use gpui::prelude::*;
use gpui::{
    App, ElementId, Entity, Focusable, MouseButton, SharedString, Styled, Window, div, relative,
};
use gpui_ct_kit_base::input::actions::Enter;
use gpui_ct_kit_base::input::{EditableTextElement, EditableTextState, text_input};

/// 装配输入框外层交互边框。 / Assemble the input's outer interactive frame.
///
/// 回车捕获在捕获阶段先于引擎发出 [`InputEvent::PressEnter`]；引擎对
/// 单行输入的 Enter 本是空操作，两者互不干扰。点击内边距会把焦点转发
/// 到输入框；直接点击文本由编辑引擎自行处理并阻断传播，不会到达这里。
/// Enter capture emits [`InputEvent::PressEnter`] ahead of the engine in
/// the capture phase; the engine's own Enter handling is a no-op for
/// single-line inputs, so the two never interfere. Clicking padding
/// forwards focus to the input; clicks directly on text are handled by
/// the editing engine and never arrive here.
///
/// Params：
/// - `geometry`（`&InputGeometry`）：单帧几何与元素 id / one-frame geometry and element ids
/// - `colors`（`&ThemeColor`）：主题颜色令牌组 / theme color token set
/// - `focused`（`bool`）：输入框是否聚焦 / whether the input is focused
/// - `disabled`（`bool`）：输入框是否禁用 / whether the input is disabled
/// - `state`（`&Entity<InputState>`）：输入框状态实体 / input state entity
fn input_frame(
    geometry: &InputGeometry,
    colors: &ThemeColor,
    focused: bool,
    disabled: bool,
    borderless: bool,
    state: &Entity<InputState>,
) -> gpui::Stateful<gpui::Div> {
    let weak_for_enter = state.downgrade();
    let weak_for_click = state.downgrade();
    let mut container = div()
        .id(geometry.frame_id.clone())
        .flex()
        .h(tokens::ui_rem(geometry.height))
        // 水平/垂直内边距独立设置：边框与内部值（文本）的距离。
        // Horizontal and vertical padding are set independently: the
        // distance between the border and the inner value (text).
        .px(tokens::ui_rem(geometry.padding_x))
        .py(tokens::ui_rem(geometry.padding_y))
        // 无边框模式：背景/边框/圆角全部让位一体成型的外框
        // （焦点环不再自绘——中段嵌入时外框即容器语义）/ borderless
        // mode: background, border and radius all yield to the
        // one-mold outer frame (the focus ring is no longer
        // self-drawn — the outer frame carries the container
        // semantics for an embedded middle segment)
        .when(!borderless, |container| {
            container
                .bg(colors.background)
                .border_1()
                // 焦点环：聚焦（且未禁用）时边框转为 ring 色。
                // Focus ring: the border switches to the ring color
                // while focused (and not disabled).
                .border_color(if focused && !disabled {
                    colors.ring
                } else {
                    colors.input
                })
                .rounded(tokens::ui_rem(tokens::RADIUS_MD))
        })
        .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
        .capture_action::<Enter>(move |_, _window, cx| {
            if let Some(state) = weak_for_enter.upgrade() {
                state.update(cx, |_state, cx| {
                    cx.emit(InputEvent::PressEnter);
                });
            }
        });
    if !disabled {
        container = container.on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if let Some(state) = weak_for_click.upgrade() {
                let focus_handle = state.read(cx).focus_handle(cx);
                if !focus_handle.is_focused(window) {
                    focus_handle.focus(window, cx);
                }
                window.prevent_default();
            }
        });
    }
    container
}

/// 构造启用态可编辑文本元素。 / Build the enabled editable text element.
///
/// 行盒与内容盒同高，glyph 借半行距垂直居中；单行输入禁止换行，
/// 横向溢出随光标滚动并裁剪在内容盒内。 / The line box matches the
/// content-box height, centering glyphs via half-leading; single-line
/// inputs never wrap, and horizontal overflow follows the caret while
/// staying clipped inside the content box.
///
/// Params：
/// - `id`（[`ElementId`]）：可编辑元素 id / editable element id
/// - `editor`（`&Entity<EditableTextState>`）：底层编辑引擎实体 / underlying editing-engine entity
/// - `placeholder`（`SharedString`）：占位文本 / placeholder text
/// - `content_height`（`f32`）：内容盒高度（基准像素） / content-box height (base pixels)
/// - `colors`（`&ThemeColor`）：主题颜色令牌组 / theme color token set
fn editable_content(
    id: ElementId,
    editor: &Entity<EditableTextState>,
    placeholder: SharedString,
    content_height: f32,
    text_center: bool,
    colors: &ThemeColor,
) -> EditableTextElement {
    let mut element = text_input(id)
        .state(editor.downgrade())
        .placeholder(placeholder)
        .placeholder_color(colors.muted_foreground)
        .caret_color(colors.caret)
        .caret_blink_interval_500ms()
        .size_full()
        .line_height(tokens::ui_rem(content_height))
        .caret_h(relative(0.625))
        .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
        .text_color(colors.foreground)
        .whitespace_nowrap();
    // 水平滚动是左对齐长文本的光标跟随机制——居中短文本（步进器
    // 数字）启用它会与居中布局逐帧互相推翻：滚动偏移按左对齐模型
    // 计算，居中按可用宽度重排，光标闪烁重绘时两机制震荡表现为
    // 数值"一弹一弹"。居中场景文本恒短（≤上限位数），溢出不存在，
    // 滚动退役。 / horizontal scrolling is the left-aligned long-text
    // caret-following mechanism — enabling it for centered short text
    // (stepper digits) makes it fight the centered layout frame by
    // frame: the scroll offset computes on the left-aligned model
    // while centering reflows by the available width, and the caret
    // blink's repaints oscillate the two mechanisms into the digits'
    // visible flicker. Centered scenarios are inherently short
    // (bounded by the ceiling's digits) with no overflow, so
    // scrolling retires.
    if !text_center {
        element = element.overflow_x_scroll();
    }
    // 居中经 styled 链的 text_align 传入布局（GPUI-CT 元素兼容层的
    // TextLayoutOptions 消费——单行 measured-layout 路径）/ centering
    // flows through the styled chain's text_align into the layout
    // (consumed by the element layer's TextLayoutOptions — the
    // single-line measured-layout path)
    if text_center {
        element.text_align(gpui::TextAlign::Center)
    } else {
        element
    }
}

/// 构造禁用态静态文本镜像。 / Build the disabled static text mirror.
///
/// Params：
/// - `text`（`String`）：当前输入文本 / current input text
/// - `placeholder`（`SharedString`）：占位文本 / placeholder text
/// - `content_height`（`f32`）：内容盒高度（基准像素） / content-box height (base pixels)
/// - `text_center`（`bool`）：文本是否居中（必须镜像启用态编辑元素，
///   否则启禁切换会发生水平跳动）/ whether the text is centered (must mirror
///   the enabled editable element, otherwise toggling disabled state causes
///   a horizontal jump)
/// - `colors`（`&ThemeColor`）：主题颜色令牌组 / theme color token set
fn disabled_mirror(
    text: String,
    placeholder: SharedString,
    content_height: f32,
    text_center: bool,
    colors: &ThemeColor,
) -> gpui::Div {
    let (content, color) = if text.is_empty() {
        (placeholder, colors.muted_foreground)
    } else {
        (SharedString::from(text), colors.foreground)
    };
    let mirror = div()
        .size_full()
        .line_height(tokens::ui_rem(content_height))
        .text_color(color)
        .whitespace_nowrap()
        .overflow_hidden()
        .child(content);
    // 禁用镜像不是编辑元素，居中不会自动继承启用态 `text_input` 的
    // TextAlign 配置；必须在镜像自身显式复刻同一对齐，否则数值会从
    // 内容盒中心跳到 padding 后的左缘。 / the disabled mirror is not an
    // editable element, so centering is not inherited automatically from
    // the enabled `text_input`'s TextAlign configuration; the mirror must
    // explicitly reproduce the same alignment itself, otherwise the number
    // jumps from the content-box center to the left edge after padding.
    if text_center {
        mirror.text_center()
    } else {
        mirror
    }
}

impl RenderOnce for Input {
    /// 渲染输入框为一次性元素。 / Render the input as a one-shot element.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
    /// - `cx`（`&mut App`）：应用上下文（读取主题与更新实体需要） / app context (theme access and entity update)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // 落地待定的初始文本（幂等；仅首次渲染生效）。先更新再取主题——
        // `cx.theme()` 的不可变借用与实体更新的可变借用不能交叠。
        // Materialize the pending default value (idempotent; only the
        // first render has an effect). The update runs before taking the
        // theme — `cx.theme()`'s shared borrow cannot overlap the entity
        // update's mutable one.
        self.state
            .update(cx, |state, cx| state.apply_pending_default_value(cx));
        let colors: &ThemeColor = cx.theme();

        // 读取状态片段（读取即被 gpui 依赖跟踪：状态 notify 时宿主
        // 视图自动重绘，焦点环/禁用镜像随之更新）。
        // Read the state pieces (the reads are tracked by gpui's
        // dependency detection: when the state notifies, the host view
        // repaints automatically, updating the focus ring/disabled mirror).
        let entity_id = self.state.entity_id();
        let (placeholder, state_disabled, focused, editor) = {
            let state = self.state.read(cx);
            (
                state.placeholder_text().clone(),
                state.is_disabled(),
                state.is_focused(),
                state.editor().clone(),
            )
        };
        let disabled = self.disabled.unwrap_or(state_disabled);
        let geometry = geometry::resolve(&self, entity_id);
        let container = input_frame(
            &geometry,
            colors,
            focused,
            disabled,
            self.borderless,
            &self.state,
        );
        let container = if disabled {
            // 禁用：静态文本镜像——无编辑元素可挂即天然无交互；外层整体
            // 半透明灰显。 / Disabled: a static text mirror — inherently
            // non-interactive without the editable element; the outer frame
            // is greyed out through half opacity.
            let text = editor.read(cx).as_str().to_string();
            container.opacity(0.5).child(disabled_mirror(
                text,
                placeholder,
                geometry.content_height,
                self.text_center,
                colors,
            ))
        } else {
            container.child(editable_content(
                geometry.editable_id.clone(),
                &editor,
                placeholder,
                geometry.content_height,
                self.text_center,
                colors,
            ))
        };
        // 调用方样式覆盖最后应用（宽度/圆角等可整体推翻默认）。
        // Caller style refinement applies last (width/radius etc. can
        // override the defaults wholesale).
        container.refine_style(&self.style)
    }
}
