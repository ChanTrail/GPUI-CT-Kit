//! 尺寸与排版令牌 / Sizing and typography tokens
//!
//! 与颜色无关的设计令牌：控件高度、圆角百分比、字号、标题栏度量。
//! 令牌统一以 16px rem 为基准，经 [`ui_rem`] 换算为可缩放长度——
//! 组件内禁止硬编码像素尺寸（对齐原 common/theme 的约定）。
//!
//! Design tokens unrelated to color: control height, radius percentage,
//! text sizes, titlebar metrics. Tokens use a 16px rem base and convert
//! through [`ui_rem`] into scalable lengths — hard-coded pixel sizes are
//! forbidden inside components (same rule as the original common/theme).

use gpui::{FontWeight, Rems, rems};

/// 基准 rem 像素值（100% UI 缩放）。 / Base rem pixel size at 100% UI scale.
pub const BASE_REM_PX: f32 = 16.0;

/// 把基准逻辑像素换算为可缩放 rem 长度。
/// Convert a base logical-pixel token into a scalable rem length.
///
/// Params：
/// - `base_pixels`（`f32`）：基准逻辑像素 / base logical pixels
#[must_use]
pub const fn ui_rem(base_pixels: f32) -> Rems {
    rems(base_pixels / BASE_REM_PX)
}

/// 标准控件高度（按钮/输入框/分段选择器统一采用）：按钮高度由
/// "14px 文本行高 + 2×8 内边距"导出，Windows/Segoe UI 下行高实测
/// 约 23px、总高 41px；输入框/分段选择器同取 41 使并排控件顶底
/// 齐平。同时充当圆角百分比的解析基准——同一百分比在所有组件上
/// 呈现同一视觉半径。
/// The standard control height (shared by button/input/segmented): the
/// button derives it as "14px text line height + 2×8 padding", measuring
/// about 23px of line height under Windows/Segoe UI for a 41px total;
/// input/segmented take the same 41 so side-by-side controls flush top
/// and bottom. It is also the reference the radius percentage resolves
/// against, so one percentage renders one identical visual radius on
/// every component.
pub const CONTROL_HEIGHT: f32 = 41.0;

/// 组件默认圆角百分比：表面组件未显式指定圆角百分比时统一取此值。
/// 百分比按标准控件高 [`CONTROL_HEIGHT`] 解析为绝对圆角（而非各元素
/// 自身尺寸）；20% 即 41×20% ≈ 8px，观感与 rounded-md 相近。
/// 轨道/填充/拇指等结构性部位为胶囊形（等效 50%），不经过此令牌。
/// The components' default radius percentage: surface components fall
/// back to this value when no explicit percentage is given. The
/// percentage resolves against [`CONTROL_HEIGHT`] into an absolute
/// radius (not each element's own size); 20% is 41×20% ≈ 8px, visually
/// close to rounded-md. Structural parts (tracks/fills/thumbs) are
/// capsules (equivalent to 50%) and do not go through this token.
pub const RADIUS_PERCENT: f32 = 20.0;

/// shadcn 圆角基准（--radius = 0.625rem = 10px）。 / shadcn `--radius` base.
pub const RADIUS_BASE: f32 = 10.0;
/// 小圆角（rounded-sm = radius - 4px）。 / `rounded-sm` = radius − 4px.
pub const RADIUS_SM: f32 = RADIUS_BASE - 4.0;
/// 中圆角（rounded-md = radius - 2px）。 / `rounded-md` = radius − 2px.
pub const RADIUS_MD: f32 = RADIUS_BASE - 2.0;
/// 大圆角（rounded-lg = radius）。 / `rounded-lg` = radius.
pub const RADIUS_LG: f32 = RADIUS_BASE;

/// 界面正文基础字号。 / Base UI body text size.
pub const TEXT_UI_BASE_SIZE: f32 = 12.0;
/// 界面标题字号（shadcn text-sm = 14px）。 / UI title size (shadcn `text-sm`).
pub const TEXT_TITLE_SIZE: f32 = 14.0;

/// 常规字重。 / Regular text weight.
pub const TEXT_WEIGHT_REGULAR: FontWeight = FontWeight::NORMAL;
/// 中等字重（shadcn `font-medium`）。 / Medium weight (shadcn `font-medium`).
pub const TEXT_WEIGHT_MEDIUM: FontWeight = FontWeight::MEDIUM;

/// 工具图标标准尺寸（基准像素）。 / Standard tool-icon size in base
/// pixels.
///
/// lucide 图标共享同一 24px 矢量画布与视觉网格；工具条场景应统一以
/// 16px 渲染，而不是按按钮领域分别缩放。个别极稀疏图形可在调用侧
/// 以具名常量做有文档记录的光学补偿（例如三横菜单），但不得回退到
/// 各按钮随意硬编码尺寸。普通表单按钮仍可使用组件自身更小的默认值，
/// 本令牌服务播放器控制条等高密度工具区域。 / Lucide icons share one
/// 24px vector canvas and optical grid; tool strips should render them
/// uniformly at 16px rather than scaling them by button domain. Exceptionally
/// sparse glyphs may receive documented optical compensation through named
/// constants at the call site (the three-line menu, for example), but buttons
/// must not regress to ad-hoc hard-coded sizes. Ordinary form buttons may
/// still use their smaller component defaults, while this token serves dense
/// tool areas such as player control strips.
pub const TOOL_ICON_SIZE: f32 = 16.0;

/// 标题栏高度（逻辑像素）。 / Titlebar height in logical pixels.
pub const TITLEBAR_HEIGHT: f32 = 40.0;
/// 窗口控制按钮尺寸。 / Window control button size.
pub const TITLEBAR_WINDOW_BUTTON_SIZE: f32 = 28.0;
/// 窗口控制按钮间距。 / Gap between window control buttons.
pub const TITLEBAR_WINDOW_CONTROLS_GAP: f32 = 2.0;
/// 窗口控制按钮组水平内边距。 / Horizontal padding of the controls group.
pub const TITLEBAR_WINDOW_CONTROLS_PADDING_X: f32 = 8.0;
/// 最小化 / 关闭按钮图标尺寸。 / Icon size for minimize / close buttons.
pub const TITLEBAR_WINDOW_ICON_SIZE: f32 = 15.0;
/// 最大化 / 还原按钮图标尺寸。 / Icon size for maximize / restore buttons.
pub const TITLEBAR_WINDOW_MAX_ICON_SIZE: f32 = 13.0;
/// 标题栏应用徽标尺寸。 / Titlebar app badge size.
pub const TITLEBAR_LOGO_SIZE: f32 = 16.0;
/// 标题栏左右留白。 / Titlebar horizontal padding.
pub const TITLEBAR_PADDING_X: f32 = 12.0;
