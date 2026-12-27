//! 数字字段呈现（[`gpui::RenderOnce`]）/ Number-field presentation
//! ([`gpui::RenderOnce`])
//!
//! **形态**：一条圆角输入框承载居中数字，minus/plus 图标按钮以绝对
//! 定位覆盖左右两端——形态语义参考现代前端 number-field。实现沿用
//! 本项目一体成型纪律：输入先占满整条字段，按钮热区由等宽内边距
//! 预留，外框统一边框/背景并在聚焦时转为 ring 色，overflow 裁剪保证
//! hover 色块不越界。键盘 ↑/↓、PageUp/PageDown、Home/End、聚焦滚轮
//! 与按住重复步进均对齐参考组件；滚轮方向为上滚增大、下滚减小，横向
//! 占优滚动不会误触发。 / **Shape**: one rounded input carries the
//! centered number while minus/plus icon buttons overlay its left and
//! right ends through absolute positioning — the shape follows modern
//! frontend number-fields. The implementation keeps this project's
//! one-mold discipline: the input fills the whole field first, equal
//! horizontal padding reserves the button hit areas, the outer frame owns
//! border/background and switches to the ring color when focused, and
//! overflow clipping keeps hover blocks inside. ↑/↓, PageUp/PageDown,
//! Home/End, focused-wheel stepping and press-and-hold repetition all
//! follow the reference component; wheel up increases and wheel down
//! decreases, while horizontal-dominant scrolling never triggers
//! accidentally.

use gpui::{
    DispatchPhase, Entity, Focusable, MouseButton, RenderOnce, SharedString, Window, div,
    prelude::*, px, svg,
};
use gpui_ct_kit_base::input::actions::{
    NavDocumentEnd, NavDocumentStart, NavDown, NavLineEnd, NavLineStart, NavUp, SelectDocumentEnd,
    SelectDocumentStart, SelectDown, SelectUp,
};

use crate::input::Input;
use crate::spinbox::SpinboxState;

use crate::theme::tokens::ui_rem;
use crate::theme::{ActiveTheme, Disableable, Sizable, ThemeColor};

use super::keyboard::{KeyCommand, key_command};
use super::wheel::{WheelStep, vertical_wheel_step};
use gpui_ct_kit_assets::IconName;

/// 外框圆角（基准像素）/ frame corner radius (base pixels)
const FRAME_RADIUS: f32 = 6.0;
/// 组件高度（基准像素——与子窗体按钮/输入体系同高）/ component
/// height (base pixels — level with the child-window button/input system)
const NUMBER_FIELD_HEIGHT: f32 = 28.0;
/// 单侧步进按钮宽度（基准像素）/ width of one side stepper button
/// (base pixels)
const SIDE_BUTTON_WIDTH: f32 = 22.0;
/// 步进图标尺寸（基准像素）/ stepper icon size (base pixels)
const STEP_ICON_SIZE: f32 = 12.0;
/// 默认总宽度（基准像素）/ default total width (base pixels)
const DEFAULT_WIDTH: f32 = 96.0;

/// 数字字段组件（实体绑定态）/ Number-field component (entity-bound)
///
/// 状态类型刻意复用 [`SpinboxState`]：同一数值状态机既可由经典垂直
/// 箭头 Spinbox 呈现，也可由本水平 number-field 呈现。 / The state type
/// deliberately reuses [`SpinboxState`]: one numeric state machine can be
/// presented either by the classic vertical-arrow Spinbox or by this
/// horizontal number-field.
#[derive(gpui::IntoElement)]
pub struct NumberField {
    /// 状态实体 / state entity
    state: Entity<SpinboxState>,
    /// 元素 id 前缀（同屏多实例的 hitbox 区分——静态 id 会冲突）/
    /// element id prefix (hitbox discrimination among coexisting
    /// instances — static ids would collide)
    id_prefix: SharedString,
    /// 组件总宽度（基准像素；中段输入弹性占据剩余宽度）/ total
    /// component width in base pixels (the middle input elastically owns
    /// the remainder)
    width: f32,
    /// 渲染期禁用态（禁用直输、按钮与滚轮交互）/ render-time disabled
    /// state (blocks typing, buttons and wheel interaction)
    pub(crate) disabled: bool,
}

impl NumberField {
    /// 构造数字字段 / Construct the number field
    ///
    /// Params：
    /// - `state`：`&Entity<SpinboxState>` 状态实体 / state entity
    /// - `id_prefix`：`impl Into<SharedString>` 元素 id 前缀（调用方保证
    ///   同屏唯一）/ element id prefix (the caller guarantees on-screen
    ///   uniqueness)
    ///
    /// 返回 / Returns：组件实例 / the component instance
    pub fn new(state: &Entity<SpinboxState>, id_prefix: impl Into<SharedString>) -> Self {
        Self {
            state: state.clone(),
            id_prefix: id_prefix.into(),
            width: DEFAULT_WIDTH,
            disabled: false,
        }
    }

    /// 链式设置组件总宽度（基准像素）/ Fluent setter for the total
    /// component width in base pixels
    ///
    /// Params：
    /// - `width`（f32）：总宽度 / total width
    ///
    /// 返回 / Returns：组件自身 / the component itself
    pub fn w(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

/// 渲染一侧步进按钮（减/加共用——一体成型的端段：端部圆角匹配外框
/// 弧度，禁用态淡色无 hover）/ Render one side stepper button (shared by
/// minus/plus — the one-mold end segment: outer corners match the frame
/// arc, disabled renders muted without hover)
///
/// Params：
/// - `id`：SharedString 元素 id（hitbox 区分）/ element id (hitbox
///   discrimination)
/// - `increment`（bool）：true 为加（右端）、false 为减（左端）/ true
///   for increment (right end), false for decrement (left end)
/// - `enabled`（bool）：是否可用 / whether the button is enabled
/// - `state`：`Entity<SpinboxState>` 状态实体 / state entity
/// - `colors`：&ThemeColor 主题色 / theme colors
///
/// 返回 / Returns：按钮元素 / the button element
fn side_button(
    id: SharedString,
    increment: bool,
    enabled: bool,
    state: Entity<SpinboxState>,
    colors: &ThemeColor,
) -> gpui::Stateful<gpui::Div> {
    // 端部圆角匹配外框弧度（外圆角−1px 边框≈内圆角）——左按钮圆左角、
    // 右按钮圆右角，hover 色块与一体成型弧度连贯 / the end corners match
    // the frame arc (outer radius − 1px border ≈ inner radius) — the left
    // button rounds its left corners and the right button its right corners,
    // keeping the hover block continuous with the one-mold arc
    let inner_radius = ui_rem(FRAME_RADIUS - 1.0);
    let icon = if increment {
        IconName::Plus.path()
    } else {
        IconName::Minus.path()
    };
    let mut button = div()
        .id(id)
        .absolute()
        .top_0()
        .w(ui_rem(SIDE_BUTTON_WIDTH))
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .text_color(if enabled {
            colors.foreground
        } else {
            colors.muted_foreground
        })
        // 禁用/到边界端段对齐参考前端的 `disabled:opacity-20`：单靠
        // muted 文本色在暗色主题下仍然显得可点。 / disabled or
        // boundary-reached end segments follow the reference frontend's
        // `disabled:opacity-20`; muted text color alone still looks
        // clickable in the dark theme
        .opacity(if enabled { 1.0 } else { 0.2 })
        .child(svg().path(icon).size(ui_rem(STEP_ICON_SIZE)).flex_none());
    button = if increment {
        button
            .right_0()
            .rounded_tr(inner_radius)
            .rounded_br(inner_radius)
    } else {
        button
            .left_0()
            .rounded_tl(inner_radius)
            .rounded_bl(inner_radius)
    };
    if enabled {
        button = button
            .cursor_pointer()
            .hover(|style| style.bg(colors.accent))
            .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                // 与参考按下语义一致先吃掉默认行为，避免按钮点击夺走输入
                // 焦点或触发宿主文本选择；随后 focusOnChange 再明确把焦点
                // 还给输入框。 / eat the default behavior first, matching
                // the reference press semantics, so the button click cannot
                // steal input focus or trigger host text selection; the
                // focusOnChange path then explicitly returns focus to the input
                window.prevent_default();
                state.update(cx, |state, cx| {
                    state.begin_hold_repeat(if increment { 1.0 } else { -1.0 }, cx);
                });
                // 参考组件的 focusOnChange 语义：按钮步进后把焦点还给
                // 输入框，后续的 ↑/↓ 与滚轮步进不会因点击按钮而断线。 /
                // the reference component's focusOnChange semantics:
                // return focus to the input after button stepping so
                // subsequent ↑/↓ and wheel stepping do not break off
                // merely because the button was clicked
                let input = state.read(cx).input().clone();
                let focus_handle = input.read(cx).focus_handle(cx);
                focus_handle.focus(window, cx);
            });
    } else {
        // 禁用端段仍要给出 not-allowed 指针；无 hover、无点击还不够，
        // 指针语义本身也是参考组件的禁用反馈。 / a disabled end segment
        // still needs the not-allowed pointer; removing hover/click alone
        // is insufficient because pointer semantics are themselves part of
        // the reference component's disabled feedback
        button = button.cursor_not_allowed();
    }
    button
}

/// 处理键盘步进动作（捕获阶段统一入口）。 / Handle a keyboard stepping
/// action (the shared capture-phase entry point).
///
/// 输入框默认编辑键绑定会把 ↑/↓ 等按键转换成编辑器动作，而不是继续
/// 向上派发原始 `KeyDownEvent`；因此数字字段必须同时拦截这些动作。
/// 这里在捕获阶段阻止编辑器光标的默认移动，使按键语义与参考前端组
/// 件一致。 / The input's default editing key bindings translate ↑/↓ and
/// similar keys into editor actions instead of continuing to dispatch the
/// raw `KeyDownEvent`; the number field therefore has to intercept those
/// actions as well. Doing so in the capture phase prevents the editor's
/// default caret movement and matches the reference frontend component.
///
/// Params：
/// - `state`（`&Entity<SpinboxState>`）：数字字段状态实体 / number-field
///   state entity
/// - `disabled`（`bool`）：组件是否禁用 / whether the component is disabled
/// - `steps`（`f64`）：步进量倍数（正数增大、负数减小）/ step-amount
///   multiple (positive increases, negative decreases)
/// - `window`（`&mut Window`）：窗口上下文 / window context
/// - `cx`（`&mut gpui::App`）：应用上下文 / app context
fn apply_keyboard_step(
    state: &Entity<SpinboxState>,
    disabled: bool,
    steps: f64,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    if disabled {
        return;
    }
    window.prevent_default();
    cx.stop_propagation();
    state.update(cx, |state, cx| {
        state.step_by_steps(steps, cx);
    });
}

/// 处理键盘边界跳转动作（Home/End 及其编辑器动作变体）。 / Handle a
/// keyboard boundary action (Home/End and their editor-action variants).
///
/// Params：
/// - `state`（`&Entity<SpinboxState>`）：数字字段状态实体 / number-field
///   state entity
/// - `disabled`（`bool`）：组件是否禁用 / whether the component is disabled
/// - `to_minimum`（`bool`）：`true` 跳到下限，`false` 跳到上限 /
///   `true` jumps to the lower bound, `false` to the upper bound
/// - `window`（`&mut Window`）：窗口上下文 / window context
/// - `cx`（`&mut gpui::App`）：应用上下文 / app context
fn apply_keyboard_boundary(
    state: &Entity<SpinboxState>,
    disabled: bool,
    to_minimum: bool,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    if disabled {
        return;
    }
    window.prevent_default();
    cx.stop_propagation();
    state.update(cx, |state, cx| {
        if to_minimum {
            state.set_to_minimum(cx);
        } else {
            state.set_to_maximum(cx);
        }
    });
}

/// 为指定编辑器动作构造步进捕获闭包。 / Construct a stepping capture
/// closure for a specific editor action.
///
/// Params：
/// - `state`（`Entity<SpinboxState>`）：数字字段状态实体 / number-field
///   state entity
/// - `disabled`（`bool`）：组件是否禁用 / whether the component is disabled
/// - `steps`（`f64`）：步进量倍数 / step-amount multiple
fn capture_step_action<A: gpui::Action>(
    state: Entity<SpinboxState>,
    disabled: bool,
    steps: f64,
) -> impl Fn(&A, &mut Window, &mut gpui::App) + 'static {
    move |_, window, cx| apply_keyboard_step(&state, disabled, steps, window, cx)
}

/// 为指定编辑器动作构造边界跳转捕获闭包。 / Construct a boundary-jump
/// capture closure for a specific editor action.
///
/// Params：
/// - `state`（`Entity<SpinboxState>`）：数字字段状态实体 / number-field
///   state entity
/// - `disabled`（`bool`）：组件是否禁用 / whether the component is disabled
/// - `to_minimum`（`bool`）：`true` 跳到下限，`false` 跳到上限 /
///   `true` jumps to the lower bound, `false` to the upper bound
fn capture_boundary_action<A: gpui::Action>(
    state: Entity<SpinboxState>,
    disabled: bool,
    to_minimum: bool,
) -> impl Fn(&A, &mut Window, &mut gpui::App) + 'static {
    move |_, window, cx| apply_keyboard_boundary(&state, disabled, to_minimum, window, cx)
}

impl RenderOnce for NumberField {
    /// 渲染数字字段为一次性元素。 / Render the number field as a one-shot
    /// element.
    ///
    /// Params：
    /// - `window`（`&mut Window`）：窗口上下文（读取真实焦点）/ window
    ///   context (reads the live focus truth)
    /// - `cx`（`&mut gpui::App`）：应用上下文 / app context
    fn render(self, window: &mut Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let colors = cx.theme();
        let snapshot = self.state.read(cx);
        let disabled = self.disabled;
        let can_decrement = !disabled && snapshot.can_decrement();
        let can_increment = !disabled && snapshot.can_increment();
        let input = snapshot.input().clone();
        let input_focused = input.read(cx).focus_handle(cx).is_focused(window);
        let state_for_release = self.state.clone();
        let state_for_keys = self.state.clone();
        let state_for_wheel = self.state.clone();
        let wheel_viewport = gpui::size(px(self.width), px(NUMBER_FIELD_HEIGHT));

        div()
            .id(SharedString::from(format!("{}-frame", self.id_prefix)))
            .relative()
            .flex()
            .flex_row()
            .items_center()
            // 外框尺寸使用与 Input/Select 相同的 rem 基准；否则 UI
            // 缩放时同编码器行内的数值字段会比相邻下拉矮窄。`Input`
            // 的自定义 Size 虽以 gpui `px` 类型传入，其几何层仍按基准
            // 像素经 `ui_rem` 二次换算，因此内外缩放口径一致。 / the
            // frame dimensions use the same rem base as Input/Select;
            // otherwise number fields become shorter and narrower than
            // adjacent dropdowns in the same codec row under UI scaling.
            // Although Input's custom Size is passed through gpui's `px`
            // type, its geometry layer still treats it as base pixels and
            // converts through `ui_rem`, keeping inner and outer scaling
            // semantics consistent.
            .w(ui_rem(self.width))
            .h(ui_rem(NUMBER_FIELD_HEIGHT))
            // 一体成型外框：统一边框/圆角/背景，overflow 裁剪保证端段
            // hover 色块不越界 / the one-mold frame: unified border, radius
            // and background, with overflow clipping keeping the end
            // segments' hover blocks inside
            .border_1()
            .border_color(if input_focused && !disabled {
                colors.ring
            } else if disabled {
                // 参考输入自身的 `disabled:opacity-50` 在一体成型结构中
                // 映射为边框半透明；文本镜像已由 Input 自身减半透明，
                // 端段按钮则继续沿用 `disabled:opacity-20`。背景在参考
                // 中本来就是 transparent，因此不能再把项目面板背景进一
                // 步透明化。 / the reference input's own
                // `disabled:opacity-50` maps onto a half-alpha border in
                // this one-mold structure; the text mirror is already
                // half-transparent inside Input, while the end segments
                // keep their own `disabled:opacity-20`. The reference
                // background is transparent in the first place, so the
                // project panel background must not be made translucent
                // further.
                colors.input.opacity(0.5)
            } else {
                colors.input
            })
            .rounded(ui_rem(FRAME_RADIUS))
            .bg(colors.background)
            .overflow_hidden()
            // 任意左键松开都结束按住重复——监听器不限制在按钮热区内，
            // 避免指针按住后滑出按钮再松开导致步进任务失控。 / any
            // left-button release ends press-and-hold repetition — the
            // listener is not restricted to the button hitbox, preventing
            // runaway stepping when the pointer slides out before release
            .on_mouse_up_all(move |event, phase, _hitbox, _window, cx| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                    state_for_release.update(cx, |state, _cx| state.end_hold_repeat());
                }
            })
            // 捕获阶段的键盘步进对齐参考 number-field：↑/↓ 单步、
            // PageUp/PageDown 十倍步、Home/End 直达边界。捕获必须早于
            // 单行输入引擎——后者会把 ↑/↓ 当成本行首/尾光标移动。 /
            // capture-phase keyboard stepping follows the reference
            // number-field: ↑/↓ step once, PageUp/PageDown step tenfold,
            // and Home/End jump to the bounds. Capture must run ahead of
            // the single-line input engine, which otherwise treats ↑/↓ as
            // caret movement to the line start/end
            .capture_key_down(move |event, window, cx| {
                if disabled {
                    return;
                }
                let Some(command) = key_command(event.keystroke.key.as_str()) else {
                    return;
                };
                window.prevent_default();
                cx.stop_propagation();
                state_for_keys.update(cx, |state, cx| match command {
                    KeyCommand::Step(steps) => state.step_by_steps(steps, cx),
                    KeyCommand::Minimum => state.set_to_minimum(cx),
                    KeyCommand::Maximum => state.set_to_maximum(cx),
                });
            })
            // 输入框的默认编辑键绑定会把 ↑/↓/Home/End 先解析成编辑
            // 器动作，原始 keydown 捕获因此永远收不到这些键。这里在
            // 同一外框的捕获阶段拦截对应动作及其修饰键变体，保持参
            // 考 number-field 的键盘契约；未注册进键表的 PageUp/
            // PageDown 仍由上面的原始 keydown 捕获处理。 / The input's
            // default editing key bindings resolve ↑/↓/Home/End into
            // editor actions first, so the raw keydown capture above never
            // receives those keys. Intercept the corresponding actions —
            // including their modifier variants — in this frame's capture
            // phase to preserve the reference number-field keyboard
            // contract; PageUp/PageDown are not registered in the keymap
            // and are still handled by the raw keydown capture above.
            .capture_action::<NavUp>(capture_step_action(self.state.clone(), disabled, 1.0))
            .capture_action::<SelectUp>(capture_step_action(self.state.clone(), disabled, 1.0))
            .capture_action::<NavDown>(capture_step_action(self.state.clone(), disabled, -1.0))
            .capture_action::<SelectDown>(capture_step_action(self.state.clone(), disabled, -1.0))
            .capture_action::<NavLineStart>(capture_boundary_action(
                self.state.clone(),
                disabled,
                true,
            ))
            .capture_action::<NavDocumentStart>(capture_boundary_action(
                self.state.clone(),
                disabled,
                true,
            ))
            .capture_action::<SelectDocumentStart>(capture_boundary_action(
                self.state.clone(),
                disabled,
                true,
            ))
            .capture_action::<NavLineEnd>(capture_boundary_action(
                self.state.clone(),
                disabled,
                false,
            ))
            .capture_action::<NavDocumentEnd>(capture_boundary_action(
                self.state.clone(),
                disabled,
                false,
            ))
            .capture_action::<SelectDocumentEnd>(capture_boundary_action(
                self.state.clone(),
                disabled,
                false,
            ))
            // 输入聚焦时的垂直滚轮步进对齐前端 number-field 参考；仅在
            // 真正消费事件时才阻止默认滚动并阻断传播 / focused-input
            // vertical-wheel stepping follows the frontend number-field
            // reference; default scrolling and propagation are suppressed
            // only when the event is genuinely consumed
            .on_scroll(move |event, window, cx| {
                if disabled {
                    return;
                }
                let input = state_for_wheel.read(cx).input().clone();
                // 直接查询窗口焦点真值，而非 InputState 的绘制期缓存：
                // 点击聚焦后的首个滚轮事件可能先于下一帧焦点事件投递，
                // 缓存仍停留在 false。 / Query the window's focus truth
                // directly rather than InputState's paint-cycle cache: the
                // first wheel event after a focusing click can arrive ahead
                // of the next frame's focus-event delivery while the cache
                // still reads false.
                if !input.read(cx).focus_handle(cx).is_focused(window) {
                    return;
                }
                let delta = event.delta.pixel_delta(px(20.0), wheel_viewport);
                let x: f32 = delta.x.into();
                let y: f32 = delta.y.into();
                let Some(step) = vertical_wheel_step(x, y) else {
                    return;
                };
                window.prevent_default();
                cx.stop_propagation();
                state_for_wheel.update(cx, |state, cx| match step {
                    WheelStep::Increment => state.increment(cx),
                    WheelStep::Decrement => state.decrement(cx),
                });
            })
            // 输入先占满整条字段，左右步进按钮随后以绝对定位覆盖在
            // 两端——这是参考 number-field 的核心结构；等宽水平内边距
            // 既给按钮让出热区，又不破坏文本的真实居中。 / the input
            // fills the whole field first, then the side steppers overlay
            // both ends through absolute positioning — the core structure
            // of the reference number-field; equal horizontal padding
            // reserves the buttons' hit areas without breaking true text
            // centering
            .child(
                Input::new(&input)
                    .borderless()
                    .text_center()
                    .with_size(px(NUMBER_FIELD_HEIGHT - 2.0))
                    .padding_xy(SIDE_BUTTON_WIDTH, 2.5)
                    .disabled(disabled)
                    // 输入禁用时的指针语义与参考组件一致；不依赖底层
                    // 编辑元素是否存在来间接表达。 / the disabled input's
                    // pointer semantics match the reference component
                    // instead of depending indirectly on whether the
                    // underlying editable element exists
                    .when(disabled, |input| input.cursor_not_allowed())
                    .flex_1()
                    .min_w_0(),
            )
            .child(side_button(
                SharedString::from(format!("{}-minus", self.id_prefix)),
                false,
                can_decrement,
                self.state.clone(),
                colors,
            ))
            .child(side_button(
                SharedString::from(format!("{}-plus", self.id_prefix)),
                true,
                can_increment,
                self.state.clone(),
                colors,
            ))
    }
}
