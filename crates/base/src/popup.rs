//! 弹层空间协调 / Popover spatial coordination
//!
//! 从 ui-kit `primitives/popup.rs` 移植：四象限翻转、视口钳制、
//! 层级与状态生命周期。组件层只消费 `PopupLayout` 结果做渲染。
//! Ported from ui-kit `primitives/popup.rs`: quadrant flipping, viewport
//! clamping, z-ordering and state lifecycle. The component layer only
//! consumes `PopupLayout` results for rendering.

use gpui::{Bounds, Pixels, Point, Size, point, px};

/// 首选锚定方位。 / Preferred anchor placement.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum PopupPlacement {
    /// 触发器下方 / below the trigger
    Bottom,
    /// 触发器上方 / above the trigger
    Top,
    /// 触发器左侧 / left of the trigger
    Left,
    /// 触发器右侧 / right of the trigger
    #[default]
    Right,
}

/// 翻转后的实际落位结果。 / The resolved placement after flipping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PopupLayout {
    /// 弹层左上角在窗口中的位置 / the popup's top-left in window space
    pub origin: Point<Pixels>,
    /// 实际落位（可能与首选相反） / final placement (may be flipped from preferred)
    pub placement: PopupPlacement,
}

/// 估算弹层落位：首选方位放不下时翻转，再钳制进视口。
/// Estimate popup placement: flip when the preferred side does not fit,
/// then clamp into the viewport.
///
/// Params：
/// - `trigger`（`Bounds<Pixels>`）：触发器在窗口中的包围盒 / trigger bounds in window space
/// - `popup_size`（`Size<Pixels>`）：弹层期望尺寸 / desired popup size
/// - `viewport`（`Size<Pixels>`）：窗口可视区尺寸 / window viewport size
/// - `preferred`（`PopupPlacement`）：首选方位 / preferred placement
/// - `gap`（`Pixels`）：触发器与弹层间隙 / gap between trigger and popup
#[must_use]
pub fn layout_popup(
    trigger: Bounds<Pixels>,
    popup_size: Size<Pixels>,
    viewport: Size<Pixels>,
    preferred: PopupPlacement,
    gap: Pixels,
) -> PopupLayout {
    // 各方位所需的净空。 / Clearance required on each side.
    let fits_right = trigger.right() + gap + popup_size.width <= viewport.width;
    let fits_left = trigger.left() - gap - popup_size.width >= px(0.0);
    let fits_below = trigger.bottom() + gap + popup_size.height <= viewport.height;
    let fits_above = trigger.top() - gap - popup_size.height >= px(0.0);

    // 翻转规则：首选方向溢出时尝试对侧；两侧都放不下则保留首选，
    // 交给后续钳制兜底。 / Flip rule: try the opposite side when the
    // preferred one overflows; when neither fits, keep the preferred side
    // and let clamping do its best.
    let placement = match preferred {
        PopupPlacement::Right if !fits_right && fits_left => PopupPlacement::Left,
        PopupPlacement::Left if !fits_left && fits_right => PopupPlacement::Right,
        PopupPlacement::Bottom if !fits_below && fits_above => PopupPlacement::Top,
        PopupPlacement::Top if !fits_above && fits_below => PopupPlacement::Bottom,
        other => other,
    };

    let raw_origin = match placement {
        PopupPlacement::Right => point(trigger.right() + gap, trigger.top()),
        PopupPlacement::Left => point(trigger.left() - gap - popup_size.width, trigger.top()),
        PopupPlacement::Bottom => point(trigger.left(), trigger.bottom() + gap),
        PopupPlacement::Top => point(trigger.left(), trigger.top() - gap - popup_size.height),
    };

    // 钳制进视口，保留最小边距。 / Clamp into the viewport with a minimal margin.
    let margin = px(4.0);
    let max_x = (viewport.width - popup_size.width - margin).max(margin);
    let max_y = (viewport.height - popup_size.height - margin).max(margin);
    let origin = point(
        raw_origin.x.clamp(margin, max_x),
        raw_origin.y.clamp(margin, max_y),
    );

    PopupLayout { origin, placement }
}

/// 弹层层级计数：同一窗口内后开的弹层必须盖住先开的。
/// Popover z-ordering counter: later popups must cover earlier ones in the
/// same window.
#[derive(Clone, Copy, Debug, Default)]
pub struct PopupLayerCounter {
    /// 已分配的层数 / number of layers allocated so far
    next: u32,
}

impl PopupLayerCounter {
    /// 取下一个层级号（从 1 起）。 / Take the next layer number (starting at 1).
    pub fn next_layer(&mut self) -> u32 {
        self.next += 1;
        self.next
    }
}

#[cfg(test)]
mod tests {
    use super::{PopupPlacement, layout_popup};
    use gpui::{Bounds, point, px, size};

    /// 右侧空间充足时不翻转。 / No flip when the right side has room.
    #[test]
    fn right_when_roomy() {
        let layout = layout_popup(
            Bounds::new(point(px(10.0), px(10.0)), size(px(40.0), px(20.0))),
            size(px(100.0), px(80.0)),
            size(px(800.0), px(600.0)),
            PopupPlacement::Right,
            px(4.0),
        );
        assert_eq!(layout.placement, PopupPlacement::Right);
        assert_eq!(layout.origin.x, px(54.0));
    }

    /// 右侧溢出且左侧能放下时翻转到左。 / Flip left when right overflows
    /// and left fits.
    #[test]
    fn flips_left_at_right_edge() {
        let layout = layout_popup(
            Bounds::new(point(px(760.0), px(10.0)), size(px(30.0), px(20.0))),
            size(px(100.0), px(80.0)),
            size(px(800.0), px(600.0)),
            PopupPlacement::Right,
            px(4.0),
        );
        assert_eq!(layout.placement, PopupPlacement::Left);
        assert_eq!(layout.origin.x, px(656.0));
    }

    /// 两侧都塞不下时钳制在视口内。 / Clamp inside the viewport when
    /// neither side fits.
    #[test]
    fn clamps_into_viewport() {
        let layout = layout_popup(
            Bounds::new(point(px(10.0), px(10.0)), size(px(40.0), px(20.0))),
            size(px(790.0), px(80.0)),
            size(px(800.0), px(600.0)),
            PopupPlacement::Right,
            px(4.0),
        );
        assert!(layout.origin.x + px(790.0) <= px(800.0) - px(4.0) + px(0.01));
    }
}
