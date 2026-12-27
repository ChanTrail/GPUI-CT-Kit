//! 步进器状态实体与事件 / Stepper state entity and events
//!
//! 值由实体自持（对齐 `InputState`/`SelectState` 的实体模式）——
//! 增减操作在边界内钳制并外发 [`StepperEvent::Changed`]，调用方用
//! `cx.subscribe` 接联动或在确认时直读。 / The value is held by the
//! entity itself (mirroring the `InputState`/`SelectState` entity
//! pattern) — increment/decrement operations clamp within the bounds
//! and emit [`StepperEvent::Changed`]; callers wire linkage through
//! `cx.subscribe` or read the value directly at confirm time.

use gpui::{Context, Entity, EventEmitter, Subscription, Window, prelude::*};

use crate::input::{InputEvent, InputState};

/// 步进器事件 / Stepper event
#[derive(Debug, Clone)]
pub enum StepperEvent {
    /// 值已变化（载荷为新值）/ Value changed (payload is the new value)
    Changed(u32),
}

/// 步进器状态实体 / Stepper state entity
pub struct StepperState {
    /// 当前值（不变量：恒在 `[min, max]` 内——构造与变更双侧钳制）/
    /// current value (invariant: always within `[min, max]` — clamped
    /// at both construction and mutation)
    value: u32,
    /// 下限 / lower bound
    min: u32,
    /// 上限 / upper bound
    max: u32,
    /// 数字区输入实体（直接键入通道——失焦/回车提交解析钳制；步进
    /// 按钮变更时回写同步）/ the numeric input entity (the direct-
    /// typing channel — parsing and clamping commit on blur/enter;
    /// stepper-button mutations write back in sync)
    input: Entity<InputState>,
    /// 订阅保活 / subscription keepalive
    #[allow(dead_code)]
    subs: Vec<Subscription>,
}

impl StepperState {
    /// 构造状态实体（内含数字区输入实体的创建与提交订阅）/
    /// Construct the state entity (including the numeric input entity
    /// and its commit subscription)
    ///
    /// Params：
    /// - `window`：&mut Window 窗口句柄 / window handle
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    /// - `value`（u32）：初始值（越界自动钳入 `[min, max]`）/ initial
    ///   value (out-of-range values are clamped into `[min, max]`)
    /// - `min`（u32）：下限 / lower bound
    /// - `max`（u32）：上限 / upper bound
    ///
    /// 返回 / Returns：状态实例 / the state instance
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        value: u32,
        min: u32,
        max: u32,
    ) -> Self {
        let clamped = value.clamp(min, max);
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_value(clamped.to_string(), cx);
            state
        });
        // 失焦/回车即提交——键入过程不钳制（"12"的第一击"1"不该
        // 触发回写打断）/ commit on blur/enter — the typing process
        // itself is not clamped (the first keystroke "1" of an
        // intended "12" must not trigger a disruptive write-back)
        let subs = vec![cx.subscribe(&input, |this, _input, event, cx| {
            if matches!(event, InputEvent::Blur | InputEvent::PressEnter) {
                this.commit_input(cx);
            }
        })];
        Self {
            value: clamped,
            min,
            max,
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

    /// 提交输入文本：解析成功则钳制设置（含规范化回写）；非法文本
    /// 回写当前值 / Commit the input text: a successful parse is
    /// clamped into the value (with a normalizing write-back);
    /// invalid text reverts to the current value
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    fn commit_input(&mut self, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value(cx);
        if let Ok(parsed) = text.trim().parse::<u32>() {
            // 解析成功——钳制后可能值未变（如"007"之于 7），仍统一
            // 回写规范文本 / a successful parse may leave the value
            // unchanged after clamping ("007" versus 7) — the
            // canonical text is still written back uniformly
            let clamped = parsed.clamp(self.min, self.max);
            let changed = clamped != self.value;
            self.value = clamped;
            self.input.update(cx, |input, cx| {
                input.set_value(clamped.to_string(), cx);
            });
            if changed {
                cx.emit(StepperEvent::Changed(clamped));
                cx.notify();
            }
        } else {
            // 非法文本——回写当前值（不视为变更）/ invalid text —
            // revert to the current value (not a change)
            let current = self.value.to_string();
            self.input.update(cx, |input, cx| {
                input.set_value(current, cx);
            });
        }
    }

    /// 读取当前值 / Read the current value
    ///
    /// 返回 / Returns：当前值 / the current value
    pub fn value(&self) -> u32 {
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
    /// - `value`（u32）：目标值 / target value
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn set_value(&mut self, value: u32, cx: &mut Context<Self>) {
        let clamped = value.clamp(self.min, self.max);
        if clamped != self.value {
            self.value = clamped;
            // 步进按钮等程序化变更——输入框文本同步回写 / stepper-
            // button and other programmatic mutations — the input
            // text writes back in sync
            self.input.update(cx, |input, cx| {
                input.set_value(clamped.to_string(), cx);
            });
            cx.emit(StepperEvent::Changed(clamped));
            cx.notify();
        }
    }

    /// 减一（下限处静默无操作——按钮禁用态的兜底）/ Decrement by
    /// one (a silent no-op at the lower bound — the fallback behind
    /// the button's disabled state)
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn decrement(&mut self, cx: &mut Context<Self>) {
        // 先同步键入通道——输入框未提交文本可能是步进基准（输"5"
        // 点减号应得 4 而非基于旧值）；同时避免 blur 提交与步进
        // 双重写入的视觉弹跳 / sync the typing channel first — the
        // input's uncommitted text may be the stepper's baseline
        // (typing "5" then clicking minus should yield 4, not a
        // step off the stale value); this also avoids the visual
        // flicker of blur-commit and step writes doubling up
        self.commit_input(cx);
        if self.can_decrement() {
            self.set_value(self.value - 1, cx);
        }
    }

    /// 加一（上限处静默无操作）/ Increment by one (a silent no-op at
    /// the upper bound)
    ///
    /// Params：
    /// - `cx`：`&mut Context<Self>` 实体上下文 / entity context
    pub fn increment(&mut self, cx: &mut Context<Self>) {
        // 同减号——先同步键入通道 / same as decrement — sync the
        // typing channel first
        self.commit_input(cx);
        if self.can_increment() {
            self.set_value(self.value + 1, cx);
        }
    }
}

impl EventEmitter<StepperEvent> for StepperState {}

#[cfg(test)]
mod tests {
    //! 钳制数学断言——组件唯一的状态学；构造/提交/回写链路依赖
    //! 窗口实体环境，由集成侧验证 / clamp-math assertions — the
    //! component's only state science; the construction/commit/
    //! write-back chain depends on the windowed entity environment
    //! and is validated on the integration side

    /// 钳制语义（Rust 标准库行为的项目级断言）/ clamp semantics
    /// (a project-level assertion of stdlib behavior)
    #[test]
    fn clamp_logic() {
        assert_eq!(5u32.clamp(0, 64), 5);
        assert_eq!(100u32.clamp(0, 64), 64);
        assert_eq!(0u32.clamp(0, 64), 0);
    }
}
