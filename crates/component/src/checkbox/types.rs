//! 复选框内部类型 / Checkbox internal types
//!
//! 本文件只存放复选框模块共享的回调类型别名，避免配置模型与呈现
//! 层重复书写同一份签名。
//!
//! This file only stores callback type aliases shared by the checkbox
//! module, preventing the configuration model and presentation layer
//! from repeating the same signature.

use gpui::{App, Window};

/// 复选框切换回调类型（出值为目标勾选态；单监听器使用，无需 `Rc` 共享）。
/// Checkbox toggle callback type (emits the target checked state; a
/// single listener consumes it, so no `Rc` sharing is needed).
pub(super) type CheckboxEmitter = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
