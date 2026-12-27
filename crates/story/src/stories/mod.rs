//! 组件故事集 / Component stories
//!
//! 每个文件一个组件的故事视图。故事是普通 GPUI 视图：自建自持有的
//! 状态实体、呈现变体/尺寸/状态矩阵。注册表聚合于 [`all_stories`]。
//! One story view per component per file. Stories are ordinary GPUI
//! views: they build and own their state entities and present the
//! variant/size/state matrix. The registry aggregates in [`all_stories`].

use gpui::{AnyView, App, IntoElement, ParentElement, Styled, Window, div, prelude::*};
use gpui_ct_kit::component::ActiveTheme;

use crate::story::StoryEntry;

pub mod button_story;
pub mod checkbox_story;
pub mod empty_state_story;
pub mod input_story;
pub mod misc_story;
pub mod number_story;
pub mod progress_story;
pub mod select_story;
pub mod split_story;
pub mod tree_story;

/// 故事节标题：小组件矩阵的分区标题。 / Story section title: partitions
/// the small-component matrix.
///
/// Params：
/// - `title`（`&'static str`）：节标题 / section title
pub(crate) fn section(title: &'static str) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(title)
}

/// 行容器：横向排列、换行、统一间距。 / Row container: horizontal,
/// wrapping, uniform gaps.
pub(crate) fn row() -> gpui::Div {
    div().flex().flex_wrap().items_center().gap_3()
}

/// 故事页容器：纵向分节。 / Story page container: vertical sections.
pub(crate) fn page() -> gpui::Div {
    div().flex().flex_col().gap_4().size_full()
}

/// 画廊全部故事（侧栏顺序）。 / All gallery stories (sidebar order).
pub fn all_stories() -> Vec<StoryEntry> {
    vec![
        StoryEntry {
            name: "Button".into(),
            factory: button_story::create,
        },
        StoryEntry {
            name: "Checkbox".into(),
            factory: checkbox_story::create,
        },
        StoryEntry {
            name: "Input".into(),
            factory: input_story::create,
        },
        StoryEntry {
            name: "Select".into(),
            factory: select_story::create,
        },
        StoryEntry {
            name: "Number Fields".into(),
            factory: number_story::create,
        },
        StoryEntry {
            name: "Progress".into(),
            factory: progress_story::create,
        },
        StoryEntry {
            name: "Empty State".into(),
            factory: empty_state_story::create,
        },
        StoryEntry {
            name: "Tree List".into(),
            factory: tree_story::create,
        },
        StoryEntry {
            name: "Split".into(),
            factory: split_story::create,
        },
        StoryEntry {
            name: "Misc".into(),
            factory: misc_story::create,
        },
    ]
}

/// 共享工厂辅助：把 `Story::new(window, cx)` 视图构造包装成 `AnyView`。
/// Shared factory helper: wraps a `Story::new(window, cx)` view
/// constructor into an `AnyView`.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
/// - `build`（`fn(&mut Window, &mut gpui::Context<T>) -> T`）：故事构造 / story constructor
pub(crate) fn make_story<T: gpui::Render + 'static>(
    window: &mut Window,
    cx: &mut App,
    build: fn(&mut Window, &mut gpui::Context<T>) -> T,
) -> AnyView {
    cx.new(|cx| build(window, cx)).into()
}

/// 色板道具：显示当前主题关键令牌，辅助肉眼核验主题接线。
/// Palette prop: shows key tokens of the current theme — helps
/// eyeball-verify theme wiring.
pub(crate) fn theme_strip(cx: &App) -> impl IntoElement {
    let colors: gpui_ct_kit::ThemeColor = **cx.theme();
    let chip = |color: gpui::Hsla, name: &'static str| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .child(
                div()
                    .w_8()
                    .h_8()
                    .rounded_md()
                    .border_1()
                    .border_color(colors.border)
                    .bg(color),
            )
            .child(div().text_xs().child(name))
    };
    div()
        .flex()
        .gap_2()
        .child(chip(colors.primary, "primary"))
        .child(chip(colors.secondary, "secondary"))
        .child(chip(colors.accent, "accent"))
        .child(chip(colors.destructive, "destructive"))
        .child(chip(colors.muted, "muted"))
}
