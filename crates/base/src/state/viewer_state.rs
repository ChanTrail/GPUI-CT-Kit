//! 媒体查看器行为状态机 / Media-viewer behavior state machine
//!
//! 缩放/平移的纯数学内核：缩放钳制、以指针为锚的缩放（zoom-at-point）、
//! 适配模式换算与平移约束。图片查看器、分割预览画布共用这套行为；
//! 它不假设任何渲染方式。 / The pure math kernel of zoom/pan: zoom
//! clamping, zoom-at-point anchoring, fit-mode conversion and pan
//! constraint. Image viewers and split-preview canvases share this
//! behavior; it assumes nothing about rendering.

/// 内容在视口内的适配模式。 / How content fits inside the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FitMode {
    /// 完整容纳（可能留边） / contain fully (may letterbox)
    #[default]
    Contain,
    /// 填满视口（可能裁切） / cover the viewport (may crop)
    Cover,
    /// 原始像素 1:1 / original pixels at 1:1
    Original,
}

/// 缩放行为的边界。 / Zoom behavior bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomBounds {
    /// 最小缩放 / minimum zoom
    pub min: f32,
    /// 最大缩放 / maximum zoom
    pub max: f32,
}

impl Default for ZoomBounds {
    /// 默认 2%–3200%，覆盖图片查看常见区间。 / Default 2%–3200%, covering
    /// common image-viewing ranges.
    fn default() -> Self {
        Self {
            min: 0.02,
            max: 32.0,
        }
    }
}

/// 计算适配模式下的基准缩放。 / Compute the base zoom for a fit mode.
///
/// Params：
/// - `content_w`（`f32`）：内容宽 / content width
/// - `content_h`（`f32`）：内容高 / content height
/// - `viewport_w`（`f32`）：视口宽 / viewport width
/// - `viewport_h`（`f32`）：视口高 / viewport height
/// - `mode`（`FitMode`）：适配模式 / fit mode
#[must_use]
pub fn fit_zoom(
    content_w: f32,
    content_h: f32,
    viewport_w: f32,
    viewport_h: f32,
    mode: FitMode,
) -> f32 {
    if content_w <= 0.0 || content_h <= 0.0 || viewport_w <= 0.0 || viewport_h <= 0.0 {
        return 1.0;
    }
    let sx = viewport_w / content_w;
    let sy = viewport_h / content_h;
    match mode {
        FitMode::Contain => sx.min(sy),
        FitMode::Cover => sx.max(sy),
        FitMode::Original => 1.0,
    }
}

/// 以视口内一点为锚缩放：锚点下的内容像素在缩放前后保持不动。
/// Zoom anchored at a viewport point: the content pixel under the anchor
/// stays put across the zoom change.
///
/// 返回新的 `(zoom, pan_x, pan_y)`。推导：内容点 `c = (anchor - pan) / zoom`，
/// 要求 `(anchor - pan') / zoom' = c`，解得 `pan' = anchor - c * zoom'`。
/// Returns the new `(zoom, pan_x, pan_y)`. Derivation: content point
/// `c = (anchor - pan) / zoom`; requiring `(anchor - pan') / zoom' = c`
/// yields `pan' = anchor - c * zoom'`.
///
/// Params：
/// - `zoom`（`f32`）：当前缩放 / current zoom
/// - `pan_x`（`f32`）：当前水平平移 / current horizontal pan
/// - `pan_y`（`f32`）：当前垂直平移 / current vertical pan
/// - `anchor_x`（`f32`）：锚点视口 x / anchor viewport x
/// - `anchor_y`（`f32`）：锚点视口 y / anchor viewport y
/// - `factor`（`f32`）：缩放倍率（>1 放大） / zoom factor (>1 zooms in)
/// - `bounds`（`ZoomBounds`）：缩放边界 / zoom bounds
#[must_use]
pub fn zoom_at_point(
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
    anchor_x: f32,
    anchor_y: f32,
    factor: f32,
    bounds: ZoomBounds,
) -> (f32, f32, f32) {
    let new_zoom = (zoom * factor).clamp(bounds.min, bounds.max);
    if zoom <= 0.0 || (new_zoom - zoom).abs() < f32::EPSILON {
        return (new_zoom, pan_x, pan_y);
    }
    let content_x = (anchor_x - pan_x) / zoom;
    let content_y = (anchor_y - pan_y) / zoom;
    (
        new_zoom,
        anchor_x - content_x * new_zoom,
        anchor_y - content_y * new_zoom,
    )
}

/// 查看器交互的持久行为状态。 / Persistent behavior state of viewer interaction.
#[derive(Clone, Copy, Debug)]
pub struct ViewerBehavior {
    /// 当前缩放 / current zoom
    zoom: f32,
    /// 水平平移 / horizontal pan
    pan_x: f32,
    /// 垂直平移 / vertical pan
    pan_y: f32,
    /// 缩放边界 / zoom bounds
    bounds: ZoomBounds,
}

impl Default for ViewerBehavior {
    /// 默认状态：1:1 无平移。 / Default state: 1:1 with no pan.
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            bounds: ZoomBounds::default(),
        }
    }
}

impl ViewerBehavior {
    /// 当前缩放。 / Current zoom.
    #[must_use]
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// 当前平移 `(x, y)`。 / Current pan `(x, y)`.
    #[must_use]
    pub fn pan(&self) -> (f32, f32) {
        (self.pan_x, self.pan_y)
    }

    /// 直接设置缩放（经边界钳制，平移不动）。 / Set zoom directly (clamped
    /// to bounds, pan untouched).
    ///
    /// Params：
    /// - `zoom`（`f32`）：目标缩放 / target zoom
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(self.bounds.min, self.bounds.max);
    }

    /// 以锚点应用缩放倍率。 / Apply a zoom factor anchored at a point.
    ///
    /// Params：
    /// - `factor`（`f32`）：倍率 / factor
    /// - `anchor_x`（`f32`）：锚点视口 x / anchor viewport x
    /// - `anchor_y`（`f32`）：锚点视口 y / anchor viewport y
    pub fn zoom_by(&mut self, factor: f32, anchor_x: f32, anchor_y: f32) {
        let (zoom, pan_x, pan_y) = zoom_at_point(
            self.zoom,
            self.pan_x,
            self.pan_y,
            anchor_x,
            anchor_y,
            factor,
            self.bounds,
        );
        self.zoom = zoom;
        self.pan_x = pan_x;
        self.pan_y = pan_y;
    }

    /// 叠加平移增量。 / Add a pan delta.
    ///
    /// Params：
    /// - `dx`（`f32`）：水平增量 / horizontal delta
    /// - `dy`（`f32`）：垂直增量 / vertical delta
    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        self.pan_x += dx;
        self.pan_y += dy;
    }

    /// 重置为给定缩放与零平移（如切换适配模式后居中）。
    /// Reset to a given zoom with zero pan (e.g. recentering after a
    /// fit-mode switch).
    ///
    /// Params：
    /// - `zoom`（`f32`）：新缩放 / new zoom
    pub fn reset(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(self.bounds.min, self.bounds.max);
        self.pan_x = 0.0;
        self.pan_y = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::{FitMode, ViewerBehavior, ZoomBounds, fit_zoom, zoom_at_point};

    /// 适配模式的方向选择。 / Fit-mode axis selection.
    #[test]
    fn fit_modes_pick_axes() {
        // 内容 100x50，视口 200x200：contain 受宽度限 = 2，cover 受高度限 = 4。
        assert!((fit_zoom(100.0, 50.0, 200.0, 200.0, FitMode::Contain) - 2.0).abs() < 1e-6);
        assert!((fit_zoom(100.0, 50.0, 200.0, 200.0, FitMode::Cover) - 4.0).abs() < 1e-6);
        assert!((fit_zoom(100.0, 50.0, 200.0, 200.0, FitMode::Original) - 1.0).abs() < 1e-6);
    }

    /// 锚点缩放下锚点处内容像素不动。 / Under anchored zoom the content
    /// pixel at the anchor stays put.
    #[test]
    fn zoom_at_point_preserves_anchor() {
        let bounds = ZoomBounds::default();
        let (zoom, pan_x, pan_y) = (2.0, 10.0, 20.0);
        let (anchor_x, anchor_y) = (110.0, 120.0);
        // 锚点处内容像素 / content pixel at the anchor
        let cx = (anchor_x - pan_x) / zoom;
        let cy = (anchor_y - pan_y) / zoom;
        let (z2, px2, py2) = zoom_at_point(zoom, pan_x, pan_y, anchor_x, anchor_y, 1.5, bounds);
        let cx2 = (anchor_x - px2) / z2;
        let cy2 = (anchor_y - py2) / z2;
        assert!((cx - cx2).abs() < 1e-4, "content x drifted: {cx} vs {cx2}");
        assert!((cy - cy2).abs() < 1e-4, "content y drifted: {cy} vs {cy2}");
    }

    /// 缩放边界钳制。 / Zoom bounds clamp.
    #[test]
    fn zoom_clamped_to_bounds() {
        let mut viewer = ViewerBehavior::default();
        viewer.zoom_by(1000.0, 0.0, 0.0);
        assert!(viewer.zoom() <= 32.0);
        viewer.zoom_by(0.000001, 0.0, 0.0);
        assert!(viewer.zoom() >= 0.02);
    }

    /// 平移累加与重置。 / Pan accumulation and reset.
    #[test]
    fn pan_and_reset() {
        let mut viewer = ViewerBehavior::default();
        viewer.pan_by(5.0, -3.0);
        viewer.pan_by(5.0, 3.0);
        assert_eq!(viewer.pan(), (10.0, 0.0));
        viewer.reset(2.0);
        assert_eq!(viewer.pan(), (0.0, 0.0));
        assert!((viewer.zoom() - 2.0).abs() < 1e-6);
    }
}
