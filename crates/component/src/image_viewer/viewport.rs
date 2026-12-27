//! 图片查看器视口：渲染与鼠标交互。
//!
//! Image viewer viewport: rendering and mouse interaction.
//!
//! 渲染走 `canvas` + `window.paint_image` 全手动变换路径：视口边界作
//! 裁剪矩形，图片矩形由平移/缩放状态按纯函数算出——越界部分由
//! `paint_image` 的子图块裁剪自然消化。交互为三条鼠标通道：滚轮缩
//! 放（光标锚定）、拖拽平移（越出视口持续追踪，与 `Split` 分割条同
//! 款 `_all` 监听模式）、点击判别（位移阈值内未进入拖拽的抬起换算
//! 为图片自然像素坐标外发事件）。 / Rendering takes the fully manual
//! `canvas` + `window.paint_image` transform path: the viewport bounds
//! act as the clip rectangle while the image rectangle is computed from
//! the pan/zoom state through pure functions — overflow is naturally
//! absorbed by `paint_image`'s sub-tile clipping. Interaction spans three
//! mouse channels: wheel zoom (cursor-anchored), drag panning (keeps
//! tracking outside the viewport — the same `_all` listener pattern as
//! the `Split` splitter), and click discrimination (a release within the
//! displacement threshold converts into natural image-pixel coordinates
//! and emits an event).

use gpui::{App, Corners, Entity, MouseButton, div, point, prelude::*, px, size};

use crate::theme::ActiveTheme;

use super::pan::{image_display_rect, viewport_point_to_image};
use super::state::{
    CLICK_DRAG_THRESHOLD_PX, ImageViewerEvent, ImageViewerState, PressState,
    window_point_to_viewport,
};

/// 装配视口元素。
///
/// Assemble the viewport element.
///
/// 本函数只承担一次性元素装配：状态读写全部经实体闭包，几何计算全
/// 部委托 `pan`/`zoom` 纯函数。 / this function performs only one-shot
/// element assembly: state access goes entirely through entity closures
/// and geometry is fully delegated to the `pan`/`zoom` pure functions.
///
/// Params：
/// - `state`（`&Entity<ImageViewerState>`）：查看器状态实体 / viewer
///   state entity
/// - `cx`（`&mut App`）：应用上下文 / app context
///
/// 返回 / Returns：视口元素 / the viewport element
pub(crate) fn render_viewport(state: &Entity<ImageViewerState>, cx: &mut App) -> impl IntoElement {
    let colors = **cx.theme();
    let wheel_state = state.clone();
    let down_state = state.clone();
    let move_state = state.clone();
    let up_state = state.clone();
    let canvas_state = state.clone();

    // 有图即呈指针光标——查看器点击图片坐标外发是无条件能力，可点
    // 击性由设计保证；精确的格子命中反馈由悬停高亮承担。 / the
    // pointer cursor appears whenever an image is present — the viewer's
    // image-coordinate click emission is an unconditional capability, so
    // clickability holds by design; precise cell-hit feedback is carried
    // by the hover highlight.
    let interactive = state.read(cx).image.is_some();
    div()
        .id("image-viewer-viewport")
        .size_full()
        .overflow_hidden()
        .relative()
        .bg(colors.background)
        .when(interactive, |this| this.cursor_pointer())
        // 滚轮缩放：delta 符号即方向，光标位置换算为视口本地坐标后交
        // 给状态的纯函数通道。触摸板双指滚动同样经此通道，行/像素两种
        // delta 口径不影响方向判定。 / wheel zoom: the delta sign is the
        // direction; the cursor position converts into viewport-local
        // coordinates before entering the state's pure-function channel.
        // Trackpad two-finger scrolling takes the same channel, and the
        // line/pixel delta conventions do not affect direction detection.
        .on_scroll(move |event, _window, cx| {
            wheel_state.update(cx, |state, cx| {
                if state.image.is_none() {
                    return;
                }
                let Some(bounds) = state.viewport_bounds else {
                    return;
                };
                let (local_x, local_y) = window_point_to_viewport(
                    event.position.x.as_f32(),
                    event.position.y.as_f32(),
                    &bounds,
                );
                let delta = event.delta.pixel_delta(px(20.0), bounds.size);
                let direction = if delta.y.as_f32() > 0.0 { 1 } else { -1 };
                state.apply_wheel_zoom(local_x, local_y, direction, cx);
            });
        })
        // 按下：记录状态机快照。拖拽与点击共用同一通道，是否分流由位
        // 移阈值在移动/抬起时决定。 / press: record the state-machine
        // snapshot. Dragging and clicking share one channel; the split
        // decision is made by the displacement threshold at move/release
        // time.
        .on_mouse_down_all(move |event, phase, hitbox, window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left {
                return;
            }
            if !hitbox.is_hovered(window) {
                return;
            }
            down_state.update(cx, |state, _cx| {
                if state.image.is_none() {
                    return;
                }
                state.press = Some(PressState {
                    press_x: event.position.x.as_f32(),
                    press_y: event.position.y.as_f32(),
                    translate_x: state.translate.0,
                    translate_y: state.translate.1,
                    dragging: false,
                });
            });
        })
        // 移动：越过阈值即进入拖拽平移；未按时不按 pressed_button 提
        // 前终止——抬起事件会统一收口。 / move: crossing the threshold
        // enters drag-panning; a released button does not end the session
        // early — the release event settles everything uniformly.
        .on_mouse_move_all(move |event, phase, hitbox, _window, cx| {
            if !phase.bubble() {
                return;
            }
            move_state.update(cx, |state, cx| {
                // 悬停追踪与拖拽状态机并行：无论是否按下都换算图片坐
                // 标外发（去重在 update_hover 内部），宿主据此反演格
                // 子命中。拖拽中图片随光标同步移动，高亮自然保持粘在
                // 原格子上，无需特殊处理。 / hover tracking runs in
                // parallel with the drag state machine: image-coordinate
                // conversion emits regardless of press state (dedup lives
                // inside update_hover) so the host can invert cell hits.
                // While dragging, the image moves with the cursor, so the
                // highlight naturally stays glued to its original cell —
                // no special handling needed.
                let hover_pos = if state.image.is_some() && hitbox.bounds.contains(&event.position)
                {
                    state.viewport_bounds.and_then(|bounds| {
                        let (local_x, local_y) = window_point_to_viewport(
                            event.position.x.as_f32(),
                            event.position.y.as_f32(),
                            &bounds,
                        );
                        state.metrics().and_then(|metrics| {
                            viewport_point_to_image(
                                local_x,
                                local_y,
                                state.translate.0,
                                state.translate.1,
                                state.scale,
                                &metrics,
                            )
                        })
                    })
                } else {
                    None
                };
                state.update_hover(hover_pos, cx);
                let Some(press) = state.press.as_mut() else {
                    return;
                };
                let dx = event.position.x.as_f32() - press.press_x;
                let dy = event.position.y.as_f32() - press.press_y;
                if !press.dragging {
                    if dx.abs() < CLICK_DRAG_THRESHOLD_PX && dy.abs() < CLICK_DRAG_THRESHOLD_PX {
                        return;
                    }
                    // 缩放不超过适配态时没有可平移空间，越阈位移不构成
                    // 拖拽也不吃掉点击——参考实现同样只在 scale>1 时才
                    // 进入拖拽。 / at or below the fitted scale there is no
                    // panning slack, so threshold-crossing displacement
                    // forms neither a drag nor eats the click — the
                    // reference implementation likewise only enters
                    // dragging when scale > 1.
                    if state.scale <= 1.0 {
                        return;
                    }
                    press.dragging = true;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    state.press = None;
                    return;
                }
                state.apply_pan_delta(f64::from(dx), f64::from(dy), cx);
            });
        })
        // 抬起：拖拽收口；未拖拽且命中视口内则换算图片坐标外发点击。
        // / release: settles a drag; without a drag and inside the
        // viewport, converts into image coordinates and emits the click.
        .on_mouse_up_all(move |event, phase, hitbox, _window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left {
                return;
            }
            up_state.update(cx, |state, cx| {
                let Some(press) = state.press.take() else {
                    return;
                };
                if press.dragging {
                    return;
                }
                if !hitbox.bounds.contains(&event.position) {
                    return;
                }
                let Some(bounds) = state.viewport_bounds else {
                    return;
                };
                let (local_x, local_y) = window_point_to_viewport(
                    event.position.x.as_f32(),
                    event.position.y.as_f32(),
                    &bounds,
                );
                let Some(metrics) = state.metrics() else {
                    return;
                };
                if let Some((x, y)) = viewport_point_to_image(
                    local_x,
                    local_y,
                    state.translate.0,
                    state.translate.1,
                    state.scale,
                    &metrics,
                ) {
                    cx.emit(ImageViewerEvent::ImageClicked { x, y });
                }
            });
        })
        .child(
            gpui::canvas(
                move |bounds, _window, app| {
                    // 探针写回只在几何变化时更新，避免测量写入本身又触
                    // 发重绘的无限循环。 / the probe write-back only
                    // updates when the geometry changes, avoiding an
                    // infinite repaint loop caused by the measurement
                    // write itself.
                    let changed = canvas_state.read(app).viewport_bounds != Some(bounds);
                    if changed {
                        canvas_state.update(app, |state, cx| {
                            state.viewport_bounds = Some(bounds);
                            cx.notify();
                        });
                    }
                    let snapshot = canvas_state.read(app);
                    (
                        snapshot.image.clone(),
                        snapshot.natural_size,
                        snapshot.scale,
                        snapshot.translate,
                        snapshot.highlight_rect,
                    )
                },
                move |bounds, data, window, _app| {
                    let (image, natural_size, scale, translate, highlight_rect) = data;
                    let (Some(image), Some((natural_w, natural_h))) = (image, natural_size) else {
                        return;
                    };
                    let Some(metrics) = super::pan::viewport_metrics(
                        f64::from(bounds.size.width.as_f32()),
                        f64::from(bounds.size.height.as_f32()),
                        natural_w,
                        natural_h,
                    ) else {
                        return;
                    };
                    let (left, top, width, height) =
                        image_display_rect(translate.0, translate.1, scale, &metrics);
                    let image_bounds = gpui::Bounds {
                        origin: point(
                            bounds.origin.x + px(left as f32),
                            bounds.origin.y + px(top as f32),
                        ),
                        size: size(px(width as f32), px(height as f32)),
                    };
                    window
                        .paint_image(bounds, image_bounds, Corners::all(px(0.0)), image, 0, false)
                        .ok();
                    // 悬停高亮：与图片同一变换管线换算——显示倍率
                    // total 把自然像素 rect 映射进视口本地坐标，再平
                    // 移到窗口坐标。半透明填充+描边既标示可点击命中
                    // 区又不遮蔽格子内容；越界部分由视口
                    // overflow_hidden 自然裁剪。 / hover highlight:
                    // converts through the same transform pipeline as
                    // the image — the display ratio total maps the
                    // natural-pixel rect into viewport-local coordinates,
                    // then offsets into window coordinates. The
                    // translucent fill plus outline marks the clickable
                    // hit zone without occluding cell content; overflow
                    // is naturally clipped by the viewport's
                    // overflow_hidden.
                    if let Some((hx, hy, hw, hh)) = highlight_rect {
                        let total = metrics.fit_ratio * scale;
                        let (img_left, img_top, _, _) = super::pan::image_display_rect(
                            translate.0,
                            translate.1,
                            scale,
                            &metrics,
                        );
                        let hl_bounds = gpui::Bounds {
                            origin: point(
                                bounds.origin.x + px((img_left + hx * total) as f32),
                                bounds.origin.y + px((img_top + hy * total) as f32),
                            ),
                            size: size(px((hw * total) as f32), px((hh * total) as f32)),
                        };
                        window.paint_quad(gpui::quad(
                            hl_bounds,
                            Corners::all(px(0.0)),
                            gpui::hsla(0.0, 0.0, 1.0, 0.16),
                            gpui::Edges::all(px(1.5)),
                            gpui::hsla(0.0, 0.0, 1.0, 0.75),
                            gpui::BorderStyle::default(),
                        ));
                    }
                },
            )
            .size_full(),
        )
}
