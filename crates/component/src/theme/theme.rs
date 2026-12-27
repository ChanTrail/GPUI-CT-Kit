//! 全局主题对象 / Global theme object
//!
//! 对齐 gpui-kit 的主题架构：`Theme` 是进程级全局对象，经
//! `cx.set_global` 装入应用；组件渲染时通过 [`ActiveTheme`] 提供的
//! `cx.theme()` 读取颜色令牌，不再层层透传调色板参数。
//! 主题模式默认跟随系统外观；窗口外观变化时由 [`observe_appearance`]
//! 同步全局并刷新全部窗口。
//!
//! Mirrors gpui-kit's theme architecture: `Theme` is a process-wide
//! global installed with `cx.set_global`; components read color tokens
//! through `cx.theme()` from [`ActiveTheme`] instead of threading a
//! palette parameter through every call. The mode follows the system
//! appearance by default; [`observe_appearance`] syncs the global and
//! refreshes every window when the OS appearance changes.

use gpui::{App, Global, Subscription, WindowAppearance};

use super::color::ThemeColor;
use super::mode::ThemeMode;

/// 进程级全局主题：当前模式 + 已解析颜色令牌。
/// Process-wide global theme: current mode + resolved color tokens.
///
/// 通过 `Deref` 直通 [`ThemeColor`]，组件写 `cx.theme().primary`
/// 即可取色（对齐 gpui-kit 的访问形态）；`colors` 字段为私有，
/// 跨模块取色一律经 `Deref` 而非字段访问。
/// Derefs straight into [`ThemeColor`], so components read colors as
/// `cx.theme().primary` (the same access shape as gpui-kit); the
/// `colors` field is private — cross-module color access always goes
/// through `Deref`, never through the field.
pub struct Theme {
    /// 当前主题模式。 / The active theme mode.
    mode: ThemeMode,
    /// 已解析的颜色令牌组（私有，经 `Deref` 暴露）。
    /// The resolved color token set (private, exposed via `Deref`).
    colors: ThemeColor,
}

impl Global for Theme {}

impl std::ops::Deref for Theme {
    type Target = ThemeColor;

    /// 解引用到颜色令牌组。 / Deref into the color token set.
    fn deref(&self) -> &Self::Target {
        &self.colors
    }
}

impl Theme {
    /// 按模式构造主题。 / Build a theme for a mode.
    ///
    /// Params：
    /// - `mode`（`ThemeMode`）：主题模式 / theme mode
    pub fn new(mode: ThemeMode) -> Self {
        let colors = match mode {
            ThemeMode::Light => ThemeColor::light(),
            ThemeMode::Dark => ThemeColor::dark(),
        };
        Self { mode, colors }
    }

    /// 当前主题模式。 / The current theme mode.
    pub fn mode(&self) -> ThemeMode {
        self.mode
    }

    /// 是否为浅色模式。 / Whether the light mode is active.
    pub fn is_light(&self) -> bool {
        self.mode == ThemeMode::Light
    }

    /// 初始化全局主题：按系统当前外观解析模式并装入应用全局。
    /// 应用启动时必须最先调用一次（对齐 gpui-kit `init` 的约定）。
    /// Initialize the global theme: resolve the mode from the current
    /// system appearance and install it as an app global. Must be called
    /// once first at application startup (same contract as gpui-kit `init`).
    ///
    /// Params：
    /// - `cx`（`&mut App`）：应用上下文 / app context
    pub fn init(cx: &mut App) {
        let mode = ThemeMode::from(cx.window_appearance());
        cx.set_global(Theme::new(mode));
    }

    /// 切换全局主题模式并刷新所有窗口。模式未变化时不做任何事情。
    /// Switch the global theme mode and refresh every window. Does
    /// nothing when the mode is unchanged.
    ///
    /// Params：
    /// - `mode`（`ThemeMode`）：目标主题模式 / target theme mode
    /// - `cx`（`&mut App`）：应用上下文 / app context
    pub fn set_mode(mode: ThemeMode, cx: &mut App) {
        if cx.global::<Theme>().mode == mode {
            return;
        }
        cx.set_global(Theme::new(mode));
        cx.refresh_windows();
    }

    /// 按系统外观同步全局主题（跟随系统语义）；模式未变化时不刷新。
    /// Sync the global theme from the system appearance (follow-system
    /// semantics); no refresh when the mode is unchanged.
    ///
    /// Params：
    /// - `appearance`（`WindowAppearance`）：系统外观 / system appearance
    /// - `cx`（`&mut App`）：应用上下文 / app context
    pub fn sync_system(appearance: WindowAppearance, cx: &mut App) {
        Self::set_mode(ThemeMode::from(appearance), cx);
    }
}

/// 主题访问 trait：为 `App` 提供 `cx.theme()`。
/// Theme access trait providing `cx.theme()` on `App`.
///
/// 对齐 gpui-kit `ActiveTheme`；gpui 的 `Context` / `Window` 渲染闭包
/// 里拿到的 `&mut App`（或解引用后的 `App`）都可直接调用。
/// Mirrors gpui-kit's `ActiveTheme`; the `&mut App` available inside
/// gpui render closures (or anything dereferencing to `App`) can call it
/// directly.
pub trait ActiveTheme {
    /// 读取全局主题。 / Read the global theme.
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    /// 读取全局主题；未初始化时属于调用方错误（panic 对齐 gpui 全局
    /// 语义）。 / Read the global theme; forgetting `Theme::init` is a
    /// caller error (panic matches gpui global semantics).
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

/// 订阅窗口外观变化：把系统外观同步进全局主题并刷新所有窗口，
/// 返回的 [`Subscription`] 必须由根视图持有保活。
/// 与旧实现的差别：旧方案每个窗口独立解析自己的调色板；新方案
/// 写全局——任意窗口感知到变化后，全部窗口统一切换。
/// Subscribe to window appearance changes: sync the system appearance
/// into the global theme and refresh all windows; the returned
/// [`Subscription`] must be kept alive by the root view.
/// Unlike the old design where every window resolved its own palette,
/// this writes the global — once any window observes the change, every
/// window switches together.
///
/// Params：
/// - `window`（`&mut gpui::Window`）：窗口上下文 / window context
/// - `cx`（`&mut gpui::Context<V>`）：视图上下文（订阅/保活需要） / view context (subscription/keepalive)
pub fn observe_appearance<V: 'static>(
    window: &mut gpui::Window,
    cx: &mut gpui::Context<V>,
) -> Subscription {
    cx.observe_window_appearance(window, |_view, window, cx| {
        Theme::sync_system(window.appearance(), cx);
    })
}
