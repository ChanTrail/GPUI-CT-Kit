//! 标题栏呈现组件 / Titlebar presentation component
//!
//! [`Titlebar`] 是无边框窗口的完整标题栏：可选图标、标题、空白拖拽区、
//! 双击缩放与右上角窗口控制按钮。组件自身不依赖宿主根视图类型；拖拽
//! 手势状态以 keyed state 存于窗口元素树。
//!
//! [`Titlebar`] is a complete frameless-window titlebar: optional icon,
//! title, blank drag surface, double-click zoom, and top-right window
//! controls. It does not depend on the host root-view type; drag-gesture
//! state is kept in the window element tree as keyed state.

use gpui::prelude::*;
use gpui::{App, ElementId, RenderOnce, SharedString, StyleRefinement, Styled, Window, div};

use crate::theme::ActiveTheme;
use crate::theme::tokens;

use super::config::{
    TitlebarCloseAction, TitlebarControlState, TitlebarControls, TitlebarTitleAlign,
};
use super::controls::{control_metrics, render_controls, render_title_area};
use super::drag::{TitlebarDragState, wire_titlebar_drag};

/// 无边框窗口标题栏。 / Frameless-window titlebar.
///
/// 左侧应用图标与标题、右侧控制按钮，整行提供拖拽手势与双击缩放。图标
/// 尺寸、行高、按钮大小全部来自 `tokens` 的主题参量；最大化/还原图标随
/// `Window::is_maximized` 自动切换。控制按钮为三态模型，参考 ShanaEncoder
/// 等无最大化按钮的窗口可把 maximize 置为
/// [`TitlebarControlState::Hidden`]（双击缩放随之自动关闭）。
///
/// An app icon and title on the left, control buttons on the right, and
/// drag/double-click zoom gestures on the strip. Icon sizes, row height, and
/// button sizes all come from the theme tokens; the maximize/restore glyph
/// follows `Window::is_maximized` automatically. Control buttons follow a
/// tri-state model; windows without a maximize button (ShanaEncoder-style)
/// set maximize to [`TitlebarControlState::Hidden`], which also disables
/// double-click zooming.
///
/// ```ignore
/// Titlebar::new("FFmpegGUI")
///     .icon("icons/clapperboard.svg")
///     .controls(TitlebarControls::default().maximize(TitlebarControlState::Hidden))
/// ```
#[derive(IntoElement)]
pub struct Titlebar {
    /// 根元素 id。 / Root element id.
    id: ElementId,
    /// 标题文字。 / Title text.
    title: SharedString,
    /// 可选应用图标资源路径。 / Optional application icon asset path.
    icon: Option<SharedString>,
    /// 控制按钮配置。 / Control-button configuration.
    controls: TitlebarControls,
    /// 标题对齐方式。 / Title alignment.
    title_align: TitlebarTitleAlign,
    /// 自定义关闭动作。 / Custom close action.
    close_action: Option<TitlebarCloseAction>,
    /// 标题栏高度（基准像素）。 / Titlebar height in base pixels.
    height: f32,
    /// 是否允许空白区拖拽窗口。 / Whether blank space can drag the window.
    draggable: bool,
    /// 是否绘制底部分隔线。 / Whether the bottom hairline is drawn.
    bottom_border: bool,
    /// 外部样式增量。 / External style refinement.
    style: StyleRefinement,
}

impl Titlebar {
    /// 创建标题栏。 / Create a titlebar.
    ///
    /// Params：
    /// - `title`（`impl Into<SharedString>`）：窗口标题 / window title
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: ElementId::from("titlebar"),
            title: title.into(),
            icon: None,
            controls: TitlebarControls::default(),
            title_align: TitlebarTitleAlign::Leading,
            close_action: None,
            height: tokens::TITLEBAR_HEIGHT,
            draggable: true,
            bottom_border: true,
            style: StyleRefinement::default(),
        }
    }

    /// 覆盖根元素 id（同窗口多个标题栏或测试定位时使用）。
    /// Override the root element id (useful with multiple titlebars or in tests).
    ///
    /// Params：
    /// - `id`（`impl Into<ElementId>`）：根元素 id / root element id
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// 设置左侧应用图标资源路径。 / Set the left application-icon asset path.
    ///
    /// Params：
    /// - `icon`（`impl Into<SharedString>`）：SVG 资源路径 / SVG asset path
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 设置控制按钮三态配置。 / Set tri-state control-button configuration.
    ///
    /// Params：
    /// - `controls`（`TitlebarControls`）：按钮配置 / button configuration
    pub fn controls(mut self, controls: TitlebarControls) -> Self {
        self.controls = controls;
        self
    }

    /// 设置标题对齐方式。 / Set title alignment.
    ///
    /// Params：
    /// - `align`（`TitlebarTitleAlign`）：标题对齐变体 / title-alignment variant
    pub fn title_align(mut self, align: TitlebarTitleAlign) -> Self {
        self.title_align = align;
        self
    }

    /// 设置自定义关闭动作；调用方负责决定是否真正关闭窗口。
    /// Set a custom close action; the caller decides whether the window
    /// actually closes.
    ///
    /// Params：
    /// - `action`（`impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static`）：关闭动作 / close action
    pub fn on_close(
        mut self,
        action: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close_action = Some(std::rc::Rc::new(action));
        self
    }

    /// 设置标题栏高度（基准像素）。 / Set titlebar height in base pixels.
    ///
    /// Params：
    /// - `height`（`f32`）：高度 / height
    pub fn height(mut self, height: f32) -> Self {
        // 参考皮肤存在 22px 标题栏；下限须允许该紧凑高度。
        // Reference skins include a 22px titlebar, so the lower bound must permit it.
        self.height = height.clamp(20.0, 72.0);
        self
    }

    /// 设置是否允许空白区拖拽窗口。 / Set whether blank space may drag the window.
    ///
    /// Params：
    /// - `draggable`（`bool`）：是否允许 / whether allowed
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// 设置是否绘制底部分隔线。 / Set whether the bottom hairline is drawn.
    ///
    /// Params：
    /// - `visible`（`bool`）：是否显示 / whether visible
    pub fn bottom_border(mut self, visible: bool) -> Self {
        self.bottom_border = visible;
        self
    }
}

impl Styled for Titlebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Titlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zoomable = self.controls.maximize == TitlebarControlState::Enabled;
        let visible_controls = self.controls.visible_count();
        let metrics = control_metrics(self.height);
        let background = cx.theme().background;
        let border = cx.theme().border;

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .h(tokens::ui_rem(self.height))
            .w_full()
            .flex_none()
            .bg(background)
            .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
            .when(self.bottom_border, |element| {
                element.border_b_1().border_color(border)
            });

        if self.draggable {
            let drag_state =
                window.use_keyed_state((self.id.clone(), "drag-state"), cx, |_window, _cx| {
                    TitlebarDragState { should_move: false }
                });
            root = wire_titlebar_drag(root, drag_state, zoomable);
        }

        root.child(render_title_area(
            self.icon,
            self.title,
            visible_controls,
            cx,
            metrics,
            self.title_align,
        ))
        .child(render_controls(
            self.controls,
            self.close_action,
            window,
            cx,
            metrics,
        ))
        .refine_style(&self.style)
    }
}
