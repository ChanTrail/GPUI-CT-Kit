//! 浮点微调框呈现（[`gpui::RenderOnce`]）/ Spinbox presentation
//! ([`gpui::RenderOnce`])
//!
//! **形态**：`[输入框][▲/▼]`——输入框居左占宽，右侧窄条内垂直
//! 堆叠上下两个半高箭头按钮（经典 spinbox 惯例，与步进器的水平
//! 三段形态分野）。一体成型纪律与步进器同源：单一圆角边框承载
//! 全部段、段间细分隔线、端部圆角匹配外框弧度、overflow 裁剪
//! 保证箭头 hover 色块不越界。 / **Shape**: `[input][▲/▼]` — the
//! input occupies the width on the left while two half-height arrow
//! buttons stack vertically inside a narrow strip on the right (the
//! classic spinbox convention, diverging from the stepper's horizontal
//! three-segment shape). The one-mold discipline descends from the
//! stepper: a single rounded frame carries every segment, thin
//! dividers separate them, end corners match the frame arc, and
//! overflow clipping keeps the arrow hover blocks inside.

use gpui::{Entity, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::input::Input;
use crate::theme::tokens::ui_rem;
use crate::theme::{ActiveTheme, Disableable, Sizable, ThemeColor};

use super::state::SpinboxState;

/// 外框圆角（基准像素）/ frame corner radius (base pixels)
const FRAME_RADIUS: f32 = 6.0;
/// 组件高度（基准像素——与子窗体按钮/输入体系同高）/ component
/// height (base pixels — level with the child-window button/input system)
const SPINBOX_HEIGHT: f32 = 28.0;
/// 箭头条宽度（基准像素——垂直双按钮的窄条）/ arrow-strip width
/// (base pixels — the narrow strip of vertical twin buttons)
const ARROW_STRIP_WIDTH: f32 = 18.0;

/// 浮点微调框组件（实体绑定态）/ Spinbox component (entity-bound)
#[derive(gpui::IntoElement)]
pub struct Spinbox {
    /// 状态实体 / state entity
    state: Entity<SpinboxState>,
    /// 元素 id 前缀（同屏多实例的 hitbox 区分——静态 id 会冲突）/
    /// element id prefix (hitbox discrimination among coexisting
    /// instances — static ids would collide)
    id_prefix: &'static str,
    /// 输入区宽度（基准像素——调用方按数值幅度给定；默认 72px 容纳
    /// "-999.99" 幅度的两位小数）/ input width in base pixels (the
    /// caller sizes it by numeric magnitude; defaults to 72px holding
    /// two-decimal magnitudes like "-999.99")
    input_width: f32,
    /// 渲染期禁用态（禁用直输与箭头交互）/ render-time disabled
    /// state (blocks both typing and arrow interaction)
    pub(crate) disabled: bool,
}

impl Spinbox {
    /// 构造微调框 / Construct the spinbox
    ///
    /// Params：
    /// - `state`：`&Entity<SpinboxState>` 状态实体 / state entity
    /// - `id_prefix`：&'static str 元素 id 前缀（调用方保证同屏唯一）/
    ///   element id prefix (the caller guarantees on-screen uniqueness)
    ///
    /// 返回 / Returns：组件实例 / the component instance
    pub fn new(state: &Entity<SpinboxState>, id_prefix: &'static str) -> Self {
        Self {
            state: state.clone(),
            id_prefix,
            input_width: 72.0,
            disabled: false,
        }
    }

    /// 链式设置输入区宽度（基准像素）/ Fluent setter for the input
    /// width in base pixels
    ///
    /// Params：
    /// - `width`（f32）：宽度 / width
    ///
    /// 返回 / Returns：组件自身 / the component itself
    pub fn w(mut self, width: f32) -> Self {
        self.input_width = width;
        self
    }
}

/// 渲染一枚箭头按钮（上下共用——半高段：上半圆右上角、下半圆右
/// 下角，禁用态淡色无 hover）/ Render one arrow button (shared by
/// up/down — the half-height segment: the upper rounds the top-right
/// corner, the lower the bottom-right; disabled renders muted without
/// hover)
///
/// Params：
/// - `id`：SharedString 元素 id（hitbox 区分）/ element id (hitbox
///   discrimination)
/// - `upper`（bool）：true 为上箭头（右上角圆角）、false 为下箭头
///   （右下角圆角）/ true for the up arrow (top-right corner), false
///   for down (bottom-right)
/// - `enabled`（bool）：是否可用 / whether the button is enabled
/// - `state`：`Entity<SpinboxState>` 状态实体 / state entity
/// - `colors`：&ThemeColor 主题色 / theme colors
///
/// 返回 / Returns：按钮元素 / the button element
fn arrow_button(
    id: SharedString,
    upper: bool,
    enabled: bool,
    state: Entity<SpinboxState>,
    colors: &ThemeColor,
) -> gpui::Stateful<gpui::Div> {
    // 端部圆角匹配外框弧度（外圆角−1px 边框≈内圆角）——上箭头圆
    // 右上角、下箭头圆右下角，hover 色块与一体成型弧度连贯 / the
    // end corners match the frame arc (outer radius − 1px border ≈
    // inner radius) — the up arrow rounds the top-right, the down
    // arrow the bottom-right, keeping the hover block continuous with
    // the one-mold arc
    let inner_radius = ui_rem(FRAME_RADIUS - 1.0);
    // 箭头字形：▲▼ 小三角（unicode 几何图形——无图标资产依赖；
    // 视觉尺寸由 text_xs 收敛）/ arrow glyphs: ▲▼ small triangles
    // (unicode geometric shapes — no icon-asset dependency; the visual
    // size converges via text_xs)
    let glyph = if upper { "▲" } else { "▼" };
    let mut button = div()
        .id(id)
        .w_full()
        .flex_1()
        .min_h_0()
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(if enabled {
            colors.foreground
        } else {
            colors.muted_foreground
        })
        .child(glyph);
    button = if upper {
        button.rounded_tr(inner_radius)
    } else {
        button.rounded_br(inner_radius)
    };
    if enabled {
        button = button
            .cursor_pointer()
            .hover(|style| style.bg(colors.accent))
            .on_click(move |_event, _window, cx| {
                state.update(cx, |state, cx| {
                    if upper {
                        state.increment(cx);
                    } else {
                        state.decrement(cx);
                    }
                });
            });
    }
    button
}

impl RenderOnce for Spinbox {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let colors = cx.theme();
        let snapshot = self.state.read(cx);
        let disabled = self.disabled;
        let can_decrement = !disabled && snapshot.can_decrement();
        let can_increment = !disabled && snapshot.can_increment();
        let input = snapshot.input().clone();

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(SPINBOX_HEIGHT))
            // 一体成型外框：统一边框/圆角/背景，overflow 裁剪保证
            // 箭头段 hover 色块不越界 / the one-mold frame: unified
            // border, radius and background, with overflow clipping
            // keeping the arrow segments' hover blocks inside
            .border_1()
            .border_color(colors.border)
            .rounded(ui_rem(FRAME_RADIUS))
            .bg(colors.background)
            .overflow_hidden()
            // 数字输入主段：borderless 嵌入（边框/圆角/背景让位外框），
            // 高度精确对齐内高（28−2 边框）/ the numeric input segment:
            // borderless embedding (border, radius and background yield
            // to the frame), the height pins to the inner height (28−2
            // borders)
            .child(
                Input::new(&input)
                    .borderless()
                    .with_size(px(SPINBOX_HEIGHT - 2.0))
                    .disabled(disabled)
                    .w(px(self.input_width)),
            )
            // 段间分隔线 / inter-segment divider
            .child(div().w(px(1.0)).h_full().bg(colors.border))
            // 箭头窄条：垂直堆叠上下两个半高按钮，中间水平分隔线 /
            // the arrow strip: two half-height buttons stack vertically
            // with a horizontal divider between them
            .child(
                div()
                    .w(px(ARROW_STRIP_WIDTH))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(arrow_button(
                        SharedString::from(format!("{}-up", self.id_prefix)),
                        true,
                        can_increment,
                        self.state.clone(),
                        colors,
                    ))
                    .child(div().h(px(1.0)).w_full().flex_none().bg(colors.border))
                    .child(arrow_button(
                        SharedString::from(format!("{}-down", self.id_prefix)),
                        false,
                        can_decrement,
                        self.state.clone(),
                        colors,
                    )),
            )
    }
}
