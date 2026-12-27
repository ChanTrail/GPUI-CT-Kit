//! 主题模式 / Theme mode
//!
//! 应用支持的明暗主题模式及其与系统窗口外观的映射。单独成文件
//! 以便模式语义（而非主题对象本身）的变化只影响这个小模块。
//!
//! The light/dark theme modes supported by the app and their mapping
//! from the OS window appearance. Kept in its own small file so changes
//! to mode semantics (rather than the theme object itself) stay local.

use gpui::WindowAppearance;

/// 应用支持的主题模式。 / Theme modes supported by the app.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ThemeMode {
    /// 浅色。 / Light.
    Light,
    /// 深色。 / Dark.
    #[default]
    Dark,
}

impl From<WindowAppearance> for ThemeMode {
    /// 将系统窗口外观映射为主题模式（跟随系统）。
    /// Map the OS window appearance to a theme mode (follow system).
    ///
    /// Params：
    /// - `appearance`（`WindowAppearance`）：系统外观（亮/暗） / system appearance (light/dark)
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ThemeMode;
    use gpui::WindowAppearance;

    /// 验证系统外观到主题模式的映射覆盖全部四档。
    /// Verify the appearance-to-mode mapping covers all four steps.
    #[test]
    fn appearance_maps_to_mode() {
        assert_eq!(ThemeMode::from(WindowAppearance::Light), ThemeMode::Light);
        assert_eq!(
            ThemeMode::from(WindowAppearance::VibrantLight),
            ThemeMode::Light
        );
        assert_eq!(ThemeMode::from(WindowAppearance::Dark), ThemeMode::Dark);
        assert_eq!(
            ThemeMode::from(WindowAppearance::VibrantDark),
            ThemeMode::Dark
        );
    }

    /// 验证默认模式为深色（参考实现的默认观感）。
    /// Verify the default mode is dark (the reference look).
    #[test]
    fn default_mode_is_dark() {
        assert_eq!(ThemeMode::default(), ThemeMode::Dark);
    }
}
