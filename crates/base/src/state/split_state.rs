//! 分割容器行为状态机 / Split-container behavior state machine
//!
//! 自 ui-kit `layout/split/types.rs` 提炼并公开化：比例数学、约束归一化、
//! 拖拽位置换算与分割条可见性，全部为不依赖 GPUI 元素树的纯逻辑。
//! Distilled and publicized from ui-kit `layout/split/types.rs`: ratio
//! math, constraint normalization, drag-position conversion and splitter
//! visibility — pure logic independent of the GPUI element tree.

/// 分割方向。 / Split direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitDirection {
    /// 左右排列（拖动竖直分割条）。 / Left/right panes (dragging a vertical splitter).
    #[default]
    Horizontal,
    /// 上下排列（拖动水平分割条）。 / Top/bottom panes (dragging a horizontal splitter).
    Vertical,
}

impl SplitDirection {
    /// 是否左右排列。 / Whether panes are arranged left/right.
    #[must_use]
    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::Horizontal)
    }
}

/// 分割比例约束（归一化到 0..1）。 / Split-ratio constraints normalized to 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RatioConstraints {
    /// 第一面板最小比例。 / Minimum first-pane ratio.
    pub min_ratio: f32,
    /// 第一面板最大比例。 / Maximum first-pane ratio.
    pub max_ratio: f32,
    /// 第一面板最小像素。 / Minimum first-pane pixels.
    pub min_first_px: f32,
    /// 第二面板最小像素。 / Minimum second-pane pixels.
    pub min_second_px: f32,
}

impl Default for RatioConstraints {
    /// 默认约束：比例 5%–95%，无像素约束。
    /// Default constraints: 5%–95% ratio, no pixel constraints.
    fn default() -> Self {
        Self {
            min_ratio: 0.05,
            max_ratio: 0.95,
            min_first_px: 0.0,
            min_second_px: 0.0,
        }
    }
}

/// 归一化约束，确保区间非空且位于 0..1。 / Normalize constraints so the
/// interval is non-empty and inside 0..1.
///
/// Params：
/// - `constraints`（`RatioConstraints`）：原始约束 / raw constraints
#[must_use]
pub fn normalize_constraints(mut constraints: RatioConstraints) -> RatioConstraints {
    constraints.min_ratio = constraints.min_ratio.clamp(0.0, 1.0);
    constraints.max_ratio = constraints.max_ratio.clamp(0.0, 1.0);
    if constraints.min_ratio > constraints.max_ratio {
        let middle = (constraints.min_ratio + constraints.max_ratio) * 0.5;
        constraints.min_ratio = middle;
        constraints.max_ratio = middle;
    }
    constraints.min_first_px = constraints.min_first_px.max(0.0);
    constraints.min_second_px = constraints.min_second_px.max(0.0);
    constraints
}

/// 在某内容长度下钳制第一面板比例。比例约束与两个面板的最小像素
/// 约束都会生效；长度不足时退回比例约束区间中点，避免 NaN/反向区间。
///
/// Clamp the first-pane ratio for a content length. Ratio constraints and
/// both panes' minimum pixel constraints apply; when the length is too
/// small, the midpoint of the ratio interval is used to avoid NaN or an
/// inverted interval.
///
/// Params：
/// - `ratio`（`f32`）：输入比例 / input ratio
/// - `content_len`（`f32`）：可供两个面板分配的内容长度（不含分割条） / content length allocatable to the panes (excluding splitter)
/// - `constraints`（`RatioConstraints`）：约束 / constraints
#[must_use]
pub fn clamp_ratio_for_length(ratio: f32, content_len: f32, constraints: RatioConstraints) -> f32 {
    let constraints = normalize_constraints(constraints);
    if !ratio.is_finite() || content_len <= 1.0 {
        return (constraints.min_ratio + constraints.max_ratio) * 0.5;
    }
    let pixel_min = (constraints.min_first_px / content_len).clamp(0.0, 1.0);
    let pixel_max = 1.0 - (constraints.min_second_px / content_len).clamp(0.0, 1.0);
    let min = constraints.min_ratio.max(pixel_min);
    let max = constraints.max_ratio.min(pixel_max);
    if min <= max {
        ratio.clamp(min, max)
    } else {
        (constraints.min_ratio + constraints.max_ratio) * 0.5
    }
}

/// 判断分割条在当前比例下是否应当占用布局空间。比例到达任一端点时，
/// 对应面板已完全折叠；此时分割条像 WinForms 的折叠 SplitContainer 一样
/// 不再显示，也不再把可用内容长度缩小。
///
/// Determine whether the splitter should occupy layout space at the current
/// ratio. When either endpoint is reached, the corresponding pane is fully
/// collapsed; as in a collapsed WinForms `SplitContainer`, the splitter is
/// hidden and no longer reduces the allocatable content length.
///
/// Params：
/// - `ratio`（`f32`）：第一面板归一化比例 / normalized first-pane ratio
#[must_use]
pub fn splitter_visible(ratio: f32) -> bool {
    ratio.is_finite() && ratio > 0.0 && ratio < 1.0
}

/// 把指针位置转换成第一面板比例。`content_origin`/`content_len` 是可分配
/// 面板区域的起点/长度；分割条厚度的一半先从指针坐标扣除，使松开位置
/// 对应分割条中心。 / Convert a pointer position into the first-pane ratio.
/// `content_origin`/`content_len` are the start/length of the allocatable
/// pane region; half the splitter thickness is subtracted first so the
/// release position corresponds to the splitter center.
///
/// Params：
/// - `pointer`（`f32`）：指针在分割方向上的坐标 / pointer coordinate along the split axis
/// - `content_origin`（`f32`）：可分配区域起点 / start of the allocatable region
/// - `content_len`（`f32`）：可分配区域长度 / length of the allocatable region
/// - `splitter_size`（`f32`）：分割条厚度 / splitter thickness
/// - `constraints`（`RatioConstraints`）：约束 / constraints
#[must_use]
pub fn ratio_from_pointer(
    pointer: f32,
    content_origin: f32,
    content_len: f32,
    splitter_size: f32,
    constraints: RatioConstraints,
) -> f32 {
    if content_len <= 0.0 {
        return 0.5;
    }
    let centered = pointer - splitter_size * 0.5;
    let raw = (centered - content_origin) / content_len;
    clamp_ratio_for_length(raw, content_len, constraints)
}

/// 分割交互的持久行为状态：当前比例与拖拽快照。
/// Persistent behavior state of split interaction: the current ratio and
/// the drag snapshot.
#[derive(Clone, Copy, Debug)]
pub struct SplitBehavior {
    /// 当前第一面板比例 / current first-pane ratio
    ratio: f32,
    /// 拖拽开始时的比例快照 / ratio snapshot at drag start
    drag_start_ratio: Option<f32>,
    /// 约束 / constraints
    constraints: RatioConstraints,
}

impl SplitBehavior {
    /// 以给定初始比例与默认约束构造。 / Construct with an initial ratio
    /// and default constraints.
    ///
    /// Params：
    /// - `ratio`（`f32`）：初始比例 / initial ratio
    #[must_use]
    pub fn new(ratio: f32) -> Self {
        Self {
            ratio: ratio.clamp(0.0, 1.0),
            drag_start_ratio: None,
            constraints: RatioConstraints::default(),
        }
    }

    /// 设置约束。 / Set constraints.
    ///
    /// Params：
    /// - `constraints`（`RatioConstraints`）：约束 / constraints
    #[must_use]
    pub fn constraints(mut self, constraints: RatioConstraints) -> Self {
        self.constraints = normalize_constraints(constraints);
        self
    }

    /// 当前比例。 / Current ratio.
    #[must_use]
    pub fn ratio(&self) -> f32 {
        self.ratio
    }

    /// 直接设置比例（经过钳制）。 / Set the ratio directly (clamped).
    ///
    /// Params：
    /// - `ratio`（`f32`）：目标比例 / target ratio
    /// - `content_len`（`f32`）：当前内容长度 / current content length
    pub fn set_ratio(&mut self, ratio: f32, content_len: f32) {
        self.ratio = clamp_ratio_for_length(ratio, content_len, self.constraints);
    }

    /// 拖拽开始：快照当前比例。 / Drag start: snapshot the current ratio.
    pub fn begin_drag(&mut self) {
        self.drag_start_ratio = Some(self.ratio);
    }

    /// 拖拽结束：清除快照。 / Drag end: clear the snapshot.
    pub fn end_drag(&mut self) {
        self.drag_start_ratio = None;
    }

    /// 是否拖拽中。 / Whether a drag is in progress.
    #[must_use]
    pub fn is_dragging(&self) -> bool {
        self.drag_start_ratio.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        RatioConstraints, SplitBehavior, clamp_ratio_for_length, ratio_from_pointer,
        splitter_visible,
    };

    /// 比例约束把超界值拉回区间。 / Ratio constraints pull out-of-range
    /// values back into the interval.
    #[test]
    fn clamp_respects_ratio_bounds() {
        let c = RatioConstraints::default();
        assert!((clamp_ratio_for_length(0.0, 100.0, c) - 0.05).abs() < 1e-6);
        assert!((clamp_ratio_for_length(1.0, 100.0, c) - 0.95).abs() < 1e-6);
    }

    /// 像素约束换算成比例约束。 / Pixel constraints translate into ratio
    /// constraints.
    #[test]
    fn clamp_respects_pixel_bounds() {
        let c = RatioConstraints {
            min_first_px: 30.0,
            min_second_px: 30.0,
            ..RatioConstraints::default()
        };
        // 内容 100px：第一面板至少 30%，第二面板至少 30% 即第一面板至多 70%。
        // Content 100px: first pane at least 30%, second at least 30% so first at most 70%.
        assert!((clamp_ratio_for_length(0.1, 100.0, c) - 0.3).abs() < 1e-6);
        assert!((clamp_ratio_for_length(0.9, 100.0, c) - 0.7).abs() < 1e-6);
    }

    /// 退化长度回退中点。 / Degenerate lengths fall back to the midpoint.
    #[test]
    fn degenerate_length_uses_midpoint() {
        let c = RatioConstraints::default();
        assert!((clamp_ratio_for_length(0.5, 0.0, c) - 0.5).abs() < 1e-6);
    }

    /// 端点处分割条隐藏。 / The splitter hides at either endpoint.
    #[test]
    fn splitter_visibility_endpoints() {
        assert!(!splitter_visible(0.0));
        assert!(!splitter_visible(1.0));
        assert!(splitter_visible(0.5));
    }

    /// 指针换算经过分割条中心校正。 / Pointer conversion is corrected for
    /// the splitter center.
    #[test]
    fn pointer_ratio_centers_splitter() {
        let c = RatioConstraints {
            min_ratio: 0.0,
            max_ratio: 1.0,
            ..RatioConstraints::default()
        };
        // 内容区 0..100，分割条 4px：指针 52 → (52-2)/100 = 0.5
        // Content region 0..100 with a 4px splitter: pointer 52 → (52-2)/100 = 0.5
        let r = ratio_from_pointer(52.0, 0.0, 100.0, 4.0, c);
        assert!((r - 0.5).abs() < 1e-6);
    }

    /// 行为状态的拖拽快照生命周期。 / Behavior-state drag snapshot lifecycle.
    #[test]
    fn drag_snapshot_lifecycle() {
        let mut behavior = SplitBehavior::new(0.4);
        assert!(!behavior.is_dragging());
        behavior.begin_drag();
        assert!(behavior.is_dragging());
        behavior.end_drag();
        assert!(!behavior.is_dragging());
    }
}
