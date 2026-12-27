//! 按钮内部类型 / Button internal types
//!
//! 本文件只存放按钮模块共享的回调类型别名，避免配置模型与呈现层
//! 各自重复书写同一份复杂签名。
//!
//! This file only stores callback type aliases shared by the button
//! module, preventing the configuration model and presentation layer
//! from repeating the same complex signature.

use gpui::{App, ClickEvent, Window};

/// 按钮点击回调类型。 / Button click callback type.
pub(super) type ButtonClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
