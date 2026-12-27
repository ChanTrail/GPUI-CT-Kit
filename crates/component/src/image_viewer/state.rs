//! 图片查看器状态实体与事件。
//!
//! Image viewer state entity and events.
//!
//! [`ImageViewerState`] 自持图片纹理、缩放/平移变换、拖拽状态机与百
//! 分比编辑会话；视口几何只经纯函数（`pan.rs`/`zoom.rs`）计算，本实
//! 体不承载几何实现。图像坐标点击经
//! [`ImageViewerEvent::ImageClicked`] 外发——调用方用 `cx.subscribe`
//! 接跳转类联动；缩放百分比变化经 [`ImageViewerEvent::ZoomChanged`]
//! 外发。 / [`ImageViewerState`] self-holds the image texture, the
//! zoom/pan transform, the drag state machine and the percent-editing
//! session; viewport geometry is computed only through the pure functions
//! (`pan.rs`/`zoom.rs`) — this entity carries no geometry implementation.
//! Image-coordinate clicks emit [`ImageViewerEvent::ImageClicked`] —
//! callers wire jump-style linkage through `cx.subscribe`; zoom-percentage
//! changes emit [`ImageViewerEvent::ZoomChanged`].

use std::sync::Arc;

use gpui::{
    AppContext as _, Bounds, Context, Entity, EventEmitter, Focusable as _, Pixels, RenderImage,
    SharedString, Subscription, Window,
};

use super::pan::{
    ViewportMetrics, anchored_zoom_translate, clamp_anchor_to_image, clamp_translate,
    viewport_metrics,
};
use super::zoom::{
    self, IMAGE_MAX_ZOOM_PERCENT, IMAGE_MIN_ZOOM_PERCENT, parse_zoom_percent_input,
    transform_scale_for_zoom_percent,
};
use crate::input::{InputEvent, InputState};

/// 点击与拖拽的位移判别阈值（屏幕像素）：按下-抬起位移小于该值视为
/// 点击，达到或超过则进入拖拽平移。 / displacement threshold separating
/// clicks from drags in screen pixels: a press-release displacement below
/// this counts as a click, at or beyond it becomes a pan drag.
pub(crate) const CLICK_DRAG_THRESHOLD_PX: f32 = 5.0;

/// 图片查看器事件。 / Image viewer event.
#[derive(Debug, Clone, Copy)]
pub enum ImageViewerEvent {
    /// 图片内容被点击（载荷为图片自然像素坐标）。信箱/邮筒区与图片
    /// 外点击不会触发。 / image content was clicked (payload is natural
    /// image-pixel coordinates). Letterbox/pillarbox areas and clicks
    /// outside the image never trigger this.
    ImageClicked {
        /// 图片自然像素 x / natural image-pixel x
        x: f64,
        /// 图片自然像素 y / natural image-pixel y
        y: f64,
    },
    /// 缩放百分比已变化（载荷为新的整数百分比）。 / zoom percentage
    /// changed (payload is the new integer percentage).
    ZoomChanged(i32),
    /// 悬停的图片自然像素坐标已变化（`None` = 光标离开图片或视
    /// 口）。调用方借此反演格子/区域命中并回设高亮——查看器自身不
    /// 承担任何网格语义。 / the hovered natural image-pixel coordinate
    /// changed (`None` = the cursor left the image or viewport). Callers
    /// invert cell/region hits from this and set the highlight back — the
    /// viewer itself carries no grid semantics.
    HoverChanged {
        /// 悬停坐标（图片自然像素）/ hover position in natural image pixels
        pos: Option<(f64, f64)>,
    },
}

/// 按下-拖拽状态机快照。 / press-drag state machine snapshot.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PressState {
    /// 按下位置（窗口坐标）/ press position in window coordinates
    pub press_x: f32,
    /// 按下位置 y / press position y
    pub press_y: f32,
    /// 按下时的平移量 x / translation x at press time
    pub translate_x: f64,
    /// 按下时的平移量 y / translation y at press time
    pub translate_y: f64,
    /// 是否已越过阈值进入拖拽 / whether the threshold was crossed into dragging
    pub dragging: bool,
}

/// 图片查看器状态实体。 / Image viewer state entity.
pub struct ImageViewerState {
    /// 当前图片纹理（未设置为 `None`——视口显示占位）/ current image
    /// texture (`None` when unset — the viewport shows a placeholder)
    pub(crate) image: Option<Arc<RenderImage>>,
    /// 图片自然尺寸（逻辑像素——设备像素已按设置时的窗口缩放因子换
    /// 算，与 gpui `img` 元素的 natural-size 口径一致）/ image natural
    /// size in logical pixels (device pixels converted with the window
    /// scale factor captured at setting time — matching gpui's `img`
    /// element natural-size convention)
    pub(crate) natural_size: Option<(f64, f64)>,
    /// 叠加在适配布局上的变换缩放（1 = 适应视口）/ transform scale
    /// applied on top of the viewport-fitted layout (1 = fit)
    pub(crate) scale: f64,
    /// 图片中心相对视口中心的平移量（屏幕像素）/ the image center's
    /// translation offset from the viewport center in screen pixels
    pub(crate) translate: (f64, f64),
    /// 视口实测边界（窗口坐标，canvas 探针写回）/ measured viewport
    /// bounds in window coordinates, written back by the canvas probe
    pub(crate) viewport_bounds: Option<Bounds<Pixels>>,
    /// 按下-拖拽状态机（`None` = 空闲）/ press-drag state machine
    /// (`None` = idle)
    pub(crate) press: Option<PressState>,
    /// 是否处于百分比内联编辑会话 / whether the inline percent-editing
    /// session is active
    pub(crate) editing_percent: bool,
    /// 百分比编辑输入框实体 / percent-editing input entity
    pub(crate) percent_input: Entity<InputState>,
    /// 滑块拖拽中 / slider drag active
    pub(crate) slider_dragging: bool,
    /// 滑块轨道实测边界 / measured slider-track bounds
    pub(crate) slider_bounds: Option<Bounds<Pixels>>,
    /// 悬停高亮矩形（图片自然像素坐标 x/y/w/h；`None` = 无高亮）
    /// ——宿主经 hover 事件反演命中后回设，渲染端只做与图片相同的
    /// 平移缩放变换，不理解矩形语义 / hover highlight rectangle in
    /// natural image-pixel coordinates x/y/w/h (`None` = no highlight) —
    /// the host sets it back after inverting hits from hover events; the
    /// renderer only applies the same pan/zoom transform as the image
    /// and understands nothing about the rectangle's meaning
    pub(crate) highlight_rect: Option<(f64, f64, f64, f64)>,
    /// 最近一次外发的悬停坐标（去重防抖——逐像素移动不该每次重发）
    /// / last emitted hover position (deduplication — per-pixel movement
    /// should not re-emit every time)
    pub(crate) last_hover_emit: Option<(f64, f64)>,
    /// 无图占位文本 / empty-state placeholder text
    pub(crate) placeholder: SharedString,
    /// 百分比输入实体订阅（保持存活）/ percent-input entity
    /// subscription (kept alive)
    #[allow(dead_code)]
    input_subscription: Subscription,
}

impl EventEmitter<ImageViewerEvent> for ImageViewerState {}

impl ImageViewerState {
    /// 构造状态实体。
    ///
    /// Construct the state entity.
    ///
    /// Params：
    /// - `placeholder`（`impl Into<SharedString>`）：无图占位文本 /
    ///   empty-state placeholder text
    /// - `window`（`&mut Window`）：窗口句柄（百分比输入实体构造所需）/
    ///   window handle (needed to construct the percent input entity)
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn new(
        placeholder: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let percent_input = cx.new(|cx| InputState::new(window, cx).placeholder("100"));
        // 提交（回车）与失焦都尝试结算编辑会话；解析失败的输入不产生
        // 变换，只关闭会话——百分比编辑是轻量即时操作，不存在需要保
        // 留的"无效草稿"状态。 / both commit (Enter) and blur attempt to
        // settle the editing session; input that fails to parse causes no
        // transform and merely closes the session — percent editing is a
        // lightweight immediate operation with no "invalid draft" state
        // worth preserving.
        let input_subscription = cx.subscribe(
            &percent_input,
            |this, input, event: &InputEvent, cx| match event {
                InputEvent::PressEnter | InputEvent::Blur => {
                    if !this.editing_percent {
                        return;
                    }
                    let text = input.read(cx).value(cx);
                    this.editing_percent = false;
                    if let Some(percent) = parse_zoom_percent_input(&text) {
                        this.set_zoom_percent(percent, cx);
                    }
                    cx.notify();
                }
                InputEvent::Change | InputEvent::Focus => {}
            },
        );
        Self {
            image: None,
            natural_size: None,
            scale: 1.0,
            translate: (0.0, 0.0),
            viewport_bounds: None,
            press: None,
            editing_percent: false,
            percent_input,
            slider_dragging: false,
            slider_bounds: None,
            highlight_rect: None,
            last_hover_emit: None,
            placeholder: placeholder.into(),
            input_subscription,
        }
    }

    /// 设置图片并重置换算与平移。
    ///
    /// Set the image and reset the transform.
    ///
    /// 换图即回到适配态——参考实现在图片加载完成时无条件重置变换，
    /// 防止上一张图的大倍率平移把新图推出视口。 / switching images
    /// returns to the fitted state — the reference implementation resets
    /// the transform unconditionally once an image finishes loading, so a
    /// previous image's large pan cannot push the new one out of the
    /// viewport.
    ///
    /// Params：
    /// - `image`（`Option<Arc<RenderImage>>`）：图片纹理 / image texture
    /// - `scale_factor`（`f32`）：窗口缩放因子（设备像素→逻辑像素换算）/
    ///   window scale factor (device-to-logical pixel conversion)
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_image(
        &mut self,
        image: Option<Arc<RenderImage>>,
        scale_factor: f32,
        cx: &mut Context<Self>,
    ) {
        self.natural_size = image.as_ref().map(|img| {
            let size = img.size(0);
            let factor = f64::from(scale_factor.max(f32::EPSILON));
            (
                f64::from(i32::from(size.width)) / factor,
                f64::from(i32::from(size.height)) / factor,
            )
        });
        self.image = image;
        self.scale = 1.0;
        self.translate = (0.0, 0.0);
        self.press = None;
        cx.notify();
    }

    /// 更新悬停坐标并按变化外发事件。
    ///
    /// Update the hover position and emit on change.
    ///
    /// 逐像素去重：坐标不变（含 None→None）不重发，避免鼠标静止时的
    /// 事件洪泛；进出图片边界的翻转必然构成变化。 / per-pixel
    /// deduplication: unchanged coordinates (including None-to-None)
    /// never re-emit, avoiding event floods while the mouse rests;
    /// crossing the image boundary always constitutes a change.
    ///
    /// Params：
    /// - `pos`（`Option<(f64, f64)>`）：图片自然像素坐标 / natural
    ///   image-pixel coordinates
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn update_hover(&mut self, pos: Option<(f64, f64)>, cx: &mut Context<Self>) {
        let same = match (self.last_hover_emit, pos) {
            (None, None) => true,
            (Some((ax, ay)), Some((bx, by))) => (ax - bx).abs() < 0.5 && (ay - by).abs() < 0.5,
            _ => false,
        };
        if same {
            return;
        }
        self.last_hover_emit = pos;
        cx.emit(ImageViewerEvent::HoverChanged { pos });
    }

    /// 设置或清除悬停高亮矩形（图片自然像素坐标）。
    ///
    /// Set or clear the hover highlight rectangle in natural image-pixel
    /// coordinates.
    ///
    /// 渲染端与图片共用同一平移缩放变换，高亮自动跟随缩放/拖拽，无
    /// 需额外同步。 / the renderer shares the image's pan/zoom transform,
    /// so the highlight follows zooming and dragging automatically with
    /// no extra synchronization.
    ///
    /// Params：
    /// - `rect`（`Option<(f64, f64, f64, f64)>`）：x/y/w/h 自然像素 /
    ///   x/y/w/h in natural pixels
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_highlight_rect(
        &mut self,
        rect: Option<(f64, f64, f64, f64)>,
        cx: &mut Context<Self>,
    ) {
        if self.highlight_rect == rect {
            return;
        }
        self.highlight_rect = rect;
        cx.notify();
    }

    /// 替换空态占位文案（消费方按缺失/解码失败等状态切换）。
    ///
    /// Replace the empty-state placeholder label (consumers switch it by
    /// missing/decode-failed states).
    ///
    /// Params：
    /// - `label`（`impl Into<SharedString>`）：新占位文案 / new
    ///   placeholder label
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_placeholder(&mut self, label: impl Into<SharedString>, cx: &mut Context<Self>) {
        let label = label.into();
        if self.placeholder == label {
            return;
        }
        self.placeholder = label;
        cx.notify();
    }

    /// 当前图片纹理。 / Current image texture.
    pub fn image(&self) -> Option<&Arc<RenderImage>> {
        self.image.as_ref()
    }

    /// 当前变换缩放。 / Current transform scale.
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// 当前平移量。 / Current translation.
    pub fn translate(&self) -> (f64, f64) {
        self.translate
    }

    /// 当前视口几何度量。 / Current viewport geometry metrics.
    pub(crate) fn metrics(&self) -> Option<ViewportMetrics> {
        let (natural_w, natural_h) = self.natural_size?;
        let bounds = self.viewport_bounds?;
        viewport_metrics(
            f64::from(f32::from(bounds.size.width)),
            f64::from(f32::from(bounds.size.height)),
            natural_w,
            natural_h,
        )
    }

    /// 当前缩放百分比（相对图片自然尺寸）。 / Current zoom percentage
    /// relative to the image's natural size.
    pub fn zoom_percent(&self) -> i32 {
        match self.metrics() {
            Some(metrics) => zoom::zoom_percent_for(metrics.fit_ratio, self.scale),
            None => (self.scale * 100.0).round() as i32,
        }
    }

    /// 重置缩放与平移到适配态。 / Reset zoom and translation to the
    /// fitted state.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn reset_transform(&mut self, cx: &mut Context<Self>) {
        if self.scale == 1.0 && self.translate == (0.0, 0.0) {
            return;
        }
        self.scale = 1.0;
        self.translate = (0.0, 0.0);
        self.emit_zoom_changed(cx);
        cx.notify();
    }

    /// 按绝对百分比设置缩放，以视口中心为锚点。
    ///
    /// Set an absolute zoom percentage, anchored at the viewport center.
    ///
    /// 滑块/输入/按钮不像滚轮那样拥有有意义的图内光标锚点，以视口中
    /// 心缩放最符合用户预期。 / unlike the wheel, the slider/input/buttons
    /// have no meaningful in-image cursor anchor, so center anchoring best
    /// matches user expectations.
    ///
    /// Params：
    /// - `zoom_percent`（`i32`）：目标缩放百分比 / target zoom percentage
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn set_zoom_percent(&mut self, zoom_percent: i32, cx: &mut Context<Self>) {
        let Some(metrics) = self.metrics() else {
            return;
        };
        let next_percent = zoom_percent.clamp(IMAGE_MIN_ZOOM_PERCENT, IMAGE_MAX_ZOOM_PERCENT);
        let next_scale = transform_scale_for_zoom_percent(next_percent, metrics.fit_ratio);
        if next_scale == self.scale {
            return;
        }
        let (tx, ty) = anchored_zoom_translate(
            metrics.center_x(),
            metrics.center_y(),
            self.translate.0,
            self.translate.1,
            self.scale,
            next_scale,
            &metrics,
        );
        self.scale = next_scale;
        self.translate = (tx, ty);
        self.emit_zoom_changed(cx);
        cx.notify();
    }

    /// 滚轮缩放：整数百分点步进、光标锚定。
    ///
    /// Wheel zoom: integer percentage-point steps anchored at the cursor.
    ///
    /// Params：
    /// - `cursor_x`/`cursor_y`（`f64`）：视口本地光标坐标 / viewport-local
    ///   cursor position
    /// - `direction`（`i32`）：正放大负缩小 / positive zooms in, negative out
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub(crate) fn apply_wheel_zoom(
        &mut self,
        cursor_x: f64,
        cursor_y: f64,
        direction: i32,
        cx: &mut Context<Self>,
    ) {
        let Some(metrics) = self.metrics() else {
            return;
        };
        let current_percent = zoom::zoom_percent_for(metrics.fit_ratio, self.scale);
        let next_percent = zoom::stepped_zoom_percent(current_percent, direction);
        if next_percent == current_percent {
            return;
        }
        let next_scale = transform_scale_for_zoom_percent(next_percent, metrics.fit_ratio);
        if next_scale == self.scale {
            return;
        }
        let (anchor_x, anchor_y) = clamp_anchor_to_image(
            cursor_x,
            cursor_y,
            self.translate.0,
            self.translate.1,
            self.scale,
            &metrics,
        );
        let (tx, ty) = anchored_zoom_translate(
            anchor_x,
            anchor_y,
            self.translate.0,
            self.translate.1,
            self.scale,
            next_scale,
            &metrics,
        );
        self.scale = next_scale;
        self.translate = (tx, ty);
        self.emit_zoom_changed(cx);
        cx.notify();
    }

    /// 拖拽平移更新。 / Drag-pan update.
    ///
    /// Params：
    /// - `delta_x`/`delta_y`（`f64`）：相对按下点的位移 / displacement
    ///   from the press point
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub(crate) fn apply_pan_delta(&mut self, delta_x: f64, delta_y: f64, cx: &mut Context<Self>) {
        let Some(press) = self.press else {
            return;
        };
        let Some(metrics) = self.metrics() else {
            return;
        };
        let (tx, ty) = clamp_translate(
            press.translate_x + delta_x,
            press.translate_y + delta_y,
            self.scale,
            &metrics,
        );
        if (tx, ty) != self.translate {
            self.translate = (tx, ty);
            cx.notify();
        }
    }

    /// 开始百分比内联编辑会话：以当前百分比预填输入框并聚焦。
    ///
    /// Begin the inline percent-editing session: prefill the input with
    /// the current percentage and focus it.
    ///
    /// Params：
    /// - `window`（`&mut Window`）：窗口句柄（编程聚焦所需）/ window
    ///   handle (needed for programmatic focus)
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub(crate) fn begin_percent_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.image.is_none() {
            return;
        }
        let seed = self.zoom_percent().to_string();
        self.editing_percent = true;
        self.percent_input.update(cx, |input, cx| {
            input.set_value(seed, cx);
        });
        let focus_handle = self.percent_input.read(cx).focus_handle(cx);
        focus_handle.focus(window, cx);
        cx.notify();
    }

    /// 缩放变化事件外发。 / Emit the zoom-changed event.
    fn emit_zoom_changed(&self, cx: &mut Context<Self>) {
        cx.emit(ImageViewerEvent::ZoomChanged(self.zoom_percent()));
    }
}

/// 把窗口坐标换算为视口本地坐标。 / Convert window coordinates into
/// viewport-local coordinates.
///
/// Params：
/// - `position_x`/`position_y`（`f32`）：窗口坐标 / window coordinates
/// - `bounds`（`&Bounds<Pixels>`）：视口实测边界 / measured viewport bounds
///
/// 返回 / Returns：视口本地坐标 / viewport-local coordinates
pub(crate) fn window_point_to_viewport(
    position_x: f32,
    position_y: f32,
    bounds: &Bounds<Pixels>,
) -> (f64, f64) {
    (
        f64::from(position_x - f32::from(bounds.origin.x)),
        f64::from(position_y - f32::from(bounds.origin.y)),
    )
}
