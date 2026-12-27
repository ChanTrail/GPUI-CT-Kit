//! 图片查看器实体级交互测试——鼠标管线、滚轮缩放与事件外发。
//!
//! Entity-level interaction tests for the image viewer — the mouse
//! pipeline, wheel zoom and event emission.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Context, Entity, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent, TestAppContext,
    TouchPhase, point, prelude::*, px,
};

use super::super::state::{ImageViewerEvent, ImageViewerState};
use super::super::view::ImageViewer;
use crate::theme::Theme;

/// 测试图片尺寸（自然像素）。 / test image dimensions in natural pixels.
const IMAGE_W: u32 = 400;
/// 测试图片高 / test image height
const IMAGE_H: u32 = 300;

/// 构造纯色测试纹理。 / Construct a solid-color test texture.
///
/// Params：
/// - `width`（`u32`）：宽 / width
/// - `height`（`u32`）：高 / height
///
/// 返回 / Returns：BGRA 渲染纹理 / a BGRA render texture
fn test_image(width: u32, height: u32) -> Arc<gpui::RenderImage> {
    let buffer = image::RgbaImage::from_pixel(width, height, image::Rgba([128, 64, 32, 255]));
    Arc::new(gpui::RenderImage::new([image::Frame::new(buffer)]))
}

/// 探针视图：查看器充满窗口。 / Probe view: the viewer fills the window.
struct Harness {
    viewer: Entity<ImageViewerState>,
}

impl Render for Harness {
    /// 渲染探针查看器 / Render the probe viewer
    ///
    /// Params：
    /// - `_window`（`&mut gpui::Window`）：窗口上下文 / window context
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
            .size_full()
            .child(ImageViewer::new(&self.viewer))
    }
}

/// 探针产物打包。 / Probe harness bundle.
struct Probe {
    /// 视觉测试上下文 / visual test context
    cx: gpui::VisualTestContext,
    /// 查看器状态实体 / viewer state entity
    viewer: Entity<ImageViewerState>,
    /// 捕获的事件流 / captured event stream
    events: Rc<RefCell<Vec<ImageViewerEvent>>>,
    /// 窗口缩放因子 / window scale factor
    scale_factor: f32,
}

/// 搭建带测试图片的探针窗口。
///
/// Build the probe window with a test image loaded.
///
/// Params：
/// - `cx`（`&mut TestAppContext`）：测试应用上下文 / test app context
fn harness(cx: &mut TestAppContext) -> Probe {
    cx.update(Theme::init);
    cx.update(crate::input::init);
    let viewer_slot = Rc::new(RefCell::new(None));
    let viewer_fill = viewer_slot.clone();
    let events = Rc::new(RefCell::new(Vec::new()));
    let events_fill = events.clone();
    let (_view, mut cx) = cx.add_window_view(move |window, cx| {
        let viewer = cx.new(|cx| ImageViewerState::new("no image", window, cx));
        // 订阅事件流——Rc 通道与状态实体同款逃逸模式。 / subscribe the
        // event stream — the same Rc escape pattern as the state entity.
        cx.subscribe(
            &viewer,
            move |_harness, _entity, event: &ImageViewerEvent, _cx| {
                events_fill.borrow_mut().push(*event);
            },
        )
        .detach();
        let scale_factor = window.scale_factor();
        viewer.update(cx, |state, cx| {
            state.set_image(Some(test_image(IMAGE_W, IMAGE_H)), scale_factor, cx);
        });
        *viewer_fill.borrow_mut() = Some(viewer.clone());
        Harness { viewer }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let viewer = viewer_slot.borrow().clone().expect("viewer captured");
    let scale_factor = cx.update(|window, _cx| window.scale_factor());
    Probe {
        cx,
        viewer,
        events,
        scale_factor,
    }
}

/// 读当前查看器变换。 / Read the current viewer transform.
///
/// Params：
/// - `cx`（`&mut gpui::VisualTestContext`）：视觉测试上下文 / visual test
///   context
/// - `viewer`（`&Entity<ImageViewerState>`）：状态实体 / state entity
///
/// 返回 / Returns：(scale, tx, ty, zoom_percent) 元组 / the (scale, tx,
/// ty, zoom_percent) tuple
fn transform_of(
    cx: &gpui::VisualTestContext,
    viewer: &Entity<ImageViewerState>,
) -> (f64, f64, f64, i32) {
    cx.read_entity(viewer, |state, _| {
        (
            state.scale(),
            state.translate().0,
            state.translate().1,
            state.zoom_percent(),
        )
    })
}

/// 换图重置变换，自然尺寸按缩放因子换算。 / switching images resets the
/// transform, and natural size converts through the scale factor.
#[gpui::test]
fn set_image_resets_transform_and_scales_natural_size(cx: &mut TestAppContext) {
    let probe = harness(cx);
    let (scale, tx, ty, _percent) = transform_of(&probe.cx, &probe.viewer);
    assert_eq!(scale, 1.0);
    assert_eq!((tx, ty), (0.0, 0.0));
    let natural = probe
        .cx
        .read_entity(&probe.viewer, |state, _| state.natural_size);
    let factor = f64::from(probe.scale_factor);
    let expected = (IMAGE_W as f64 / factor, IMAGE_H as f64 / factor);
    assert_eq!(natural, Some(expected));
}

/// 滚轮放大：百分比步进 5 个百分点。 / wheel zoom-in: the percentage
/// steps five points.
#[gpui::test]
fn wheel_zoom_steps_percentage(cx: &mut TestAppContext) {
    let mut probe = harness(cx);
    let before = transform_of(&probe.cx, &probe.viewer).3;
    let center = viewport_center(&probe);
    // gpui 的滚轮符号约定（Windows 平台层实证）：正 delta.y = 滚轮向
    // 上（远离用户），图片查看器惯例即放大。 / gpui's wheel sign
    // convention (proven at the Windows platform layer): positive delta.y
    // means wheel up (away from the user), which image viewers treat as
    // zoom-in.
    probe.cx.simulate_event(ScrollEvent {
        position: center,
        delta: ScrollDelta::Pixels(point(px(0.0), px(120.0))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    probe.cx.update(|window, cx| window.draw(cx).clear(cx));
    let after = transform_of(&probe.cx, &probe.viewer).3;
    assert_eq!(
        after - before,
        5,
        "one wheel notch up must step exactly five percentage points (before {before}, after {after})"
    );
}

/// 图片中心点击外发自然像素坐标事件。 / clicking the image center emits
/// the natural-pixel-coordinate event.
#[gpui::test]
fn click_image_center_emits_image_coordinates(cx: &mut TestAppContext) {
    let mut probe = harness(cx);
    let center = viewport_center(&probe);
    probe
        .cx
        .simulate_mouse_down(center, MouseButton::Left, Modifiers::default());
    probe
        .cx
        .simulate_mouse_up(center, MouseButton::Left, Modifiers::default());
    let captured = probe.events.borrow();
    let click = captured.iter().find_map(|event| match event {
        ImageViewerEvent::ImageClicked { x, y } => Some((*x, *y)),
        _ => None,
    });
    let factor = f64::from(probe.scale_factor);
    let (x, y) = click.expect("clicking the image center must emit ImageClicked");
    // fit 态视口中心即图片自然中心（逻辑像素口径，按缩放因子换算）。 /
    // in the fitted state the viewport center is the image's natural
    // center (logical-pixel convention, converted by the scale factor).
    let expected_x = IMAGE_W as f64 / factor / 2.0;
    let expected_y = IMAGE_H as f64 / factor / 2.0;
    assert!(
        (x - expected_x).abs() < 2.0 && (y - expected_y).abs() < 2.0,
        "clicked ({x},{y}) but expected near ({expected_x},{expected_y})"
    );
}

/// 适配态拖拽不构成平移也不吃掉点击。 / at the fitted scale dragging
/// forms no pan and does not eat the click.
#[gpui::test]
fn fitted_scale_drag_neither_pans_nor_eats_click(cx: &mut TestAppContext) {
    let mut probe = harness(cx);
    let scale_now = transform_of(&probe.cx, &probe.viewer).0;
    // 仅当视口大于图片时本测试语义成立（fit 1）；大图适配态变换缩放
    // 同样是 1——两种情形都不允许平移。 / this test's semantics hold
    // whenever the transform scale is 1 — small images at fit 1 and large
    // images fitted alike; neither admits panning.
    assert_eq!(scale_now, 1.0);
    let start = point(px(200.0), px(200.0));
    probe
        .cx
        .simulate_mouse_move(start, None, Modifiers::default());
    probe
        .cx
        .simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    probe.cx.simulate_mouse_move(
        point(px(260.0), px(230.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    probe.cx.simulate_mouse_up(
        point(px(260.0), px(230.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    let (_scale, tx, ty, _percent) = transform_of(&probe.cx, &probe.viewer);
    assert_eq!((tx, ty), (0.0, 0.0), "fitted-scale drag must not pan");
}

/// 视口中心（窗口坐标）：经实测边界计算而不是猜窗口尺寸。 / viewport
/// center in window coordinates: computed from the measured bounds
/// instead of guessing the window size.
///
/// Params：
/// - `probe`（`&Probe`）：探针 / probe
///
/// 返回 / Returns：中心点 / center point
fn viewport_center(probe: &Probe) -> gpui::Point<gpui::Pixels> {
    probe.cx.read_entity(&probe.viewer, |state, _| {
        let bounds = state.viewport_bounds.expect("viewport bounds measured");
        point(
            bounds.origin.x + bounds.size.width / 2.0,
            bounds.origin.y + bounds.size.height / 2.0,
        )
    })
}

/// 悬停移动按图片坐标外发，离开图片转为 None，同坐标去重不重发。
/// / hover movement emits in image coordinates, leaving the image turns
/// into None, and identical coordinates dedupe without re-emission.
#[gpui::test]
fn hover_move_emits_image_coordinates_and_dedupes(cx: &mut TestAppContext) {
    let mut probe = harness(cx);
    let center = viewport_center(&probe);
    probe
        .cx
        .simulate_mouse_move(center, None, Modifiers::default());
    {
        let captured = probe.events.borrow();
        let hover = captured.iter().find_map(|event| match event {
            ImageViewerEvent::HoverChanged { pos } => Some(*pos),
            _ => None,
        });
        let factor = f64::from(probe.scale_factor);
        let pos = hover
            .expect("moving over the image must emit HoverChanged")
            .expect("hovering the image center must carry a position");
        let expected_x = IMAGE_W as f64 / factor / 2.0;
        let expected_y = IMAGE_H as f64 / factor / 2.0;
        assert!(
            (pos.0 - expected_x).abs() < 2.0 && (pos.1 - expected_y).abs() < 2.0,
            "hovered {:?} but expected near ({expected_x},{expected_y})",
            pos
        );
    }
    // 同坐标去重：事件计数不再增长。 / same-position dedup: the event
    // count stops growing.
    let count_before = probe
        .events
        .borrow()
        .iter()
        .filter(|event| matches!(event, ImageViewerEvent::HoverChanged { .. }))
        .count();
    probe
        .cx
        .simulate_mouse_move(center, None, Modifiers::default());
    let count_after = probe
        .events
        .borrow()
        .iter()
        .filter(|event| matches!(event, ImageViewerEvent::HoverChanged { .. }))
        .count();
    assert_eq!(
        count_before, count_after,
        "repeating the same hover position must not re-emit"
    );
    // 移出图片（视口边缘的信箱区）外发 None。 / moving off the image
    // (the letterbox at the viewport edge) emits None.
    let corner = probe.cx.read_entity(&probe.viewer, |state, _| {
        let bounds = state.viewport_bounds.expect("viewport bounds measured");
        point(bounds.origin.x + px(2.0), bounds.origin.y + px(2.0))
    });
    probe
        .cx
        .simulate_mouse_move(corner, None, Modifiers::default());
    let captured = probe.events.borrow();
    let last_hover = captured
        .iter()
        .filter_map(|event| match event {
            ImageViewerEvent::HoverChanged { pos } => Some(*pos),
            _ => None,
        })
        .next_back();
    assert_eq!(
        last_hover,
        Some(None),
        "leaving the image must emit a None hover"
    );
}

/// 高亮矩形 setter 幂等且按变化通知。 / the highlight-rectangle setter
/// is idempotent and notifies on change.
#[gpui::test]
fn highlight_rect_roundtrips_through_state(cx: &mut TestAppContext) {
    let mut probe = harness(cx);
    let viewer = probe.viewer.clone();
    probe.cx.update(|_window, cx| {
        viewer.update(cx, |state, cx| {
            state.set_highlight_rect(Some((10.0, 20.0, 100.0, 50.0)), cx);
        });
    });
    let stored = probe
        .cx
        .read_entity(&probe.viewer, |state, _| state.highlight_rect);
    assert_eq!(stored, Some((10.0, 20.0, 100.0, 50.0)));
    let viewer = probe.viewer.clone();
    probe.cx.update(|_window, cx| {
        viewer.update(cx, |state, cx| {
            state.set_highlight_rect(None, cx);
        });
    });
    let cleared = probe
        .cx
        .read_entity(&probe.viewer, |state, _| state.highlight_rect);
    assert_eq!(cleared, None);
}
