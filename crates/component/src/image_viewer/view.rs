//! 图片查看器顶层视图（[`gpui::RenderOnce`]）。
//!
//! Image viewer top-level view ([`gpui::RenderOnce`]).
//!
//! 视口层与控制条的一次性装配：视口充满父级给予的区域（填充式控
//! 件，遮罩/标题等 chrome 由使用方自理），控制条悬浮于底部中央。
//! 无图时占位文本居中显示，控制条隐藏。 / one-shot assembly of the
//! viewport layer and the control bar: the viewport fills whatever area
//! the parent grants (a fill-style control — chrome such as dimming or
//! titles is the consumer's business), and the control bar floats at the
//! bottom center. Without an image the placeholder text renders centered
//! and the control bar hides.

use gpui::{App, Entity, RenderOnce, Window, div, prelude::*};

use crate::theme::ActiveTheme;

use super::control_bar::render_control_bar;
use super::state::ImageViewerState;
use super::viewport::render_viewport;

/// 图片查看器视图。 / Image viewer view.
///
/// 用法：父级以 `cx.new` 构造 [`ImageViewerState`]，经 `set_image`
/// 喂入解码后的纹理，再把本视图放进任意布局位置；图像坐标点击与缩
/// 放变化经 `cx.subscribe` 订阅。 / usage: the parent constructs an
/// [`ImageViewerState`] with `cx.new`, feeds decoded textures through
/// `set_image` and places this view anywhere in the layout;
/// image-coordinate clicks and zoom changes are observed through
/// `cx.subscribe`.
#[derive(gpui::IntoElement)]
pub struct ImageViewer {
    /// 状态实体 / state entity
    state: Entity<ImageViewerState>,
}

impl ImageViewer {
    /// 构造图片查看器视图。
    ///
    /// Construct the image viewer view.
    ///
    /// Params：
    /// - `state`：`&Entity<ImageViewerState>` 状态实体 / state entity
    pub fn new(state: &Entity<ImageViewerState>) -> Self {
        Self {
            state: state.clone(),
        }
    }
}

impl RenderOnce for ImageViewer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl gpui::IntoElement {
        let colors = **cx.theme();
        let has_image = self.state.read(cx).image.is_some();
        let placeholder = self.state.read(cx).placeholder.clone();

        div()
            .size_full()
            .relative()
            .child(render_viewport(&self.state, cx))
            .when(!has_image, |element| {
                element.child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .text_color(colors.muted_foreground)
                        .child(placeholder),
                )
            })
            .child(render_control_bar(&self.state, cx))
    }
}
