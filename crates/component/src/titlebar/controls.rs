//! 标题栏窗口控制按钮 / Titlebar window-control buttons
//!
//! 右上角最小化、最大化/还原与关闭按钮。视觉采用 ghost 图标按钮：
//! 普通按钮悬停 accent，关闭按钮悬停 destructive；置灰按钮保留占位但
//! 不注册悬停与点击。图标字节编译期内嵌（见 `icons.rs`），经
//! [`gpui::Svg::data`] 直接渲染，不依赖资产系统注册。
//!
//! Top-right minimize, maximize/restore, and close buttons. Their visuals
//! follow ghost icon buttons: normal buttons hover with accent, close
//! hovers with destructive; greyed buttons keep their slot but register
//! neither hover nor click. Icon bytes are embedded at compile time (see
//! `icons.rs`) and rendered directly through [`gpui::Svg::data`] — no
//! asset-system registration needed.

use gpui::prelude::*;
use gpui::{App, ClickEvent, MouseButton, SharedString, Window, WindowControlArea, div, svg};

use crate::theme::ActiveTheme;
use crate::theme::tokens;

use super::config::{
    TitlebarCloseAction, TitlebarControlState, TitlebarControls, TitlebarTitleAlign,
};
use super::icons::{
    TITLEBAR_ICON_CLOSE, TITLEBAR_ICON_MINUS, TITLEBAR_ICON_RESTORE, TITLEBAR_ICON_SQUARE,
};

/// 标题栏控制区几何度量。 / Titlebar control-area geometry metrics.
///
/// 紧凑档对齐 ShanaEncoder 的 25×20 按钮与 22px 标题栏；标准档继续使用
/// 通用主题令牌。按高度派生而不是让调用方复制样式，符合变体化组件设计。
/// The compact step matches ShanaEncoder's 25×20 buttons inside a 22px
/// titlebar; the standard step keeps the shared theme tokens. Deriving the
/// step from height avoids copied caller-side styles and fits the variant
/// component design.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ControlMetrics {
    /// 按钮宽度。 / Button width.
    pub width: f32,
    /// 普通图标尺寸。 / Normal icon size.
    pub icon_size: f32,
    /// 最大化图标尺寸。 / Maximize icon size.
    pub max_icon_size: f32,
    /// 按钮间距。 / Button gap.
    pub gap: f32,
    /// 控制组右侧内边距。 / Right padding of the control group.
    pub padding_x: f32,
}

/// 按标题栏高度解析控制区度量。 / Resolve control-area metrics from titlebar height.
///
/// Params：
/// - `titlebar_height`（`f32`）：标题栏高度（基准像素） / titlebar height in base pixels
pub(crate) fn control_metrics(titlebar_height: f32) -> ControlMetrics {
    // Windows 标准 caption 按钮：矩形铺满标题栏整高、无圆角、无间距。 / Windows-standard caption buttons: full-height rectangles, no rounding, no gaps.
    if titlebar_height <= 24.0 {
        ControlMetrics {
            width: 34.0,
            icon_size: 12.0,
            max_icon_size: 11.0,
            gap: 0.0,
            padding_x: 0.0,
        }
    } else {
        ControlMetrics {
            width: 46.0,
            icon_size: tokens::TITLEBAR_WINDOW_ICON_SIZE,
            max_icon_size: tokens::TITLEBAR_WINDOW_MAX_ICON_SIZE,
            gap: 0.0,
            padding_x: 0.0,
        }
    }
}

/// 渲染右上角控制按钮组。 / Render the top-right control-button group.
///
/// Params：
/// - `controls`（`TitlebarControls`）：按钮三态配置 / tri-state button configuration
/// - `close_action`（`Option<TitlebarCloseAction>`）：自定义关闭动作 / custom close action
/// - `window`（`&mut Window`）：窗口上下文（读取最大化状态） / window context (for maximized state)
/// - `cx`（`&mut App`）：应用上下文 / app context
/// - `metrics`（`ControlMetrics`）：控制区几何度量 / control-area geometry metrics
pub(crate) fn render_controls(
    controls: TitlebarControls,
    close_action: Option<TitlebarCloseAction>,
    window: &mut Window,
    cx: &mut App,
    metrics: ControlMetrics,
) -> gpui::Div {
    let zoom_icon = if window.is_maximized() {
        TITLEBAR_ICON_RESTORE
    } else {
        TITLEBAR_ICON_SQUARE
    };
    let mut group = div()
        .absolute()
        .top_0()
        .right_0()
        .h_full()
        .flex()
        .items_center()
        .gap(tokens::ui_rem(metrics.gap))
        .pr(tokens::ui_rem(metrics.padding_x))
        .on_mouse_down(MouseButton::Left, |_, _window, cx| {
            cx.stop_propagation();
        });

    if controls.minimize != TitlebarControlState::Hidden {
        let greyed = controls.minimize == TitlebarControlState::Greyed;
        let button = control_button(
            "titlebar-minimize",
            TITLEBAR_ICON_MINUS,
            metrics.icon_size,
            false,
            greyed,
            cx,
            metrics,
        );
        group = group.child(if greyed {
            button
        } else {
            button
                .window_control_area(WindowControlArea::Min)
                .on_click(|_, window, cx| {
                    cx.stop_propagation();
                    window.minimize_window();
                })
        });
    }

    if controls.maximize != TitlebarControlState::Hidden {
        let greyed = controls.maximize == TitlebarControlState::Greyed;
        let button = control_button(
            "titlebar-maximize",
            zoom_icon,
            metrics.max_icon_size,
            false,
            greyed,
            cx,
            metrics,
        );
        group = group.child(if greyed {
            button
        } else {
            button
                .window_control_area(WindowControlArea::Max)
                .on_click(|_, window, cx| {
                    cx.stop_propagation();
                    window.zoom_window();
                })
        });
    }

    if controls.close != TitlebarControlState::Hidden {
        let greyed = controls.close == TitlebarControlState::Greyed;
        let button = control_button(
            "titlebar-close",
            TITLEBAR_ICON_CLOSE,
            metrics.icon_size,
            true,
            greyed,
            cx,
            metrics,
        );
        group = group.child(if greyed {
            button
        } else if let Some(action) = close_action {
            button
                .window_control_area(WindowControlArea::Close)
                .on_click(move |event: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    action(event, window, cx);
                })
        } else {
            button
                .window_control_area(WindowControlArea::Close)
                .on_click(|_, window, cx| {
                    cx.stop_propagation();
                    window.remove_window();
                })
        });
    }

    group
}

/// 构造单个 ghost 控制按钮。 / Build one ghost control button.
///
/// Params：
/// - `id`（`&'static str`）：元素 id / element id
/// - `icon`（`&'static [u8]`）：内嵌 SVG 字节 / embedded SVG bytes
/// - `icon_size`（`f32`）：图标基准尺寸 / base icon size
/// - `destructive`（`bool`）：是否危险样式 / whether destructive styled
/// - `greyed`（`bool`）：是否置灰禁用 / whether greyed/disabled
/// - `cx`（`&mut App`）：应用上下文 / app context
/// - `metrics`（`ControlMetrics`）：按钮几何度量 / button geometry metrics
fn control_button(
    id: &'static str,
    icon: &'static [u8],
    icon_size: f32,
    destructive: bool,
    greyed: bool,
    cx: &mut App,
    metrics: ControlMetrics,
) -> gpui::Stateful<gpui::Div> {
    let theme = cx.theme();
    let (hover_bg, hover_fg, active_bg) = if destructive {
        (
            theme.destructive,
            theme.destructive_foreground,
            theme.button_danger_active,
        )
    } else {
        (
            theme.accent,
            theme.accent_foreground,
            theme.button_ghost_active,
        )
    };
    let mut foreground = theme.muted_foreground;
    if greyed {
        foreground.a *= 0.35;
    }
    let base = div()
        .id(id)
        .w(tokens::ui_rem(metrics.width))
        // 高度跟随控制组撑满可视标题栏（h_full），而不是显式标题栏高度——
        // 标题栏底边框占用 1px 后内容区比名义高度矮，显式高度会让按钮溢出并
        // 使图标视觉中心偏移。 / Height follows the control group filling the
        // visible titlebar (h_full) instead of the explicit titlebar height —
        // the 1px bottom border shrinks the content box below the nominal
        // height, and an explicit height overflows it and shifts the glyph's
        // visual center.
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        // Windows 标准 caption 按钮为直角矩形，不使用圆角。 / Windows-standard caption buttons are sharp rectangles without rounding.
        .text_color(foreground)
        .on_mouse_move(|_, _window, cx| cx.stop_propagation())
        .child(svg().data(icon).size(tokens::ui_rem(icon_size)))
        .on_mouse_down(MouseButton::Left, |_, window, _cx| {
            // 阻止标题栏把按钮按下识别成窗口拖拽起点。
            // Prevent the titlebar from treating a button press as a drag start.
            window.prevent_default();
        });
    if greyed {
        base
    } else {
        base.hover(move |style| style.cursor_default().bg(hover_bg).text_color(hover_fg))
            .active(move |style| style.bg(active_bg))
    }
}

/// 标题区元素。 / Title-area element.
///
/// Params：
/// - `icon`（`Option<SharedString>`）：可选应用图标路径 / optional application icon path
/// - `title`（`SharedString`）：标题 / title
/// - `visible_controls`（`usize`）：可见控制按钮数 / visible control count
/// - `cx`（`&mut App`）：应用上下文 / app context
/// - `metrics`（`ControlMetrics`）：控制区几何度量 / control-area geometry metrics
/// - `align`（`TitlebarTitleAlign`）：标题对齐变体 / title-alignment variant
pub(crate) fn render_title_area(
    icon: Option<SharedString>,
    title: SharedString,
    visible_controls: usize,
    cx: &mut App,
    metrics: ControlMetrics,
    align: TitlebarTitleAlign,
) -> gpui::Div {
    // 为右侧按钮组预留宽度：按钮 + 间距 + 组内边距。
    // Reserve width for the controls: buttons + gaps + group padding.
    let count = visible_controls as f32;
    let controls_width = count.mul_add(
        metrics.width,
        (count.max(1.0) - 1.0).max(0.0) * metrics.gap + metrics.padding_x,
    );
    let base = div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .gap(tokens::ui_rem(8.0));
    let mut area = match align {
        TitlebarTitleAlign::Leading => base
            .pl(tokens::ui_rem(tokens::TITLEBAR_PADDING_X))
            .pr(tokens::ui_rem(controls_width)),
        // 居中模式在左右对称预留控制区宽度，使标题相对整个窗口而不是剩余空间居中。
        // Center mode reserves the control width symmetrically so the title centers
        // against the whole window rather than the remaining space.
        TitlebarTitleAlign::Center => base.justify_center().px(tokens::ui_rem(controls_width)),
    };
    if let Some(icon) = icon {
        area = area.child(
            svg()
                .path(icon)
                .size(tokens::ui_rem(tokens::TITLEBAR_LOGO_SIZE))
                .text_color(cx.theme().foreground),
        );
    }
    area.child(
        div()
            .text_size(tokens::ui_rem(tokens::TEXT_TITLE_SIZE))
            .font_weight(tokens::TEXT_WEIGHT_MEDIUM)
            .text_color(cx.theme().foreground)
            .overflow_hidden()
            .whitespace_nowrap()
            .child(title),
    )
}
