//! 数字字段键盘命令纯映射 / Pure keyboard-command mapping for the number field
//!
//! 本文件不读取 gpui 事件或实体，只把平台无关键名映射为 number-field
//! 命令，便于在无窗口环境中锁定参考前端组件的键盘契约：↑/↓ 单步，
//! PageUp/PageDown 十倍步，Home/End 直达边界。 / This file reads neither
//! gpui events nor entities; it only maps platform-independent key names
//! into number-field commands, making the reference frontend component's
//! keyboard contract testable without a window: ↑/↓ step once,
//! PageUp/PageDown step tenfold, and Home/End jump to the bounds.

/// 数字字段键盘命令 / Number-field keyboard command
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum KeyCommand {
    /// 按步进量倍数步进 / step by a multiple of the step amount
    Step(f64),
    /// 写入下限 / write the lower bound
    Minimum,
    /// 写入上限 / write the upper bound
    Maximum,
}

/// 把 gpui 键名映射为数字字段命令。 / Map a gpui key name onto a
/// number-field command.
///
/// Params：
/// - `key`（`&str`）：平台无关键名 / platform-independent key name
///
/// 返回 / Returns：可识别键的命令；否则 `None` / the command for a
/// recognized key, otherwise `None`
pub(super) fn key_command(key: &str) -> Option<KeyCommand> {
    match key {
        "up" => Some(KeyCommand::Step(1.0)),
        "down" => Some(KeyCommand::Step(-1.0)),
        "pageup" => Some(KeyCommand::Step(10.0)),
        "pagedown" => Some(KeyCommand::Step(-10.0)),
        "home" => Some(KeyCommand::Minimum),
        "end" => Some(KeyCommand::Maximum),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyCommand, key_command};

    /// 参考组件的六键映射必须完整稳定。 / The reference component's
    /// six-key mapping must remain complete and stable.
    #[test]
    fn reference_keyboard_mapping_is_complete() {
        assert_eq!(key_command("up"), Some(KeyCommand::Step(1.0)));
        assert_eq!(key_command("down"), Some(KeyCommand::Step(-1.0)));
        assert_eq!(key_command("pageup"), Some(KeyCommand::Step(10.0)));
        assert_eq!(key_command("pagedown"), Some(KeyCommand::Step(-10.0)));
        assert_eq!(key_command("home"), Some(KeyCommand::Minimum));
        assert_eq!(key_command("end"), Some(KeyCommand::Maximum));
    }

    /// 文本编辑键不得被数字步进语义误吞。 / Text-editing keys must never
    /// be swallowed accidentally by numeric-stepping semantics.
    #[test]
    fn unrelated_keys_are_not_commands() {
        assert_eq!(key_command("left"), None);
        assert_eq!(key_command("right"), None);
        assert_eq!(key_command("backspace"), None);
    }
}
