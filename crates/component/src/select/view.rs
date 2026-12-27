//! 下拉呈现（[`gpui::RenderOnce`]）/ Select presentation
//! ([`gpui::RenderOnce`])
//!
//! 本文件负责把 [`Select`] 的受控配置一次性转换为 gpui 元素：
//! 触发器按钮（当前值+chevron）、开态边框高亮、禁用镜像，以及开态时
//! 经 `deferred` 载体装配浮层（列表面板本体位于 `popup.rs`）。浮层
//! 定位采用触发器内嵌绝对定位（`relative` 容器 + `absolute` 下拉层）
//! ——不涉窗口级坐标，天然跟随布局。 / This file converts
//! [`Select`]'s controlled configuration into a gpui element once:
//! the trigger button (current value + chevron), the open-state border
//! highlight, the disabled mirror, and — while open — the overlay
//! assembled through the `deferred` carrier (the list panel itself
//! lives in `popup.rs`). The overlay positions itself inside the
//! trigger (`relative` container + `absolute` select) — no
//! window-level coordinates involved, so it follows layout naturally.

use gpui::{App, Entity, MouseButton, MouseDownEvent, RenderOnce, Window, div, prelude::*};

use crate::theme::tokens::ui_rem;
use crate::theme::{ActiveTheme, ThemeColor};

use super::popup::dropdown_overlay;
use super::state::{SelectItem, SelectState};
use gpui_ct_kit_assets::IconName;

/// 下拉视图 / Select view
#[derive(gpui::IntoElement)]
pub struct Select {
    /// 状态实体 / state entity
    state: Entity<SelectState>,
    /// 宽度（None=自适应内容）/ width (None = fit content)
    width: Option<f32>,
    /// 禁用 / disabled
    disabled: bool,
    /// 浮层向上展开（贴底表单行使用）/ overlay opens upward (used by
    /// form rows flush with the bottom edge)
    opens_up: bool,
    /// 尺寸档位 / size step
    pub(super) size: crate::theme::Size,
}

/// 触发器基准高度（基准像素）——下拉为紧凑控件，命名档位以此为
/// 底按按钮同比例缩放（XSmall 0.6/Small 0.8/Medium 1.0/Large 1.2），
/// `Size::Size(px)` 精确覆盖。 / trigger base height in base pixels —
/// the select is a compact control: named steps scale off this base
/// at the button's ratios (XSmall 0.6/Small 0.8/Medium 1.0/Large 1.2),
/// while `Size::Size(px)` overrides exactly.
const TRIGGER_BASE_HEIGHT: f32 = 24.0;

impl Select {
    /// 构造下拉视图 / Construct a select view
    ///
    /// Params：
    /// - `state`：`&Entity<SelectState>` 状态实体 / state entity
    pub fn new(state: &Entity<SelectState>) -> Self {
        Self {
            state: state.clone(),
            width: None,
            disabled: false,
            opens_up: false,
            size: crate::theme::Size::default(),
        }
    }

    /// 解析尺寸档位为触发器高度（基准像素）/ resolve the size step
    /// into a trigger height (base pixels)
    ///
    /// Params：
    /// - `size`：[`crate::theme::Size`] 尺寸档位 / size step
    fn trigger_height(size: crate::theme::Size) -> f32 {
        use crate::theme::Size;
        match size {
            Size::XSmall => TRIGGER_BASE_HEIGHT * 0.6,
            Size::Small => TRIGGER_BASE_HEIGHT * 0.8,
            Size::Medium => TRIGGER_BASE_HEIGHT,
            Size::Large => TRIGGER_BASE_HEIGHT * 1.2,
            Size::Size(px) => f32::from(px),
        }
    }

    /// 固定宽度 / Fixed width
    ///
    /// Params：
    /// - `width`：f32 宽度 px / width in px
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// 禁用态 / Disabled state
    ///
    /// Params：
    /// - `disabled`：bool 是否禁用 / whether disabled
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 浮层向上展开。 / Open the overlay upward.
    ///
    /// 贴底控件若仍向下展开，浮层会超出窗口客户区而不可达；调用方明确
    /// 知道自己位于底部边缘时用本方法翻转方向。 / A bottom-edge control
    /// whose overlay still opens downward would extend beyond the window
    /// client area and become unreachable; callers that explicitly know
    /// they sit at the bottom edge flip direction with this method.
    ///
    /// Params：
    /// - `opens_up`：bool 是否向上展开 / whether to open upward
    pub fn opens_up(mut self, opens_up: bool) -> Self {
        self.opens_up = opens_up;
        self
    }
}

impl RenderOnce for Select {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl gpui::IntoElement {
        let colors: &ThemeColor = cx.theme();
        let state = self.state.read(cx);
        let open = state.open;
        let selected_label = state
            .selected
            .as_ref()
            .and_then(|id| state.items.iter().find(|item| &item.id == id))
            .map(|item| item.label.clone())
            .unwrap_or_else(|| state.placeholder.clone());
        let items: Vec<SelectItem> = state.items.clone();
        let selected = state.selected.clone();
        let entity = self.state.clone();
        let height = Self::trigger_height(self.size);

        // 触发器 id 必须绑定状态实体：同屏多个下拉若共享同一
        // `select-trigger`，gpui 会把它视作跨帧同一 hitbox，浮层
        // 开闭与坐标快速变化时可能把点击派发进错误实例。 / the trigger
        // id must be bound to the state entity: if coexisting dropdowns
        // share one `select-trigger`, gpui treats it as the same hitbox
        // across frames, and rapid overlay open/close or coordinate changes
        // can dispatch clicks into the wrong instance.
        let mut trigger = div()
            .id(format!("select-trigger-{}", entity.entity_id()))
            .relative()
            .h(ui_rem(height))
            .px(ui_rem(8.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(ui_rem(6.0))
            .bg(colors.input)
            .border_1()
            .border_color(if open { colors.ring } else { colors.border })
            .rounded(ui_rem(4.0))
            .text_size(ui_rem(12.0))
            .overflow_hidden()
            .whitespace_nowrap();
        if let Some(width) = self.width {
            trigger = trigger.w(ui_rem(width)).flex_none();
        } else {
            trigger = trigger.w_full();
        }
        trigger = trigger.text_color(if self.disabled {
            colors.muted_foreground
        } else {
            colors.foreground
        });
        if self.disabled {
            trigger = trigger.cursor_default().opacity(0.55);
        } else {
            trigger = trigger.cursor_pointer().on_mouse_down(MouseButton::Left, {
                let entity = entity.clone();
                move |event: &MouseDownEvent, window, cx| {
                    entity.update(cx, |state, cx| {
                        // 同一按下的捕获阶段已把浮层外部关闭（触发器
                        // 位于浮层外）——抑制槽匹配则本次 toggle 弃权，
                        // 否则 flip 会把刚关的浮层重新翻开 / when the
                        // capture leg of this very press already closed
                        // the overlay as an outside click (the trigger
                        // sits outside it), a matching suppression slot
                        // makes this toggle abstain — otherwise the flip
                        // would reopen what close just shut
                        if state.suppress_toggle_at == Some(event.position) {
                            state.suppress_toggle_at = None;
                        } else {
                            state.toggle(cx);
                        }
                    });
                    // notify 无 observer 保障（宿主不订阅下拉状态），
                    // 显式 refresh 标脏——否则浮层开关状态变了帧不重绘
                    // / the notify has no guaranteed observer (hosts do
                    // not subscribe to select state), so refresh
                    // explicitly — otherwise the open state changes
                    // without a repaint
                    window.refresh();
                }
            });
        }

        let mut root = div().relative().flex_none();
        if self.width.is_none() {
            root = root.w_full();
        }
        root.child(
            trigger.child(selected_label).child(
                // 展开指示统一使用 lucide chevron——几何符号字形依赖字体
                // 私有区不可信（tree_list 同款纪律）；shadcn select 惯例
                // 恒定向下不翻转 / the disclosure indicator consistently
                // uses the lucide chevron — geometric glyphs depend on
                // font private areas and cannot be trusted (the same
                // discipline as tree_list); the shadcn select convention
                // keeps the chevron pointing down without flipping
                div().flex_none().text_color(colors.muted_foreground).child(
                    gpui::svg()
                        .path(IconName::ChevronDown.path())
                        .size(ui_rem(12.0)),
                ),
            ),
        )
        // 浮层（仅开态渲染）——`deferred` 延迟绘制到全部祖先之后：
        // 文档流中后续兄弟（其余表单行）的绘制不再压过浮层，免
        // z-index 管理；绝对定位于触发器下方，宽随触发器 / floating
        // list (rendered only while open) — `deferred` delays painting
        // until after all ancestors: later siblings in the document
        // flow (other form rows) no longer paint over the overlay, no
        // z-index management needed; absolutely positioned below the
        // trigger with its width
        .when(open, |root| {
            // 载体钉到 root 原点（absolute 脱离块级流）：裸 size_0 载体
            // 在块级流中堆叠于触发器之下（已在 y+触发器高），浮层 top(26)
            // 再偏移即整体下移一行——实证：第一行打开的下拉浮层出现在
            // 第二行位置。absolute 后 deferred 坐标系锚定 root 原点，
            // top(26) 精确落位触发器下缘。 / carrier pinned to the root
            // origin (absolute leaves the block flow): a bare size_0
            // carrier stacks below the trigger in the block flow (already
            // at y+trigger-height), so the overlay's top(26) shifts it a
            // whole row further down — evidenced by a select opened on
            // the first row rendering its overlay at the second row. Once
            // absolute, the deferred coordinate system anchors to the root
            // origin and top(26) lands exactly at the trigger's bottom edge.
            root.child(
                gpui::deferred(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_0()
                        .child(dropdown_overlay(
                            &items,
                            &selected,
                            &entity,
                            colors,
                            self.width,
                            height,
                            self.opens_up,
                        )),
                )
                // 下拉浮层经常由另一个 deferred 面板/菜单承载。固定 0 级
                // 会永远压在 `priority_auto` 的父层之下，使候选看似没有打
                // 开；auto 在嵌套 deferred 中递增，在普通场景中仍是一级浮
                // 层。 / select overlays are often hosted inside another
                // deferred panel/menu. A fixed level 0 would stay beneath a
                // `priority_auto` parent forever, making candidates look as
                // if they never opened; auto increments inside nested
                // deferred content while remaining a first-level overlay in
                // ordinary scenes.
                .priority_auto(),
            )
        })
        .into_any_element()
    }
}
