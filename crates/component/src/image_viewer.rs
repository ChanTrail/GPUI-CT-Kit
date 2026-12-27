//! 图片查看器控件装配 / Image viewer control assembly
//!
//! 填充式图片查看视口：滚轮光标锚点缩放（整数百分点步进）、拖拽平
//! 移（边界钳制）、BandiView 口径缩放百分比、底部缩放控制条（适配
//! /100% 按钮、对数滑块、百分比内联输入）。缩放与平移语义逐行移植
//! 自 StripchatRecorder 的图片预览实现（`imageZoom.ts` 与
//! `useImagePreview.ts`），保证两个项目在同一图片上的交互手感完全
//! 一致。 / a fill-style image viewing viewport: cursor-anchored wheel
//! zoom (integer percentage-point steps), drag panning (bounds-clamped),
//! BandiView-convention zoom percentages and a bottom zoom control bar
//! (fit/100% buttons, logarithmic slider, inline percentage input). The
//! zoom and pan semantics are ported verbatim from StripchatRecorder's
//! image preview implementation (`imageZoom.ts` and `useImagePreview.ts`)
//! so both projects feel identical on the same image.
//!
//! 本文件只做模块装配与公共导出，不承载实现：缩放百分比纯数学位于
//! `zoom.rs`，视口几何与锚定平移纯数学位于 `pan.rs`，状态实体与事
//! 件位于 `state.rs`，视口渲染与鼠标交互位于 `viewport.rs`，底部
//! 控制条位于 `control_bar.rs`，顶层视图装配位于 `view.rs`。 /
//! This file only assembles modules and re-exports the public API; it
//! carries no implementation. Pure zoom-percentage math lives in
//! `zoom.rs`, pure viewport geometry and anchored-pan math lives in
//! `pan.rs`, the state entity and events live in `state.rs`, viewport
//! rendering and mouse interaction live in `viewport.rs`, the bottom
//! control bar lives in `control_bar.rs`, and the top-level view
//! assembly lives in `view.rs`.

mod control_bar;
mod pan;
mod state;
mod view;
mod viewport;
mod zoom;

#[cfg(test)]
mod tests;

pub use state::{ImageViewerEvent, ImageViewerState};
pub use view::ImageViewer;
pub use zoom::{IMAGE_MAX_ZOOM_PERCENT, IMAGE_MIN_ZOOM_PERCENT, IMAGE_ZOOM_STEP_PERCENT};
