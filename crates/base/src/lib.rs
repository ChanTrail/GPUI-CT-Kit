//! GPUI-CT-Kit 无样式行为层 / GPUI-CT-Kit unstyled behavior layer
//!
//! Behavior belongs to the foundation. 行为归基础层。
//! 本 crate 不做任何视觉决策，只承载交互原语、状态机与输入引擎。
//! This crate makes no visual decisions; it carries interaction
//! primitives, state machines and the input engine only.
//!
//! 模块地图 / Module map:
//! - [`animation`]：弹性/淡入淡出插值器与持续状态 / spring & fade interpolators
//! - [`popup`]：弹层落位、翻转与层级 / popover placement, flipping, z-order
//! - [`input`]：文本编辑引擎（光标/选区/IME/撤销） / text-editing engine
//! - [`behavior`]：焦点/点击/悬停/键盘通用行为 / focus, click, hover, keyboard
//! - [`state`]：树/分割/查看器行为状态机 / tree, split, viewer state machines

pub mod animation;
pub mod behavior;
pub mod input;
pub mod popup;
pub mod state;

/// 行为层初始化：注册编辑动作绑定等全局行为。
/// Behavior-layer initialization: registers editing-action bindings and
/// other global behavior.
///
/// Params：
/// - `cx`（`&mut gpui::App`）：应用上下文 / app context
pub fn init(cx: &mut gpui::App) {
    input::actions::init(cx);
}
