//! 图片查看器底部缩放控制条。
//!
//! Image viewer bottom zoom control bar.
//!
//! 参考 StripchatRecorder 的灵动岛缩放控制，按桌面常驻形态裁剪：适
//! 配按钮（重置缩放与平移）、对数滑块、百分
//! 比显示/内联输入。胶囊悬浮于视口底部中央，`.occlude()` 遮挡使命
//! 中不穿透到图片拖拽通道；滚轮事件不被遮挡——在胶囊上滚轮缩放图
//! 片符合图片查看器惯例。 / a desktop-resident adaptation of
//! StripchatRecorder's dynamic-island zoom control: a fit button (resets
//! zoom and pan), a logarithmic slider and
//! the percentage display/inline input. The capsule floats at the bottom
//! center of the viewport; `.occlude()` keeps hit testing from punching
//! through into the image drag channel, while wheel events are not
//! occluded — wheel-zooming the image above the capsule matches image
//! viewer conventions.

use gpui::{App, Entity, MouseButton, div, prelude::*, px};

use crate::button::{Button, ButtonVariants};
use crate::input::Input;
use crate::theme::tokens::ui_rem;
use crate::theme::{ActiveTheme, Sizable};

use super::state::ImageViewerState;
use super::zoom::{
    IMAGE_ZOOM_SLIDER_MAX_POSITION, IMAGE_ZOOM_SLIDER_MIN_POSITION,
    zoom_percent_for_slider_position, zoom_slider_position_for,
};
use gpui_ct_kit_assets::IconName;

/// 滑块轨道宽度（基准像素）。 / slider track width in base pixels.
const SLIDER_WIDTH: f32 = 120.0;
/// 控制条胶囊高度（基准像素）。 / control-bar capsule height in base pixels.
const CAPSULE_HEIGHT: f32 = 28.0;

/// 装配缩放控制条。
///
/// Assemble the zoom control bar.
///
/// Params：
/// - `state`（`&Entity<ImageViewerState>`）：查看器状态实体 / viewer
///   state entity
/// - `cx`（`&mut App`）：应用上下文 / app context
///
/// 返回 / Returns：悬浮定位的控制条元素 / the floating-positioned
/// control-bar element
pub(crate) fn render_control_bar(
    state: &Entity<ImageViewerState>,
    cx: &mut App,
) -> impl IntoElement {
    let colors = **cx.theme();
    let zoom_percent = state.read(cx).zoom_percent();
    let editing = state.read(cx).editing_percent;
    let has_image = state.read(cx).image.is_some();

    let fit_state = state.clone();
    let percent_state = state.clone();
    let slider_down = state.clone();
    let slider_move = state.clone();
    let slider_up = state.clone();

    // 适配按钮：重置变换回到适应视口态。 / fit button: reset the
    // transform back to the viewport-fitted state.
    // XSmall 尺寸（24.6px）才装得进 28px 胶囊——默认 Medium 41px
    // 会把 hover 底色顶出胶囊外。 / only XSmall (24.6px) fits inside
    // the 28px capsule — the default Medium at 41px pushes its hover
    // background outside the capsule.
    let fit_button = Button::new("image-viewer-fit")
        .icon(IconName::Maximize.path())
        .icon_size(13.0)
        .ghost()
        .with_size(crate::theme::Size::XSmall)
        .on_click(move |_ev, _window, cx| {
            fit_state.update(cx, |state, cx| state.reset_transform(cx));
        });

    // 对数滑块：命中几何直接取自 `_all` 监听携带的 hitbox，无需
    // canvas 探针。按下即跳转并开始拖拽；拖出轨道继续追踪，与音量
    // 滑杆同口径。 / logarithmic slider: hit geometry comes directly
    // from the hitbox carried by the `_all` listeners — no canvas probe
    // needed. A press jumps and starts the drag; leaving the track keeps
    // tracking, matching the volume slider's semantics.
    let slider_position = zoom_slider_position_for(zoom_percent);
    let fill_ratio = (slider_position - IMAGE_ZOOM_SLIDER_MIN_POSITION) as f32
        / (IMAGE_ZOOM_SLIDER_MAX_POSITION - IMAGE_ZOOM_SLIDER_MIN_POSITION) as f32;
    let slider = div()
        .id("image-viewer-zoom-slider")
        .w(px(SLIDER_WIDTH))
        .h(ui_rem(14.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .on_mouse_down_all(move |event, phase, hitbox, window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left {
                return;
            }
            if !hitbox.is_hovered(window) {
                return;
            }
            slider_down.update(cx, |state, cx| {
                state.slider_dragging = true;
                apply_slider_position(state, event.position.x.as_f32(), hitbox.bounds, cx);
            });
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(
            div()
                .relative()
                .w_full()
                .h(px(4.0))
                .rounded_full()
                .bg(colors.secondary)
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .w(gpui::relative(fill_ratio))
                        .rounded_full()
                        .bg(colors.primary),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(-3.0))
                        .w(px(10.0))
                        .h(px(10.0))
                        .rounded_full()
                        .bg(colors.primary)
                        .left(gpui::relative(fill_ratio))
                        .ml(px(-5.0)),
                ),
        );

    // 百分比区：编辑态渲染内联输入框，否则渲染可点击文本。输入提交
    // 与失焦收口由 state 内的订阅通道负责。 / the percentage zone: the
    // editing state renders an inline input, otherwise a clickable label.
    // Commit and blur settlement live in the subscription channel inside
    // the state entity.
    let percent_zone = if editing {
        let input = Input::new(&state.read(cx).percent_input)
            .borderless()
            .text_center();
        div().w(px(52.0)).child(input).into_any_element()
    } else {
        div()
            .id("image-viewer-percent-label")
            .w(px(52.0))
            .text_center()
            .text_xs()
            .text_color(colors.popover_foreground)
            .cursor_pointer()
            .child(format!("{zoom_percent}%"))
            .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                percent_state.update(cx, |state, cx| {
                    state.begin_percent_editing(window, cx);
                });
            })
            .into_any_element()
    };

    div()
        .absolute()
        .bottom(px(10.0))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .h(px(CAPSULE_HEIGHT))
                .flex()
                .items_center()
                .gap_1p5()
                .px_2()
                .rounded_full()
                // 圆角胶囊必须裁剪内容：两端控件的 hover 底色是直角
                // 矩形，不裁剪会沿胶囊圆角溢出。 / the rounded capsule must clip its
                // content: the end controls' hover backgrounds are square-cornered
                // rectangles that otherwise spill past the capsule's rounded corners.
                .overflow_hidden()
                .bg(colors.popover.opacity(0.92))
                .border_1()
                .border_color(colors.border)
                .occlude()
                .when(!has_image, |element| element.invisible())
                .child(fit_button)
                .child(slider)
                .child(percent_zone),
        )
        // 滑块拖拽的移出追踪与抬起收口挂在定位壳上：与视口相同的
        // `_all` 通道，但只消费 slider_dragging 会话。 / the slider
        // drag's out-of-track tracking and release settlement hang on the
        // positioning shell: the same `_all` channel as the viewport, but
        // consuming only slider-drag sessions.
        .on_mouse_move_all(move |event, phase, _hitbox, _window, cx| {
            if !phase.bubble() {
                return;
            }
            slider_move.update(cx, |state, cx| {
                if !state.slider_dragging {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    state.slider_dragging = false;
                    return;
                }
                let Some(bounds) = state.slider_bounds else {
                    return;
                };
                apply_slider_position(state, event.position.x.as_f32(), bounds, cx);
            });
        })
        .on_mouse_up_all(move |event, phase, _hitbox, _window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left {
                return;
            }
            slider_up.update(cx, |state, cx| {
                if state.slider_dragging {
                    state.slider_dragging = false;
                    cx.notify();
                }
            });
        })
}

/// 按滑块轨道命中位置换算并应用缩放百分比。
///
/// Convert a slider-track hit position into a zoom percentage and apply it.
///
/// Params：
/// - `state`（`&mut ImageViewerState`）：查看器状态 / viewer state
/// - `pointer_x`（`f32`）：窗口坐标指针 x / pointer x in window coordinates
/// - `bounds`（`gpui::Bounds<gpui::Pixels>`）：滑块轨道命中边界 / slider
///   track hit bounds
/// - `cx`（`&mut gpui::Context<ImageViewerState>`）：实体上下文 / entity
///   context
fn apply_slider_position(
    state: &mut ImageViewerState,
    pointer_x: f32,
    bounds: gpui::Bounds<gpui::Pixels>,
    cx: &mut gpui::Context<ImageViewerState>,
) {
    // 拖拽追踪依赖按下瞬间捕获的轨道几何：窗口在拖拽中不动，命中边
    // 界可安全缓存在状态里。 / drag tracking relies on the track geometry
    // captured at press time: the window does not move mid-drag, so the
    // hit bounds can safely be cached in the state.
    state.slider_bounds = Some(bounds);
    let width = bounds.size.width.as_f32().max(1.0);
    let ratio = ((pointer_x - bounds.origin.x.as_f32()) / width).clamp(0.0, 1.0);
    let range = (IMAGE_ZOOM_SLIDER_MAX_POSITION - IMAGE_ZOOM_SLIDER_MIN_POSITION) as f32;
    let position = IMAGE_ZOOM_SLIDER_MIN_POSITION + (ratio * range).round() as i32;
    let current = state.zoom_percent();
    let percent = zoom_percent_for_slider_position(position, current);
    state.set_zoom_percent(percent, cx);
}
