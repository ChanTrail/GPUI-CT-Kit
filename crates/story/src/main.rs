//! GPUI-CT-Kit 组件画廊入口 / GPUI-CT-Kit component gallery entry
//!
//! 开发门户：单窗口应用，左侧组件名录、右侧组件故事。运行：
//! Development portal: a single-window application with the component
//! index on the left and component stories on the right. Run with:
//!
//! ```sh
//! cargo run -p gpui-ct-kit-story
//! ```

use gpui::{App, WindowOptions, prelude::*, px, size};
use gpui_ct_kit::Theme;

mod gallery;
mod stories;
mod story;

use gallery::Gallery;

/// 应用入口：注册资产源 → 初始化 kit → 打开画廊窗口。
/// Application entry: register the asset source, initialize the kit, then
/// open the gallery window.
fn main() {
    gpui_platform::application()
        .with_assets(gpui_ct_kit::KitAssets)
        .run(|cx: &mut App| {
            // 主题必须先于一切组件初始化：组件取色依赖全局 Theme。
            // The theme must initialize before any component: color access
            // depends on the global Theme.
            Theme::init(cx);
            gpui_ct_kit::init(cx);

            // 上游 GPUI 将窗口创建排队为异步任务；画廊无需回传句柄，
            // 分离任务并记录创建失败。 / Upstream GPUI queues window
            // creation as an asynchronous task; the gallery needs no handle
            // back, so detach and log failures.
            cx.open_window(WindowOptions::default(), |window, cx| {
                cx.new(|cx| Gallery::new(window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

/// 窗口默认尺寸参考（供调试对照，未直接引用）。
/// Default window size reference (kept for debugging comparisons, not
/// referenced directly).
#[allow(dead_code)]
const DEFAULT_SIZE: gpui::Size<gpui::Pixels> = size(px(1024.0), px(700.0));
