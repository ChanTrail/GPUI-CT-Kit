//! 图片查看器视口几何与锚定平移纯数学。
//!
//! Pure viewport geometry and anchored-pan math for the image viewer.
//!
//! 坐标约定：所有几何都在视口本地坐标系（原点为视口内容盒左上角，
//! 单位屏幕像素）。图片初始中心位于视口中心，平移量是图片中心相对
//! 视口中心的偏移；变换缩放叠加在适配布局之上（1 = 适应视口）。语
//! 义移植自 StripchatRecorder `useImagePreview.ts` 的
//! `getPreviewMetrics`/`clampPreviewTranslate`/滚轮锚定段。 /
//! coordinate conventions: all geometry lives in viewport-local
//! coordinates (origin at the viewport content box's top-left corner, in
//! screen pixels). The image's initial center coincides with the viewport
//! center; translation is the image center's offset from the viewport
//! center; the transform scale is applied on top of the fitted layout
//! (1 = fit). The semantics are ported from StripchatRecorder's
//! `useImagePreview.ts` — `getPreviewMetrics`/`clampPreviewTranslate` and
//! the wheel-anchor section.

/// 视口几何度量。 / Viewport geometry metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportMetrics {
    /// 视口内容盒宽（屏幕像素）/ viewport content-box width in screen pixels
    pub content_width: f64,
    /// 视口内容盒高（屏幕像素）/ viewport content-box height in screen pixels
    pub content_height: f64,
    /// 图片自然宽（图片像素）/ image natural width in image pixels
    pub natural_width: f64,
    /// 图片自然高（图片像素）/ image natural height in image pixels
    pub natural_height: f64,
    /// 适配倍率：base/natural（不超过 1——小图不放大）/ fit ratio
    /// base/natural (capped at 1 — small images are never enlarged)
    pub fit_ratio: f64,
    /// 适配后布局宽（屏幕像素）/ fitted layout width in screen pixels
    pub base_width: f64,
    /// 适配后布局高（屏幕像素）/ fitted layout height in screen pixels
    pub base_height: f64,
}

impl ViewportMetrics {
    /// 视口内容盒中心 x。 / viewport content-box center x.
    pub fn center_x(&self) -> f64 {
        self.content_width / 2.0
    }

    /// 视口内容盒中心 y。 / viewport content-box center y.
    pub fn center_y(&self) -> f64 {
        self.content_height / 2.0
    }
}

/// 计算视口几何度量。
///
/// Compute viewport geometry metrics.
///
/// 适配语义与 `object-fit: contain` 加"小图不放大"一致：适配倍率取
/// `min(1, 宽比, 高比)`，大图按比例缩进视口、小图保持自然尺寸居中。 /
/// the fit semantics match `object-fit: contain` plus "never enlarge small
/// images": the fit ratio is `min(1, width ratio, height ratio)` — large
/// images shrink proportionally into the viewport while small images stay
/// at natural size centered.
///
/// Params：
/// - `content_width`/`content_height`（`f64`）：视口内容盒尺寸（屏幕像
///   素）/ viewport content-box size in screen pixels
/// - `natural_width`/`natural_height`（`f64`）：图片自然尺寸（图片像
///   素）/ image natural size in image pixels
///
/// 返回 / Returns：尺寸全部有效时为 `Some`；任一维度非正或非有限为
/// `None` / `Some` when every dimension is valid; `None` when any
/// dimension is non-positive or non-finite
pub fn viewport_metrics(
    content_width: f64,
    content_height: f64,
    natural_width: f64,
    natural_height: f64,
) -> Option<ViewportMetrics> {
    if !content_width.is_finite()
        || !content_height.is_finite()
        || !natural_width.is_finite()
        || !natural_height.is_finite()
        || content_width <= 0.0
        || content_height <= 0.0
        || natural_width <= 0.0
        || natural_height <= 0.0
    {
        return None;
    }
    let fit_ratio = (content_width / natural_width)
        .min(content_height / natural_height)
        .min(1.0);
    Some(ViewportMetrics {
        content_width,
        content_height,
        natural_width,
        natural_height,
        fit_ratio,
        base_width: natural_width * fit_ratio,
        base_height: natural_height * fit_ratio,
    })
}

/// 把平移偏移限制在合法范围内，防止图片移出视口。
///
/// Clamp a translation offset to the valid range, preventing the image
/// from leaving the viewport.
///
/// 变换缩放不超过 1 时图片不超出适配尺寸，无需也不允许平移（回到居
/// 中）；超过 1 时每个轴的可行域是图片缩放尺寸超出视口尺寸的一半。 /
/// when the transform scale does not exceed 1 the image never exceeds its
/// fitted size, so panning is neither needed nor allowed (it returns to
/// center); beyond 1 each axis admits half of the amount the scaled image
/// overflows the viewport.
///
/// Params：
/// - `x`/`y`（`f64`）：目标平移偏移 / target translation offset
/// - `scale`（`f64`）：当前变换缩放 / current transform scale
/// - `metrics`（`&ViewportMetrics`）：视口几何 / viewport geometry
///
/// 返回 / Returns：限制后的平移偏移 / clamped translation offset
pub fn clamp_translate(x: f64, y: f64, scale: f64, metrics: &ViewportMetrics) -> (f64, f64) {
    if scale <= 1.0 {
        return (0.0, 0.0);
    }
    let max_x = ((metrics.base_width * scale - metrics.content_width) / 2.0).max(0.0);
    let max_y = ((metrics.base_height * scale - metrics.content_height) / 2.0).max(0.0);
    (x.clamp(-max_x, max_x), y.clamp(-max_y, max_y))
}

/// 以指定锚点计算缩放后的新平移量。
///
/// Compute the post-zoom translation anchored at a given viewport point.
///
/// 锚点处的图片内容在缩放前后保持不动：先把锚点反解到缩放前的图片
/// 本地坐标，再用新缩放反推使该本地坐标仍落在锚点上的平移量，最后
/// 按新缩放钳制。 / the image content at the anchor stays stationary
/// across the zoom: the anchor is first inverted into pre-zoom image-local
/// coordinates, then the translation that keeps that local point on the
/// anchor under the new scale is derived, clamped at the new scale
/// afterwards.
///
/// Params：
/// - `anchor_x`/`anchor_y`（`f64`）：视口本地坐标锚点 / anchor in
///   viewport-local coordinates
/// - `translate_x`/`translate_y`（`f64`）：当前平移量 / current translation
/// - `prev_scale`（`f64`）：缩放前变换倍率 / pre-zoom transform scale
/// - `next_scale`（`f64`）：缩放后变换倍率 / post-zoom transform scale
/// - `metrics`（`&ViewportMetrics`）：视口几何 / viewport geometry
///
/// 返回 / Returns：钳制后的新平移量 / clamped new translation
pub fn anchored_zoom_translate(
    anchor_x: f64,
    anchor_y: f64,
    translate_x: f64,
    translate_y: f64,
    prev_scale: f64,
    next_scale: f64,
    metrics: &ViewportMetrics,
) -> (f64, f64) {
    if prev_scale <= 0.0 || next_scale == prev_scale {
        return clamp_translate(translate_x, translate_y, next_scale, metrics);
    }
    let cur_center_x = metrics.center_x() + translate_x;
    let cur_center_y = metrics.center_y() + translate_y;
    let local_x = (anchor_x - cur_center_x) / prev_scale;
    let local_y = (anchor_y - cur_center_y) / prev_scale;
    let next_x = anchor_x - metrics.center_x() - local_x * next_scale;
    let next_y = anchor_y - metrics.center_y() - local_y * next_scale;
    clamp_translate(next_x, next_y, next_scale, metrics)
}

/// 把视口本地坐标的光标钳制到当前图片显示矩形内，作为滚轮缩放锚点。
///
/// Clamp a viewport-local cursor position into the currently displayed
/// image rectangle, producing the wheel-zoom anchor.
///
/// 光标可能落在图片之外的信箱/邮筒区（例如宽图上下留白）；直接以越
/// 界光标为锚点会把图片推向对角，因此先把锚点收进图片矩形——与参
/// 考实现一致。 / the cursor may sit in letterbox/pillarbox areas outside
/// the image (for example the horizontal bands around a wide image);
/// anchoring directly on an out-of-image cursor would push the image
/// diagonally, so the anchor is first clamped into the image rectangle —
/// matching the reference implementation.
///
/// Params：
/// - `cursor_x`/`cursor_y`（`f64`）：视口本地光标 / viewport-local cursor
/// - `translate_x`/`translate_y`（`f64`）：当前平移量 / current translation
/// - `scale`（`f64`）：当前变换缩放 / current transform scale
/// - `metrics`（`&ViewportMetrics`）：视口几何 / viewport geometry
///
/// 返回 / Returns：钳制后的锚点 / clamped anchor point
pub fn clamp_anchor_to_image(
    cursor_x: f64,
    cursor_y: f64,
    translate_x: f64,
    translate_y: f64,
    scale: f64,
    metrics: &ViewportMetrics,
) -> (f64, f64) {
    let cur_center_x = metrics.center_x() + translate_x;
    let cur_center_y = metrics.center_y() + translate_y;
    let half_w = metrics.base_width * scale / 2.0;
    let half_h = metrics.base_height * scale / 2.0;
    (
        cursor_x.clamp(cur_center_x - half_w, cur_center_x + half_w),
        cursor_y.clamp(cur_center_y - half_h, cur_center_y + half_h),
    )
}

/// 把视口本地坐标换算为图片自然像素坐标。
///
/// Convert viewport-local coordinates into natural image-pixel coordinates.
///
/// 渲染总倍率是 `fit_ratio * scale`（自然像素 → 屏幕像素）；以图片当
/// 前显示矩形的左上角为原点反解。坐标落在图片外时为 `None`——点击
/// 事件不应把信箱区伪装成图片内容。 / the total rendering ratio is
/// `fit_ratio * scale` (natural pixels → screen pixels); the inversion
/// origins at the top-left corner of the image's current display
/// rectangle. Coordinates outside the image yield `None` — click events
/// must not masquerade letterbox areas as image content.
///
/// Params：
/// - `local_x`/`local_y`（`f64`）：视口本地坐标 / viewport-local point
/// - `translate_x`/`translate_y`（`f64`）：当前平移量 / current translation
/// - `scale`（`f64`）：当前变换缩放 / current transform scale
/// - `metrics`（`&ViewportMetrics`）：视口几何 / viewport geometry
///
/// 返回 / Returns：图片自然像素坐标；在图片外为 `None` / natural
/// image-pixel coordinates, or `None` when outside the image
pub fn viewport_point_to_image(
    local_x: f64,
    local_y: f64,
    translate_x: f64,
    translate_y: f64,
    scale: f64,
    metrics: &ViewportMetrics,
) -> Option<(f64, f64)> {
    let total = metrics.fit_ratio * scale;
    if total <= 0.0 || !total.is_finite() {
        return None;
    }
    let display_w = metrics.natural_width * total;
    let display_h = metrics.natural_height * total;
    let left = metrics.center_x() + translate_x - display_w / 2.0;
    let top = metrics.center_y() + translate_y - display_h / 2.0;
    let image_x = (local_x - left) / total;
    let image_y = (local_y - top) / total;
    if image_x < 0.0
        || image_y < 0.0
        || image_x > metrics.natural_width
        || image_y > metrics.natural_height
    {
        return None;
    }
    Some((image_x, image_y))
}

/// 计算图片显示矩形在视口本地坐标中的位置和尺寸。
///
/// Compute the image's display rectangle in viewport-local coordinates.
///
/// 绘制层把该矩形平移回窗口坐标后交给 `paint_image` 的 image_bounds；
/// 矩形允许大幅越出视口（缩放/平移态），裁剪由视口边界负责。 / the
/// paint layer translates this rectangle back into window coordinates and
/// hands it to `paint_image` as image_bounds; the rectangle may extend far
/// beyond the viewport (zoomed/panned states) — clipping is the viewport
/// bounds' job.
///
/// Params：
/// - `translate_x`/`translate_y`（`f64`）：当前平移量 / current translation
/// - `scale`（`f64`）：当前变换缩放 / current transform scale
/// - `metrics`（`&ViewportMetrics`）：视口几何 / viewport geometry
///
/// 返回 / Returns：(left, top, width, height) 视口本地矩形 / the
/// viewport-local rectangle as (left, top, width, height)
pub fn image_display_rect(
    translate_x: f64,
    translate_y: f64,
    scale: f64,
    metrics: &ViewportMetrics,
) -> (f64, f64, f64, f64) {
    let total = metrics.fit_ratio * scale;
    let display_w = metrics.natural_width * total;
    let display_h = metrics.natural_height * total;
    let left = metrics.center_x() + translate_x - display_w / 2.0;
    let top = metrics.center_y() + translate_y - display_h / 2.0;
    (left, top, display_w, display_h)
}
