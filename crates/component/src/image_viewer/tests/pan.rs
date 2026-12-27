//! 视口几何与锚定平移纯数学测试。
//!
//! Pure viewport geometry and anchored-pan math tests.

use crate::image_viewer::pan::{
    anchored_zoom_translate, clamp_anchor_to_image, clamp_translate, image_display_rect,
    viewport_metrics, viewport_point_to_image,
};

/// 适配倍率：大图缩进、小图不放大。 / fit ratio: large images shrink in,
/// small images never upscale.
#[test]
fn fit_ratio_shrinks_large_and_never_enlarges_small() {
    // 4000x3000 图片进 1000x800 视口：受限侧 1000/4000=0.25。 /
    // a 4000x3000 image in a 1000x800 viewport: the constraining side is
    // 1000/4000 = 0.25.
    let metrics = viewport_metrics(1000.0, 800.0, 4000.0, 3000.0).unwrap();
    assert_eq!(metrics.fit_ratio, 0.25);
    assert_eq!(metrics.base_width, 1000.0);
    assert_eq!(metrics.base_height, 750.0);
    // 100x80 小图进同视口：fit 1 保持自然尺寸。 / a 100x80 small image
    // in the same viewport: fit 1 keeps natural size.
    let small = viewport_metrics(1000.0, 800.0, 100.0, 80.0).unwrap();
    assert_eq!(small.fit_ratio, 1.0);
    assert_eq!(small.base_width, 100.0);
    // 非法维度。 / invalid dimensions.
    assert!(viewport_metrics(0.0, 800.0, 100.0, 80.0).is_none());
    assert!(viewport_metrics(1000.0, 800.0, -1.0, 80.0).is_none());
    assert!(viewport_metrics(1000.0, 800.0, 100.0, f64::NAN).is_none());
}

/// 平移钳制：适配态归零，放大后每轴可行域为溢出量一半。 / translation
/// clamping: fitted state zeroes out; zoomed-in slack is half the overflow
/// per axis.
#[test]
fn translate_clamp_zeroes_fitted_and_bounds_zoomed() {
    let metrics = viewport_metrics(1000.0, 800.0, 4000.0, 3000.0).unwrap();
    // scale <= 1：无论输入都回居中。 / scale <= 1: any input returns to
    // center.
    assert_eq!(clamp_translate(500.0, -300.0, 1.0, &metrics), (0.0, 0.0));
    assert_eq!(clamp_translate(500.0, -300.0, 0.5, &metrics), (0.0, 0.0));
    // scale 2：x 可行域 (1000*2-1000)/2=500，y (750*2-800)/2=350。 /
    // scale 2: x slack (1000*2-1000)/2 = 500, y (750*2-800)/2 = 350.
    assert_eq!(
        clamp_translate(600.0, -400.0, 2.0, &metrics),
        (500.0, -350.0)
    );
    assert_eq!(clamp_translate(120.0, -80.0, 2.0, &metrics), (120.0, -80.0));
}

/// 锚定缩放不动点性质：锚点下的图片内容在缩放前后保持屏幕位置。 /
/// the anchored-zoom fixed-point property: image content under the anchor
/// keeps its screen position across the zoom.
#[test]
fn anchored_zoom_keeps_anchor_content_stationary() {
    let metrics = viewport_metrics(1000.0, 800.0, 4000.0, 3000.0).unwrap();
    let anchor = (700.0, 300.0);
    let prev_scale = 1.0;
    let next_scale = 2.0;
    // 缩放前锚点对应的图片本地坐标。 / the image-local coordinate under
    // the anchor before zooming.
    let before = viewport_point_to_image(anchor.0, anchor.1, 0.0, 0.0, prev_scale, &metrics)
        .expect("anchor inside image at fit");
    let (tx, ty) = anchored_zoom_translate(
        anchor.0, anchor.1, 0.0, 0.0, prev_scale, next_scale, &metrics,
    );
    // 缩放后同一锚点应反解出同一图片本地坐标。 / after zooming the same
    // anchor must invert to the same image-local coordinate.
    let after = viewport_point_to_image(anchor.0, anchor.1, tx, ty, next_scale, &metrics)
        .expect("anchor stays inside image after zoom");
    assert!(
        (before.0 - after.0).abs() < 1e-6 && (before.1 - after.1).abs() < 1e-6,
        "anchor content drifted: before {before:?}, after {after:?}"
    );
}

/// 锚点钳制：落在信箱区的光标收进图片矩形边缘。 / anchor clamping: a
/// cursor in the letterbox area is pulled onto the image rectangle's edge.
#[test]
fn anchor_clamped_into_image_rectangle() {
    let metrics = viewport_metrics(1000.0, 800.0, 4000.0, 3000.0).unwrap();
    // fit 态图片矩形：x 0..1000，y 25..775（base 750 居中于 800）。 /
    // fitted image rectangle: x 0..1000, y 25..775 (base 750 centered in
    // 800).
    let (ax, ay) = clamp_anchor_to_image(500.0, 10.0, 0.0, 0.0, 1.0, &metrics);
    assert_eq!(ax, 500.0);
    assert_eq!(ay, 25.0);
    // 图片内的光标不动。 / a cursor inside the image is untouched.
    let (ix, iy) = clamp_anchor_to_image(500.0, 400.0, 0.0, 0.0, 1.0, &metrics);
    assert_eq!((ix, iy), (500.0, 400.0));
}

/// 视口坐标反解图片自然像素：中心、边缘与图外。 / viewport-to-image
/// inversion: center, edges and outside.
#[test]
fn viewport_point_inverts_to_image_pixels() {
    let metrics = viewport_metrics(1000.0, 800.0, 4000.0, 3000.0).unwrap();
    // 视口中心即图片自然中心（fit 态）。 / the viewport center is the
    // image's natural center in the fitted state.
    let center = viewport_point_to_image(500.0, 400.0, 0.0, 0.0, 1.0, &metrics).unwrap();
    assert!((center.0 - 2000.0).abs() < 1e-6);
    assert!((center.1 - 1500.0).abs() < 1e-6);
    // 信箱区返回 None。 / letterbox areas yield None.
    assert!(viewport_point_to_image(500.0, 5.0, 0.0, 0.0, 1.0, &metrics).is_none());
}

/// 显示矩形：fit 居中、缩放平移正确传播。 / display rectangle: fitted
/// centering, correct zoom/pan propagation.
#[test]
fn display_rect_centers_and_propagates_transform() {
    let metrics = viewport_metrics(1000.0, 800.0, 4000.0, 3000.0).unwrap();
    let (left, top, width, height) = image_display_rect(0.0, 0.0, 1.0, &metrics);
    assert_eq!((left, top, width, height), (0.0, 25.0, 1000.0, 750.0));
    // scale 2 平移 100/50：宽 2000 高 1500，中心 (500+100, 400+50)。 /
    // scale 2 with 100/50 translation: 2000 wide 1500 high, center at
    // (500+100, 400+50).
    let (left, top, width, height) = image_display_rect(100.0, 50.0, 2.0, &metrics);
    assert_eq!(width, 2000.0);
    assert_eq!(height, 1500.0);
    assert_eq!(left + width / 2.0, 600.0);
    assert_eq!(top + height / 2.0, 450.0);
}
