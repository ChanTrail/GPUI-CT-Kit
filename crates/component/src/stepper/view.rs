//! 步进器呈现（[`gpui::RenderOnce`]）/ Stepper presentation
//! ([`gpui::RenderOnce`])
//!
//! **一体成型**：`[−][输入][+]` 三段共处于单一圆角边框内，段间细
//! 分隔线。曾经的失败教训已全部内化为本实现的纪律：端部按钮圆角
//! 匹配外框弧度（hover 色块不脱节）、中段输入高度精确对齐内高
//! （不挤压成型）、外框统一背景（borderless 中段透明有底）。居中
//! 由 GPUI-CT 元素兼容层的 styled text_align 路径承载（vendor 层根治，
//! 逐帧稳定）。 / **One-mold form**: `[−][input][+]` — three segments
//! inside a single rounded border with thin dividers. The earlier
//! failures are now internalized as this implementation's discipline:
//! end buttons' corners match the frame arc (no detached hover
//! blocks), the middle input's height pins exactly to the inner
//! height (no crushing), and the frame carries a unified background
//! (the transparent borderless middle has a base). Centering rides
//! the corrected styled text_align path (root-fixed in the vendor,
//! stable frame by frame).

use gpui::{Entity, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::input::Input;
use crate::theme::tokens::ui_rem;
use crate::theme::{ActiveTheme, Sizable, ThemeColor};

use super::state::StepperState;

/// 外框圆角（基准像素）/ frame corner radius (base pixels)
const FRAME_RADIUS: f32 = 6.0;

/// 步进器组件（实体绑定态）/ Stepper component (entity-bound)
///
/// 高 28px——与子窗体按钮/输入框体系同高。 / 28px high — level with
/// the child-window button/input system.
#[derive(gpui::IntoElement)]
pub struct Stepper {
    /// 状态实体 / state entity
    state: Entity<StepperState>,
    /// 元素 id 前缀（同屏多实例的 hitbox 区分——静态 id 会冲突）/
    /// element id prefix (hitbox discrimination among coexisting
    /// instances — static ids would collide)
    id_prefix: &'static str,
}

impl Stepper {
    /// 构造步进器 / Construct the stepper
    ///
    /// Params：
    /// - `state`：`&Entity<StepperState>` 状态实体 / state entity
    /// - `id_prefix`：&'static str 元素 id 前缀（调用方保证同屏唯一）/
    ///   element id prefix (the caller guarantees on-screen uniqueness)
    ///
    /// 返回 / Returns：组件实例 / the component instance
    pub fn new(state: &Entity<StepperState>, id_prefix: &'static str) -> Self {
        Self {
            state: state.clone(),
            id_prefix,
        }
    }
}

/// 渲染一侧步进按钮（减/加共用——一体成型的端段：端部圆角匹配
/// 外框弧度，禁用态淡色无 hover）/ Render one side stepper button
/// (shared by minus/plus — the one-mold end segment: outer corners
/// match the frame arc, disabled renders muted without hover)
///
/// Params：
/// - `id`：SharedString 元素 id（hitbox 区分）/ element id (hitbox
///   discrimination)
/// - `glyph`：&'static str 符号文本（− / +）/ glyph text (− / +)
/// - `enabled`（bool）：是否可用 / whether the button is enabled
/// - `state`：`Entity<StepperState>` 状态实体 / state entity
/// - `increment`（bool）：true 为加（右端）、false 为减（左端）/
///   true for increment (right end), false for decrement (left end)
/// - `colors`：&ThemeColor 主题色 / theme colors
///
/// 返回 / Returns：按钮元素 / the button element
fn side_button(
    id: SharedString,
    glyph: &'static str,
    enabled: bool,
    state: Entity<StepperState>,
    increment: bool,
    colors: &ThemeColor,
) -> gpui::Stateful<gpui::Div> {
    // 端部圆角匹配外框弧度（外圆角−1px 边框≈内圆角）——左按钮圆
    // 左角、右按钮圆右角，hover 色块与一体成型弧度连贯 / the end
    // corners match the frame arc (outer radius − 1px border ≈ inner
    // radius) — left button rounds its left corners, right button its
    // right ones, keeping the hover block continuous with the
    // one-mold arc
    let inner_radius = ui_rem(FRAME_RADIUS - 1.0);
    let mut button = div()
        .id(id)
        .w(px(28.0))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .text_color(if enabled {
            colors.foreground
        } else {
            colors.muted_foreground
        })
        .child(glyph);
    button = if increment {
        button.rounded_tr(inner_radius).rounded_br(inner_radius)
    } else {
        button.rounded_tl(inner_radius).rounded_bl(inner_radius)
    };
    if enabled {
        button = button
            .cursor_pointer()
            .hover(|style| style.bg(colors.accent))
            .on_click(move |_event, _window, cx| {
                state.update(cx, |state, cx| {
                    if increment {
                        state.increment(cx);
                    } else {
                        state.decrement(cx);
                    }
                });
            });
    }
    button
}

impl RenderOnce for Stepper {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let colors = cx.theme();
        let snapshot = self.state.read(cx);
        let can_decrement = snapshot.can_decrement();
        let can_increment = snapshot.can_increment();
        let input = snapshot.input().clone();

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(28.0))
            // 一体成型外框：统一边框/圆角/背景，overflow 裁剪保证
            // 端段 hover 色块不越界 / the one-mold frame: unified
            // border, radius and background, with overflow clipping
            // keeping the end segments' hover blocks inside
            .border_1()
            .border_color(colors.border)
            .rounded(ui_rem(FRAME_RADIUS))
            .bg(colors.background)
            .overflow_hidden()
            .child(side_button(
                SharedString::from(format!("{}-minus", self.id_prefix)),
                "−",
                can_decrement,
                self.state.clone(),
                false,
                colors,
            ))
            // 段间分隔线 / inter-segment divider
            .child(div().w(px(1.0)).h_full().bg(colors.border))
            // 数字输入中段：borderless 嵌入（边框/圆角/背景让位外框），
            // 居中由 vendor 修正后的 text_align 路径承载；高度精确对齐
            // 内高（28−2 边框）——缺省 Medium 41px 会挤压成型 / the
            // numeric input segment: borderless embedding (border,
            // radius and background yield to the frame), centered via
            // the vendor-corrected text_align path; the height pins to
            // the inner height (28−2 borders) — the default Medium
            // 41px would crush the mold
            .child(
                Input::new(&input)
                    .borderless()
                    .text_center()
                    .with_size(px(26.0))
                    .w(px(48.0)),
            )
            .child(div().w(px(1.0)).h_full().bg(colors.border))
            .child(side_button(
                SharedString::from(format!("{}-plus", self.id_prefix)),
                "+",
                can_increment,
                self.state.clone(),
                true,
                colors,
            ))
    }
}
