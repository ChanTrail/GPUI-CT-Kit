//! 分割容器呈现与拖拽 / Split-container presentation and dragging
//!
//! [`Split`] 是受控组件：父级持有比例，本组件在拖拽中连续回调新比例。
//! 这种契约避免组件与宿主各持一份比例而产生漂移；比例数学在
//! `types.rs` 中独立测试。
//!
//! [`Split`] is controlled: the parent owns the ratio while this component
//! emits continuous ratios during dragging. That contract prevents drift
//! between component-owned and host-owned copies; ratio math is tested
//! independently in `types.rs`.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, MouseButton, RenderOnce, StyleRefinement,
    Styled, Window, div, px,
};

use crate::theme::ActiveTheme;
use crate::theme::tokens;

use gpui_ct_kit_base::state::{
    RatioConstraints, SplitDirection, clamp_ratio_for_length, ratio_from_pointer, splitter_visible,
};

/// 默认分割条厚度（基准像素）。 / Default splitter thickness in base pixels.
pub const DEFAULT_SPLITTER_SIZE: f32 = 4.0;
/// 分割条命中扩展（单侧，基准像素）。 / Splitter hit slop per side in base pixels.
pub const SPLITTER_HIT_SLOP: f32 = 8.0;

/// 分割比例变化回调。 / Split-ratio change callback.
pub type SplitRatioCallback = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// 窗口级 keyed 拖拽会话：只携带"是否正在拖拽"一个标志，属瞬态手势
/// 状态而非业务状态，因此不独立成实体类型之外的生命周期。
/// Window-level keyed drag session: carries a single "dragging" flag —
/// transient gesture state rather than business state, hence no extra
/// lifecycle beyond the keyed entity.
struct SplitDragState {
    /// 是否正在拖拽。 / Whether dragging.
    dragging: bool,
}

/// 受控二分割容器。 / Controlled two-pane split container.
///
/// 用法 / Usage：
/// ```ignore
/// Split::horizontal("main-split", self.ratio, left_pane, right_pane)
///     .min_pane_pixels(240.0, 320.0)
///     .on_change(cx.listener(|this, ratio, _window, cx| {
///         this.ratio = ratio;
///         cx.notify();
///     }))
/// ```
#[derive(IntoElement)]
pub struct Split {
    /// 根元素 id。 / Root element id.
    id: ElementId,
    /// 分割方向。 / Split direction.
    direction: SplitDirection,
    /// 第一面板比例（0..1）。 / First-pane ratio in 0..1.
    ratio: f32,
    /// 第一面板内容。 / First-pane content.
    first: AnyElement,
    /// 第二面板内容。 / Second-pane content.
    second: AnyElement,
    /// 最小比例约束。 / Minimum ratio constraint.
    min_ratio: f32,
    /// 最大比例约束。 / Maximum ratio constraint.
    max_ratio: f32,
    /// 第一面板最小像素。 / Minimum first-pane pixels.
    min_first_px: f32,
    /// 第二面板最小像素。 / Minimum second-pane pixels.
    min_second_px: f32,
    /// 分割条厚度（基准像素）。 / Splitter thickness in base pixels.
    splitter_size: f32,
    /// 是否允许拖拽。 / Whether dragging is enabled.
    enabled: bool,
    /// 比例回调。 / Ratio callback.
    on_change: Option<SplitRatioCallback>,
    /// 外部样式增量。 / External style refinement.
    style: StyleRefinement,
}

impl Split {
    /// 创建受控分割容器。 / Create a controlled split container.
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：稳定唯一的根元素 id / stable unique root element id
    /// - `direction`（`SplitDirection`）：分割方向 / split direction
    /// - `ratio`（`f32`）：第一面板当前比例 / current first-pane ratio
    /// - `first`（`impl IntoElement`）：第一面板内容 / first-pane content
    /// - `second`（`impl IntoElement`）：第二面板内容 / second-pane content
    pub fn new(
        id: impl Into<ElementId>,
        direction: SplitDirection,
        ratio: f32,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            direction,
            ratio,
            first: first.into_any_element(),
            second: second.into_any_element(),
            min_ratio: 0.05,
            max_ratio: 0.95,
            min_first_px: 0.0,
            min_second_px: 0.0,
            splitter_size: DEFAULT_SPLITTER_SIZE,
            enabled: true,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// 创建左右分割容器。 / Create a horizontal left/right split.
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：根元素 id / root element id
    /// - `ratio`（`f32`）：左面板比例 / left-pane ratio
    /// - `left`（`impl IntoElement`）：左面板 / left pane
    /// - `right`（`impl IntoElement`）：右面板 / right pane
    pub fn horizontal(
        id: impl Into<ElementId>,
        ratio: f32,
        left: impl IntoElement,
        right: impl IntoElement,
    ) -> Self {
        Self::new(id, SplitDirection::Horizontal, ratio, left, right)
    }

    /// 创建上下分割容器。 / Create a vertical top/bottom split.
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：根元素 id / root element id
    /// - `ratio`（`f32`）：上面板比例 / top-pane ratio
    /// - `top`（`impl IntoElement`）：上面板 / top pane
    /// - `bottom`（`impl IntoElement`）：下面板 / bottom pane
    pub fn vertical(
        id: impl Into<ElementId>,
        ratio: f32,
        top: impl IntoElement,
        bottom: impl IntoElement,
    ) -> Self {
        Self::new(id, SplitDirection::Vertical, ratio, top, bottom)
    }

    /// 设置比例约束。非法或反向输入会在数学层归一化。
    /// Set ratio constraints. Invalid or inverted inputs are normalized in
    /// the math layer.
    ///
    /// Params：
    /// - `min`（`f32`）：第一面板最小比例 / minimum first-pane ratio
    /// - `max`（`f32`）：第一面板最大比例 / maximum first-pane ratio
    pub fn ratio_limits(mut self, min: f32, max: f32) -> Self {
        self.min_ratio = min;
        self.max_ratio = max;
        self
    }

    /// 设置两个面板的最小像素约束。 / Set both panes' minimum pixel constraints.
    ///
    /// Params：
    /// - `first`（`f32`）：第一面板最小像素 / minimum first-pane pixels
    /// - `second`（`f32`）：第二面板最小像素 / minimum second-pane pixels
    pub fn min_pane_pixels(mut self, first: f32, second: f32) -> Self {
        self.min_first_px = first.max(0.0);
        self.min_second_px = second.max(0.0);
        self
    }

    /// 设置分割条厚度（基准像素）。 / Set splitter thickness in base pixels.
    ///
    /// Params：
    /// - `size`（`f32`）：厚度 / thickness
    pub fn splitter_size(mut self, size: f32) -> Self {
        self.splitter_size = size.clamp(1.0, 24.0);
        self
    }

    /// 设置是否允许拖拽；禁用时正常比例下的布局与分割线仍保留，但完全
    /// 折叠到 0/1 端点时分割线仍会按布局规则消失。 / Set whether dragging
    /// is enabled; normal-ratio layout and the divider remain when disabled,
    /// while the splitter still disappears at fully collapsed 0/1 endpoints.
    ///
    /// Params：
    /// - `enabled`（`bool`）：是否启用 / whether enabled
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 注册连续比例变化回调。 / Register the continuous ratio-change callback.
    ///
    /// Params：
    /// - `callback`（`impl Fn(f32, &mut Window, &mut App) + 'static`）：比例回调 / ratio callback
    pub fn on_change(mut self, callback: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    /// 当前约束集合。 / Current constraint set.
    fn constraints(&self) -> RatioConstraints {
        RatioConstraints {
            min_ratio: self.min_ratio,
            max_ratio: self.max_ratio,
            min_first_px: self.min_first_px,
            min_second_px: self.min_second_px,
        }
    }
}

impl Styled for Split {
    /// 暴露样式覆盖存储（`.w()` 等链式覆盖由此写入）。
    /// Expose the style-override store (`.w()` etc. write here).
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Split {
    /// Params：
    /// - `window`（`&mut Window`）：窗口上下文（keyed 状态与 rem 缩放需要） / window context (keyed state and rem scaling)
    /// - `cx`（`&mut App`）：应用上下文（读取主题需要） / app context (theme access)
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let horizontal = self.direction.is_horizontal();
        let splitter_size = tokens::ui_rem(self.splitter_size);
        let rem_size = window.rem_size();
        // 最小像素约束是组件令牌意义上的基准逻辑像素；拖拽数学使用实际
        // 布局像素，必须按当前 rem 缩放换算。比例约束本身无量纲不换算。
        // Minimum pixel constraints are base logical pixels in component-token
        // terms; drag math uses actual layout pixels and therefore must scale
        // them by the current rem size. Dimensionless ratio constraints are not scaled.
        let mut constraints = self.constraints();
        constraints.min_first_px = tokens::ui_rem(constraints.min_first_px)
            .to_pixels(rem_size)
            .as_f32();
        constraints.min_second_px = tokens::ui_rem(constraints.min_second_px)
            .to_pixels(rem_size)
            .as_f32();
        let ratio = clamp_ratio_for_length(self.ratio, f32::MAX, constraints);
        // 折叠端点不渲染分割条：隐藏条既不可见也不占位，避免因 4px 残留
        // 让已隐藏面板看起来仍有边框/浅色细线。 / Collapsed endpoints do not
        // render the splitter: it is neither visible nor layout-occupying,
        // avoiding a 4px residual border/light line beside a hidden pane.
        let show_splitter = splitter_visible(ratio);
        let splitter_len_px = if show_splitter {
            splitter_size.to_pixels(rem_size).as_f32()
        } else {
            0.0
        };
        let splitter_hit_px = tokens::ui_rem(self.splitter_size + SPLITTER_HIT_SLOP * 2.0)
            .to_pixels(rem_size)
            .as_f32();
        let drag: Entity<SplitDragState> =
            window.use_keyed_state((self.id.clone(), "drag-state"), cx, |_window, _cx| {
                SplitDragState { dragging: false }
            });
        let dragging = drag.read(cx).dragging;
        let border = cx.theme().border;
        let accent = cx.theme().accent;
        let muted = cx.theme().muted;

        let mut first_pane = div().min_w_0().min_h_0().flex_basis(px(0.0));
        let mut second_pane = div().min_w_0().min_h_0().flex_basis(px(0.0));
        if horizontal {
            first_pane = first_pane.h_full().overflow_hidden();
            second_pane = second_pane.h_full().overflow_hidden();
        } else {
            first_pane = first_pane.w_full().overflow_hidden();
            second_pane = second_pane.w_full().overflow_hidden();
        }
        // 允许精确的 0/1 比例：受控调用方折叠某个面板时，flex 因子必须
        // 真正归零，否则隐藏面板仍会残留约 0.1% 的宽度/高度。
        // Permit exact 0/1 ratios: when a controlled caller collapses a pane,
        // its flex factor must truly reach zero; otherwise the hidden pane
        // still leaks about 0.1% width/height.
        first_pane = first_pane.flex_grow(ratio).child(self.first);
        second_pane = second_pane.flex_grow(1.0 - ratio).child(self.second);

        let mut handle = div().flex_none().bg(border);
        if horizontal {
            handle = handle.w(splitter_size).h_full().cursor_col_resize();
        } else {
            handle = handle.h(splitter_size).w_full().cursor_row_resize();
        }
        if self.enabled {
            handle = handle.hover(move |style| style.bg(muted));
        }
        if dragging {
            handle = handle.bg(accent);
        }

        let mut container = div()
            .id(self.id.clone())
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .when(!horizontal, |element| element.flex_col())
            .child(first_pane);
        if show_splitter {
            container = container.child(handle);
        }
        container = container.child(second_pane);

        if self.enabled && show_splitter {
            let down_state = drag.clone();
            let move_state = drag.clone();
            let up_state = drag.clone();
            let callback = self.on_change.clone();
            // 命中数学必须使用本次渲染的实际缩放像素，而不是 rem 值本身。
            // Hit math must use the actual scaled pixels of this render, not
            // the rem values themselves.
            let splitter_hit = splitter_hit_px;
            let splitter_len = splitter_len_px;
            container = container
                .on_mouse_down_all(move |event, phase, hitbox, window, cx| {
                    if !phase.bubble() || event.button != MouseButton::Left {
                        return;
                    }
                    let (origin, len, pointer) =
                        axis_geometry(hitbox.bounds, event.position, horizontal);
                    let content_len = (len - splitter_len).max(1.0);
                    let center = origin + content_len * ratio + splitter_len * 0.5;
                    // 分割线视觉很窄；在组件局部坐标内扩大命中，同时不拦截
                    // 两个面板深处的正常点击。 / The visual divider is narrow;
                    // expand its hit area in local coordinates without
                    // intercepting normal clicks deep inside either pane.
                    if (pointer - center).abs() > splitter_hit * 0.5 {
                        return;
                    }
                    down_state.update(cx, |state, _cx| state.dragging = true);
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_mouse_move_all(move |event, phase, hitbox, window, cx| {
                    if !phase.bubble() || !move_state.read(cx).dragging {
                        return;
                    }
                    if event.pressed_button != Some(MouseButton::Left) {
                        move_state.update(cx, |state, _cx| state.dragging = false);
                        return;
                    }
                    let (origin, len, pointer) =
                        axis_geometry(hitbox.bounds, event.position, horizontal);
                    let content_len = (len - splitter_len).max(1.0);
                    let next =
                        ratio_from_pointer(pointer, origin, content_len, splitter_len, constraints);
                    if let Some(callback) = callback.as_ref() {
                        callback(next, window, cx);
                    }
                })
                .on_mouse_up_all(move |event, phase, _hitbox, _window, cx| {
                    if phase.bubble()
                        && event.button == MouseButton::Left
                        && up_state.read(cx).dragging
                    {
                        up_state.update(cx, |state, cx| {
                            state.dragging = false;
                            cx.notify();
                        });
                    }
                });
        }

        container.refine_style(&self.style)
    }
}

/// 提取主轴几何。 / Extract main-axis geometry.
///
/// Params：
/// - `bounds`（`gpui::Bounds<gpui::Pixels>`）：容器命中边界 / container hit bounds
/// - `position`（`gpui::Point<gpui::Pixels>`）：指针位置 / pointer position
/// - `horizontal`（`bool`）：是否左右分割 / whether this is a horizontal split
fn axis_geometry(
    bounds: gpui::Bounds<gpui::Pixels>,
    position: gpui::Point<gpui::Pixels>,
    horizontal: bool,
) -> (f32, f32, f32) {
    if horizontal {
        (
            bounds.origin.x.as_f32(),
            bounds.size.width.as_f32(),
            position.x.as_f32(),
        )
    } else {
        (
            bounds.origin.y.as_f32(),
            bounds.size.height.as_f32(),
            position.y.as_f32(),
        )
    }
}
