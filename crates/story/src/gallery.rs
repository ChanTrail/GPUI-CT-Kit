//! 画廊外壳视图 / Gallery shell view
//!
//! 左侧故事名录 + 右侧故事内容。名录点击切换；故事视图懒创建并缓存
//! （`AnyView` 实体跨帧存活，输入框等状态不会随切换丢失——切回时
//! 仍在）。 / Left story index plus right story content. Clicking the
//! index switches; story views are lazily created and cached (`AnyView`
//! entities survive across frames — input state etc. persists when
//! switching back).

use gpui::{
    AnyView, Context, FontWeight, MouseButton, Render, SharedString, Styled, Window, div,
    prelude::*,
};
use gpui_ct_kit::component::ActiveTheme;

use crate::story::{StoryEntry, story_registry};

/// 画廊根视图。 / The gallery root view.
pub struct Gallery {
    /// 注册表 / registry
    entries: Vec<StoryEntry>,
    /// 当前选中序号 / selected index
    selected: usize,
    /// 已创建的故事视图缓存（序号对齐） / created story-view cache (index-aligned)
    cache: Vec<Option<AnyView>>,
}

impl Gallery {
    /// 创建画廊。 / Create the gallery.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let entries = story_registry();
        let cache = vec![None; entries.len()];
        // 明暗切换演示：监听系统外观由 ActiveTheme 自动完成，无需在此处理。
        // Light/dark switching demo: system-appearance watching is automatic
        // through ActiveTheme; nothing to do here.
        let _ = cx;
        Self {
            entries,
            selected: 0,
            cache,
        }
    }

    /// 取当前故事视图，必要时创建。 / Take the current story view,
    /// creating it if needed.
    ///
    /// Params：
    /// - `window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn current_story(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyView> {
        let index = self.selected;
        if index >= self.entries.len() {
            return None;
        }
        if self.cache[index].is_none() {
            let factory = self.entries[index].factory;
            // 工厂内部自行 `cx.new` 故事视图实体；`&mut Context<Self>`
            // 经 DerefMut 自动转为 `&mut App`。 / The factory creates the
            // story-view entity via `cx.new` itself; `&mut Context<Self>`
            // coerces into `&mut App` through DerefMut.
            self.cache[index] = Some(factory(window, cx));
        }
        self.cache[index].clone()
    }
}

impl Render for Gallery {
    /// 渲染画廊外壳。 / Render the gallery shell.
    ///
    /// Params：
    /// - `window`（`&mut Window`）：窗口 / window
    /// - `cx`（`&mut Context<Self>`）：视图上下文 / view context
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors: gpui_ct_kit::ThemeColor = **cx.theme();

        // 侧栏条目 / sidebar entries
        let mut sidebar = div()
            .flex()
            .flex_col()
            .w(gpui::px(200.0))
            .flex_none()
            .h_full()
            .border_r_1()
            .border_color(colors.border)
            .bg(colors.muted);
        for (index, entry) in self.entries.iter().enumerate() {
            let name: SharedString = entry.name.clone();
            let active = index == self.selected;
            sidebar = sidebar.child(
                div()
                    .id(SharedString::from(format!("story-{index}")))
                    .px_3()
                    .py_2()
                    .text_sm()
                    .when(active, |this| {
                        this.bg(colors.accent).text_color(colors.accent_foreground)
                    })
                    .when(!active, |this| {
                        this.text_color(colors.foreground)
                            .hover(|style| style.bg(colors.muted))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.selected = index;
                            cx.notify();
                        }),
                    )
                    .child(name),
            );
        }

        // 内容区 / content area
        let story_view = self.current_story(window, cx);
        let content = div()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .p_4()
            .children(story_view);

        div()
            .size_full()
            .flex()
            .bg(colors.background)
            .text_color(colors.foreground)
            .child(sidebar)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .child(
                        // 顶部标题条 / top title strip
                        div()
                            .flex_none()
                            .px_4()
                            .py_2()
                            .border_b_1()
                            .border_color(colors.border)
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("GPUI-CT-Kit Story Gallery"),
                            ),
                    )
                    .child(content),
            )
    }
}
