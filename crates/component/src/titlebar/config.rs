//! 标题栏配置类型 / Titlebar configuration types
//!
//! 控制按钮使用三态模型：启用、置灰占位、隐藏。最大化按钮的状态同时
//! 决定标题栏空白处双击是否缩放窗口。
//!
//! Control buttons use a tri-state model: enabled, greyed placeholder,
//! or hidden. The maximize button state also decides whether double-clicking
//! blank titlebar space zooms the window.
//!
//! 参考 ShanaEncoder 等只有最小化/关闭按钮的应用：把 `maximize` 置为
//! [`TitlebarControlState::Hidden`] 即可（双击缩放随之自动关闭）。
//! For applications like ShanaEncoder that only show minimize/close:
//! set `maximize` to [`TitlebarControlState::Hidden`] (double-click
//! zooming turns itself off automatically).

use std::rc::Rc;

use gpui::{App, ClickEvent, Window};

/// 标题文本对齐方式。 / Title-text alignment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitlebarTitleAlign {
    /// 左对齐（普通桌面应用默认）。 / Leading alignment (regular desktop default).
    #[default]
    Leading,
    /// 相对整个窗口宽度居中（ShanaEncoder 皮肤风格）。 / Centered across the whole window (ShanaEncoder skin style).
    Center,
}

/// 单个窗口控制按钮状态。 / State of one window control button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitlebarControlState {
    /// 启用：正常渲染且可点击。 / Enabled: rendered normally and clickable.
    #[default]
    Enabled,
    /// 置灰：保留占位但不响应交互。 / Greyed: keeps its slot but does not interact.
    Greyed,
    /// 隐藏：不渲染也不占位。 / Hidden: neither rendered nor reserved.
    Hidden,
}

/// 窗口控制按钮组。 / Window control-button group.
///
/// 默认三键全部启用（含最大化）；无最大化按钮的窗口（参考
/// ShanaEncoder 只留最小化/关闭）经链式配置隐藏：
/// The default enables all three buttons (including maximize); windows
/// without a maximize button (ShanaEncoder-style minimize/close only)
/// hide it fluently:
///
/// ```ignore
/// TitlebarControls::default().maximize(TitlebarControlState::Hidden)
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TitlebarControls {
    /// 最小化按钮。 / Minimize button.
    pub minimize: TitlebarControlState,
    /// 最大化/还原按钮。 / Maximize/restore button.
    pub maximize: TitlebarControlState,
    /// 关闭按钮。 / Close button.
    pub close: TitlebarControlState,
}

impl TitlebarControls {
    /// 设置最小化按钮状态。 / Set the minimize-button state.
    ///
    /// Params：
    /// - `state`（`TitlebarControlState`）：按钮状态 / button state
    pub fn minimize(mut self, state: TitlebarControlState) -> Self {
        self.minimize = state;
        self
    }

    /// 设置最大化按钮状态。 / Set the maximize-button state.
    ///
    /// Params：
    /// - `state`（`TitlebarControlState`）：按钮状态 / button state
    pub fn maximize(mut self, state: TitlebarControlState) -> Self {
        self.maximize = state;
        self
    }

    /// 设置关闭按钮状态。 / Set the close-button state.
    ///
    /// Params：
    /// - `state`（`TitlebarControlState`）：按钮状态 / button state
    pub fn close(mut self, state: TitlebarControlState) -> Self {
        self.close = state;
        self
    }

    /// 可见按钮数量（置灰仍占位，隐藏不计）。 / Number of visible buttons
    /// (greyed still occupies a slot; hidden does not).
    pub(crate) fn visible_count(&self) -> usize {
        [self.minimize, self.maximize, self.close]
            .into_iter()
            .filter(|state| *state != TitlebarControlState::Hidden)
            .count()
    }
}

/// 自定义关闭动作。 / Custom close action.
pub type TitlebarCloseAction = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[cfg(test)]
mod tests {
    use super::{TitlebarControlState, TitlebarControls};

    /// 验证隐藏不占位而置灰仍占位的可见数量语义。
    /// Verify visible-count semantics: hidden reserves nothing, greyed does.
    #[test]
    fn visible_count_excludes_only_hidden() {
        let controls = TitlebarControls::default()
            .minimize(TitlebarControlState::Hidden)
            .maximize(TitlebarControlState::Greyed)
            .close(TitlebarControlState::Enabled);
        assert_eq!(controls.visible_count(), 2);
    }

    /// 验证默认配置三键全部启用（含最大化，无最大化按钮的窗口须显式隐藏）。
    /// Verify the default configuration enables all three buttons
    /// (including maximize — maximize-less windows must hide it explicitly).
    #[test]
    fn default_enables_all_three() {
        let controls = TitlebarControls::default();
        assert_eq!(controls.minimize, TitlebarControlState::Enabled);
        assert_eq!(controls.maximize, TitlebarControlState::Enabled);
        assert_eq!(controls.close, TitlebarControlState::Enabled);
        assert_eq!(controls.visible_count(), 3);
    }

    /// 验证 ShanaEncoder 风格配置（隐藏最大化）只剩两键占位。
    /// Verify the ShanaEncoder-style configuration (hidden maximize)
    /// reserves only two slots.
    #[test]
    fn shana_style_hides_maximize() {
        let controls = TitlebarControls::default().maximize(TitlebarControlState::Hidden);
        assert_eq!(controls.maximize, TitlebarControlState::Hidden);
        assert_eq!(controls.visible_count(), 2);
    }
}
