//! 空状态故事 / Empty-state story
//!
//! 图标+标题+描述+动作的标准占位。 / The standard icon+title+description+action placeholder.

use gpui::{App, Context, Render, Window, prelude::*};
use gpui_ct_kit::{Button, EmptyState, IconName};

use super::{make_story, page, section};

/// 空状态故事视图（无状态）。 / Empty-state story view (stateless).
pub struct EmptyStateStory;

/// 故事工厂。 / Story factory.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub fn create(window: &mut Window, cx: &mut App) -> gpui::AnyView {
    make_story(window, cx, |_window, _cx| EmptyStateStory)
}

impl Render for EmptyStateStory {
    /// 渲染空状态示例。 / Render the empty-state samples.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = cx;
        page()
            .child(section("Folder empty"))
            .child(
                EmptyState::new()
                    .icon(IconName::FolderOpen.path())
                    .title("No media yet")
                    .description("Drop files here or open a folder to get started."),
            )
            .child(section("With action"))
            .child(
                EmptyState::new()
                    .icon(IconName::Search.path())
                    .title("No results")
                    .description("Try a different query."),
            )
            .child(
                Button::new("empty-action")
                    .label("Clear search")
                    .on_click(|_, _, _| {}),
            )
    }
}
