//! 浮点微调框状态实体与事件 / Spinbox state entity and events
//!
//! 值由实体自持（对齐 `StepperState`/`InputState` 的实体模式）——
//! 与步进器的分野在于数值域：本组件面向 **f64 浮点**（正负、小数
//! 精度），步进器面向 u32 整数；二者形态亦不同（垂直上下箭头 vs
//! 水平三段）。增减按步进量钳制在 `[min, max]` 内并外发
//! [`SpinboxEvent::Changed`]；直输通道失焦/回车提交解析。 / The
//! value is entity-held (mirroring the `StepperState`/`InputState`
//! entity pattern) — the divergence from the stepper is the numeric
//! domain: this component targets **f64 floats** (sign, decimal
//! precision) while the stepper targets u32 integers; their shapes
//! differ too (vertical arrows versus horizontal segments).
//! Increment/decrement steps clamp within `[min, max]` and emit
//! [`SpinboxEvent::Changed`]; the typing channel commits on blur/enter.

use gpui::{Context, Entity, EventEmitter, Subscription, Window, prelude::*};

use crate::input::{InputEvent, InputState};

use super::repeat::{HOLD_DELAY, REPEAT_INTERVAL};

/// 微调框事件 / Spinbox event
#[derive(Debug, Clone)]
pub enum SpinboxEvent {
    /// 值已变化（载荷为新值）/ Value changed (payload is the new value)
    Changed(f64),
}

/// 浮点微调框状态实体 / Spinbox state entity
///
/// 不变量：`value` 恒在 `[min, max]` 内且按精度位数规范化（构造与
/// 变更双侧钳制）——消费方无需再做合法性校验。 / Invariant: `value`
/// always stays within `[min, max]` and is normalized to the precision
/// digits (clamped at both construction and mutation) — consumers need
/// no further validation.
pub struct SpinboxState {
    /// 当前值 / current value
    value: f64,
    /// 下限 / lower bound
    min: f64,
    /// 上限 / upper bound
    max: f64,
    /// 步进量（上下箭头单次增减）/ step amount (single increment of
    /// the up/down arrows)
    step: f64,
    /// 显示精度（小数位数——0.00 形态为 2）/ display precision
    /// (decimal digits — 2 for the 0.00 shape)
    precision: usize,
    /// 按住重复代际（每次开始/停止递增，使过期定时任务自然失效）/
    /// press-and-hold repeat generation (incremented on every start/stop
    /// so stale timer tasks naturally invalidate)
    repeat_generation: u64,
    /// 数字区输入实体（直接键入通道——失焦/回车提交解析钳制；步进
    /// 按钮变更时回写同步）/ the numeric input entity (the direct-
    /// typing channel — parsing and clamping commit on blur/enter;
    /// arrow mutations write back in sync)
    input: Entity<InputState>,
    /// 订阅保活 / subscription keepalive
    #[allow(dead_code)]
    subs: Vec<Subscription>,
}

/// 把候选数值规范化为状态机存储值。 / Normalize a candidate number
/// into the state machine's stored value.
///
/// 先钳入边界，再按显示精度量化，最后再次钳制。第二步是抵御二进制
/// 浮点尾数的关键：`0.1` 连加或 `3723.45` 拆分后若不重新量化，缓存
/// 值会与面板显示出的厘秒值逐渐分离；最后一步则保证调用方给出未按
/// 精度对齐的边界时仍不越界。量化精度最多取 15 位——f64 的有效十
/// 进制精度之外继续放大只会制造溢出，不会增加真实精度。 / Clamp into
/// the bounds first, quantize to the display precision next, and clamp
/// once more at the end. The second step is essential against binary
/// floating tails: without re-quantization, repeated `0.1` increments or
/// the split of `3723.45` let the cached value drift away from the
/// centisecond value shown in the panel; the final clamp still prevents
/// overflow when a caller supplies bounds not aligned to the precision.
/// Quantization precision caps at 15 digits — beyond f64's meaningful
/// decimal precision, further scaling only creates overflow rather than
/// real precision.
///
/// Params：
/// - `value`（f64）：候选值 / candidate value
/// - `min`（f64）：下限 / lower bound
/// - `max`（f64）：上限 / upper bound
/// - `precision`（usize）：显示精度位数 / display precision digits
///
/// 返回 / Returns：规范化存储值 / normalized stored value
fn normalize_value(value: f64, min: f64, max: f64, precision: usize) -> f64 {
    // NaN 不参与大小比较，`clamp` 会原样漏出并打破“值恒在闭区间”
    // 的实体不变量；程序化写入若意外带来 NaN，则退化到零点候选，再
    // 由边界钳制决定最终值。正负无穷仍交给 clamp 自然收敛到对应边界。
    // / NaN does not participate in ordering, so `clamp` would leak it
    // unchanged and break the entity invariant that the value always stays
    // inside the closed interval; if a programmatic write accidentally
    // supplies NaN, degrade it to a zero candidate and let boundary
    // clamping decide the final value. Positive/negative infinity still
    // converges naturally onto the corresponding boundary through clamp.
    let value = if value.is_nan() { 0.0 } else { value };
    let clamped = value.clamp(min, max);
    let scale = 10_f64.powi(precision.min(15) as i32);
    let scaled = clamped * scale;
    if scaled.is_finite() {
        (scaled.round() / scale).clamp(min, max)
    } else {
        clamped
    }
}

impl SpinboxState {
    /// 构造状态实体（内含数字区输入实体的创建与提交订阅）/
    /// Construct the state entity (including the numeric input entity
    /// and its commit subscription)
    ///
    /// Params：
    /// - `window`：&mut Window 窗口句柄 / window handle
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    /// - `value`（f64）：初始值（越界自动钳入 `[min, max]`）/ initial
    ///   value (out-of-range values are clamped into `[min, max]`)
    /// - `min`（f64）：下限 / lower bound
    /// - `max`（f64）：上限 / upper bound
    /// - `step`（f64）：步进量 / step amount
    /// - `precision`（usize）：小数位数 / decimal digits
    ///
    /// 返回 / Returns：状态实例 / the state instance
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        value: f64,
        min: f64,
        max: f64,
        step: f64,
        precision: usize,
    ) -> Self {
        let clamped = normalize_value(value, min, max, precision);
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_value(format!("{:.*}", precision, clamped), cx);
            state
        });
        // 失焦/回车即提交——键入过程不钳制（"-0.5"的第一击"-"不该
        // 触发回写打断）；与步进器同一纪律 / commit on blur/enter —
        // the typing process itself is not clamped (the first keystroke
        // "-" of an intended "-0.5" must not trigger a disruptive
        // write-back); same discipline as the stepper
        let subs = vec![cx.subscribe(&input, |this, _input, event, cx| {
            if matches!(event, InputEvent::Blur | InputEvent::PressEnter) {
                this.commit_input(cx);
            }
        })];
        Self {
            value: clamped,
            min,
            max,
            step,
            precision,
            repeat_generation: 0,
            input,
            subs,
        }
    }

    /// 数字区输入实体（呈现层嵌入用）/ The numeric input entity
    /// (for the presentation layer to embed)
    ///
    /// 返回 / Returns：输入实体 / the input entity
    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }

    /// 值的规范文本（按精度位数格式化——回写与初始化的唯一口径）/
    /// Canonical text of a value (formatted to the precision digits —
    /// the single authority for write-backs and initialization)
    ///
    /// Params：
    /// - `value`（f64）：待格式化值 / the value to format
    ///
    /// 返回 / Returns：规范文本 / the canonical text
    fn canonical(&self, value: f64) -> String {
        format!("{:.*}", self.precision, value)
    }

    /// 提交输入文本：解析成功则钳制设置（含规范化回写）；非法文本
    /// 回写当前值 / Commit the input text: a successful parse is
    /// clamped into the value (with a normalizing write-back);
    /// invalid text reverts to the current value
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    fn commit_input(&mut self, cx: &mut Context<Self>) {
        self.commit_input_impl(cx, true);
    }

    /// 提交输入文本的实现。 / Implementation of input-text commit.
    ///
    /// `emit_change` 区分两条路径：失焦/回车是用户编辑的完成点，必须
    /// 外发变更；确认按钮前的补齐提交只是同步缓存，若也外发，延迟
    /// 投递的变更事件可能在确认校验之后覆盖刚写入的错误状态。 /
    /// `emit_change` separates the two paths: blur/enter completes a
    /// user edit and must emit; the compensating commit before a confirm
    /// button only synchronizes the cache, and emitting there would let
    /// a deferred change event overwrite error state just written by the
    /// confirm validation.
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    /// - `emit_change`（`bool`）：值变化时是否外发 `Changed` / whether
    ///   to emit `Changed` when the value changes
    fn commit_input_impl(&mut self, cx: &mut Context<Self>, emit_change: bool) {
        let text = self.input.read(cx).value(cx);
        // `f64` 文本解析接受 NaN/Infinity 字面量，但它们不是用户可
        // 编辑的有效时间或像素值；按非法文本回写当前值，而不是让非有
        // 限数进入状态机。 / `f64` text parsing accepts NaN/Infinity
        // literals, but neither is a valid user-editable time or pixel
        // value; treat them as invalid text and revert to the current
        // value rather than admitting non-finite numbers into the state
        // machine.
        let parsed = text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite());
        if let Some(parsed) = parsed {
            let clamped = normalize_value(parsed, self.min, self.max, self.precision);
            let changed = clamped != self.value;
            self.value = clamped;
            self.input.update(cx, |input, cx| {
                input.set_value(self.canonical(clamped), cx);
            });
            if changed && emit_change {
                cx.emit(SpinboxEvent::Changed(clamped));
                cx.notify();
            }
        } else {
            // 非法文本——回写当前值（不视为变更）/ invalid text —
            // revert to the current value (not a change)
            let current = self.canonical(self.value);
            self.input.update(cx, |input, cx| {
                input.set_value(current, cx);
            });
        }
    }

    /// 静默提交尚未失焦/回车的直输文本。 / Quietly commit typed text
    /// that has not yet reached a blur/enter commit.
    ///
    /// 对话框确认按钮必须先走该入口：鼠标按下确认按钮时，点击回调
    /// 可能先于输入框失焦事件执行；若只读缓存值，用户刚键入但尚未
    /// 提交的文本会被静默丢弃。该入口不外发 `Changed`：确认事务本身
    /// 会在同一轮刷新或关闭窗体，若额外外发，延迟投递的事件反而可能
    /// 覆盖确认校验刚写入的错误状态。重复调用是幂等的。 / Dialog
    /// confirm buttons must go through this entry first: when the mouse
    /// presses confirm, the click callback can run before the input blur
    /// event; reading only the cached value would silently drop text the
    /// user has just typed but not committed yet. This entry does not
    /// emit `Changed`: the confirm transaction itself repaints or closes
    /// in the same turn, while an extra deferred event could overwrite
    /// error state just written by confirm validation. Repeated calls are
    /// idempotent.
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn commit_pending_input(&mut self, cx: &mut Context<Self>) {
        self.commit_input_impl(cx, false);
    }

    /// 读取当前值 / Read the current value
    ///
    /// 返回 / Returns：当前值 / the current value
    pub fn value(&self) -> f64 {
        self.value
    }

    /// 是否可减（当前值高于下限）/ Whether decrementing is possible
    /// (the value sits above the lower bound)
    ///
    /// 返回 / Returns：可减为 true / true when decrement is possible
    pub fn can_decrement(&self) -> bool {
        self.value > self.min
    }

    /// 是否可加（当前值低于上限）/ Whether incrementing is possible
    /// (the value sits below the upper bound)
    ///
    /// 返回 / Returns：可加为 true / true when increment is possible
    pub fn can_increment(&self) -> bool {
        self.value < self.max
    }

    /// 设置值（钳入边界；变化时外发事件并同步输入框文本）/ Set
    /// the value (clamped into the bounds; emits when changed and
    /// writes the input text back in sync)
    ///
    /// Params：
    /// - `value`（f64）：目标值 / target value
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn set_value(&mut self, value: f64, cx: &mut Context<Self>) {
        self.set_value_impl(value, cx, true);
    }

    /// 原子重配置数值域与当前值。 / Atomically reconfigure the numeric
    /// domain and current value.
    ///
    /// 编码器切换等方言变化会让旧值语义整体失效：例如 H.264 质量上限
    /// 51，而 AV1 QSV 上限 255；FLAC 压缩上限 12，而 ALAC 上限 2。该方法
    /// 对齐下拉 `replace_items` 的结构化重置语义——边界顺序防御性交
    /// 换，非有限/非正步进量回退为 1，目标值钳入新域并同步输入文本，
    /// 但不外发 `Changed`：这不是用户编辑，调用方已经在同一事务中重写
    /// 领域状态；若外发，延迟事件可能把旧方言钳制值回写到新语义。 /
    /// dialect shifts such as encoder switches invalidate the old value's
    /// semantics wholesale: for example quality is capped at 51 for H.264
    /// but 255 for AV1 QSV, while compression is capped at 12 for FLAC but
    /// 2 for ALAC. This method mirrors the structured-reset semantics of a
    /// dropdown's `replace_items` — misordered bounds are defensively
    /// swapped, non-finite/non-positive steps fall back to 1, and the target
    /// value is clamped into the new domain and written to the input, but no
    /// `Changed` event is emitted: this is not a user edit, and the caller is
    /// already rewriting domain state in the same transaction; emitting could
    /// write a stale dialect's clamped value back into the new semantics.
    ///
    /// Params：
    /// - `min`（f64）：新下限 / new lower bound
    /// - `max`（f64）：新上限 / new upper bound
    /// - `step`（f64）：新步进量 / new step amount
    /// - `value`（f64）：新方言下的目标值 / target value in the new dialect
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn reconfigure(
        &mut self,
        min: f64,
        max: f64,
        step: f64,
        value: f64,
        cx: &mut Context<Self>,
    ) {
        let (min, max) = if min <= max { (min, max) } else { (max, min) };
        self.min = min;
        self.max = max;
        self.step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        self.value = normalize_value(value, self.min, self.max, self.precision);
        let text = self.canonical(self.value);
        self.input.update(cx, |input, cx| {
            input.set_value(text, cx);
        });
        cx.notify();
    }

    /// 设置值但不外发 `Changed`（crate 内组合组件专用）。 / Set the
    /// value without emitting `Changed` (crate-internal composite-component
    /// use only).
    ///
    /// 时间选择器一次程序化写入会拆成时/分/秒三个字段；若每个字段都
    /// 外发自己的 Changed，组合层会把同一次写入放大成重复事件。静默
    /// 写入仍同步输入文本并重绘自身，事件合并由组合层在最终总秒数上
    /// 外发一次。 / One programmatic time-picker write splits into hour,
    /// minute and second fields; if every field emitted its own Changed,
    /// the composite layer would amplify one write into repeated events.
    /// The quiet write still synchronizes input text and repaints itself,
    /// while the composite layer emits one merged event at the final total
    /// seconds.
    ///
    /// Params：
    /// - `value`（f64）：目标值 / target value
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub(crate) fn set_value_quietly(&mut self, value: f64, cx: &mut Context<Self>) {
        self.set_value_impl(value, cx, false);
    }

    /// 设置值实现。 / Set-value implementation.
    ///
    /// Params：
    /// - `value`（f64）：目标值 / target value
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    /// - `emit_change`（`bool`）：变化时是否外发 `Changed` / whether to
    ///   emit `Changed` on mutation
    fn set_value_impl(&mut self, value: f64, cx: &mut Context<Self>, emit_change: bool) {
        let clamped = normalize_value(value, self.min, self.max, self.precision);
        let changed = clamped != self.value;
        self.value = clamped;
        // 即使数值未变也必须回写规范文本：输入框里可能还停留着未提交
        // 的直输文本；若因等值提前返回，失焦提交会把这段旧文本重新写回，
        // 静默覆盖本次程序化赋值（拖拽/清零/当前帧联动的等值洞）。 /
        // the canonical text must be written back even when the value is
        // unchanged: unsubmitted typed text may still sit in the input;
        // returning early on equality would let the later blur commit write
        // that stale text back and silently overwrite this programmatic
        // assignment (the equality hole in drag/reset/current-frame linkage)
        let text = self.canonical(clamped);
        self.input.update(cx, |input, cx| {
            input.set_value(text, cx);
        });
        if changed {
            if emit_change {
                cx.emit(SpinboxEvent::Changed(clamped));
            }
            cx.notify();
        }
    }

    /// 步进加（边界钳制由 set_value 承载）/ Step increment (boundary
    /// clamping rides on set_value)
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn increment(&mut self, cx: &mut Context<Self>) {
        self.step_by_steps(1.0, cx);
    }

    /// 步进减 / Step decrement
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn decrement(&mut self, cx: &mut Context<Self>) {
        self.step_by_steps(-1.0, cx);
    }

    /// 按步进量的倍数步进（crate 内键盘交互专用）。 / Step by a
    /// multiple of the step amount (crate-internal keyboard-interaction
    /// use only).
    ///
    /// 先静默同步键入通道——用户刚输入"5"尚未失焦就步进时，基准必须是
    /// 5 而不是旧缓存值；静默提交避免一次交互外发两个 Changed（先文本
    /// 提交、再步进结果）。 / Synchronize the typing channel quietly
    /// first — when the user has just typed "5" and steps before blur,
    /// the baseline must be 5 rather than the stale cached value; quiet
    /// committing avoids emitting two Changed events for one interaction
    /// (text commit, then stepped result).
    ///
    /// Params：
    /// - `steps`（f64）：步进量倍数（正数增大、负数减小）/ step-amount
    ///   multiple (positive increases, negative decreases)
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub(crate) fn step_by_steps(&mut self, steps: f64, cx: &mut Context<Self>) {
        if !steps.is_finite() || steps == 0.0 {
            return;
        }
        self.commit_pending_input(cx);
        self.set_value(self.value + self.step * steps, cx);
    }

    /// 写入下限（crate 内 Home 键交互专用）。 / Write the lower bound
    /// (crate-internal Home-key interaction use only).
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub(crate) fn set_to_minimum(&mut self, cx: &mut Context<Self>) {
        self.set_value(self.min, cx);
    }

    /// 写入上限（crate 内 End 键交互专用）。 / Write the upper bound
    /// (crate-internal End-key interaction use only).
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub(crate) fn set_to_maximum(&mut self, cx: &mut Context<Self>) {
        self.set_value(self.max, cx);
    }

    /// 开始按住重复步进（crate 内分段按钮专用）。 / Begin
    /// press-and-hold repeated stepping (crate-internal segmented-button
    /// use only).
    ///
    /// 首次按下立即步进一次；400ms 后按 60ms 间隔继续步进。代际计数
    /// 让松手、重复按下或实体销毁后的旧任务无法继续写值。 / The first
    /// press steps once immediately; after 400ms, stepping repeats at
    /// 60ms intervals. The generation counter prevents stale tasks from
    /// writing values after release, repeated presses, or entity
    /// destruction.
    ///
    /// Params：
    /// - `steps`（f64）：每次重复的步进量倍数 / step-amount multiple
    ///   for every repetition
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub(crate) fn begin_hold_repeat(&mut self, steps: f64, cx: &mut Context<Self>) {
        if !steps.is_finite() || steps == 0.0 {
            return;
        }
        self.end_hold_repeat();
        let generation = self.repeat_generation;
        self.step_by_steps(steps, cx);
        cx.spawn(async move |state, cx| {
            cx.background_executor().timer(HOLD_DELAY).await;
            loop {
                let still_active = state
                    .update(cx, |state, cx| {
                        // 到边界即停止重复任务。参考组件的响应式禁用态
                        // 也会在下一次触发前终止按住重复；否则指针在窗
                        // 外松开而 mouse-up 未送达时，任务可能在边界上
                        // 永久空转。 / stop the repeat task at a boundary.
                        // The reference component's reactive disabled state
                        // likewise terminates press-and-hold before the next
                        // trigger; otherwise, when a pointer is released
                        // outside the window and mouse-up never arrives, the
                        // task could spin forever at the boundary
                        let can_step = if steps > 0.0 {
                            state.can_increment()
                        } else {
                            state.can_decrement()
                        };
                        if state.repeat_generation != generation || !can_step {
                            false
                        } else {
                            state.step_by_steps(steps, cx);
                            true
                        }
                    })
                    .unwrap_or(false);
                if !still_active {
                    break;
                }
                cx.background_executor().timer(REPEAT_INTERVAL).await;
            }
        })
        .detach();
    }

    /// 停止按住重复步进（crate 内分段按钮专用）。 / Stop
    /// press-and-hold repeated stepping (crate-internal segmented-button
    /// use only).
    pub(crate) fn end_hold_repeat(&mut self) {
        self.repeat_generation = self.repeat_generation.wrapping_add(1);
    }
}

impl EventEmitter<SpinboxEvent> for SpinboxState {}

#[cfg(test)]
mod tests {
    use super::normalize_value;

    /// 精度归一必须消除步进与拆分产生的二进制浮点尾数。 / Precision
    /// normalization must eliminate binary floating tails produced by
    /// stepping and splitting.
    #[test]
    fn precision_normalization_removes_binary_tails() {
        assert_eq!(normalize_value(3.449999999999818, 0.0, 59.99, 2), 3.45);
        assert_eq!(normalize_value(0.30000000000000004, 0.0, 10.0, 1), 0.3);
    }

    /// 边界权威优先于量化结果，越界候选仍收敛在闭区间内。 / Boundary
    /// authority wins over quantization, so out-of-range candidates still
    /// converge inside the closed interval.
    #[test]
    fn normalization_keeps_boundary_authority() {
        assert_eq!(normalize_value(11.0, 0.0, 10.0, 1), 10.0);
        assert_eq!(normalize_value(-1.0, 0.0, 10.0, 1), 0.0);
    }

    /// 非有限程序化候选不得穿透状态机不变量。 / Non-finite
    /// programmatic candidates must not penetrate the state-machine
    /// invariant.
    #[test]
    fn normalization_converges_non_finite_candidates() {
        assert_eq!(normalize_value(f64::NAN, 0.0, 10.0, 1), 0.0);
        assert_eq!(normalize_value(f64::INFINITY, 0.0, 10.0, 1), 10.0);
        assert_eq!(normalize_value(f64::NEG_INFINITY, 0.0, 10.0, 1), 0.0);
    }
}
