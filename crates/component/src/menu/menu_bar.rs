//! 窗内菜单栏组件 / In-window menu bar component
//!
//! 无边框窗口无法依赖 OS 菜单栏，因此提供自绘菜单栏：顶层触发器 +
//! 单层下拉面板。组件只负责呈现与回调，打开哪个菜单、点击后执行什么
//! 动作均由调用方状态机决定：
//!
//! - 点击触发器派发 [`MenuToggle`]；菜单打开期间悬停移到另一触发器
//!   同样派发 [`MenuToggle`]（hover 转移，调用方的 toggle 逻辑负责
//!   关闭旧菜单并打开新菜单）
//! - 点击启用条目派发 [`MenuAction`]（调用方通常同时关闭菜单）
//! - 关闭菜单后调用方按 `closing_menus` 继续短暂挂载下拉层，组件借此
//!   完成真正的淡出；到期卸载由调用方按 [`MENU_EXIT_MS`] 调度
//!
//! 触发器与下拉面板会阻止鼠标按下继续冒泡，便于外层用“点击其他位置”
//! 关闭菜单。下拉面板作为延迟绘制层排在整个主场景之后绘制；布局仍由
//! 绝对定位承担，不挤压菜单条。
//!
//! Frameless windows cannot rely on an OS menu bar, so this is a custom
//! one: top-level triggers plus a single-level dropdown. The component
//! only renders and reports callbacks; which menu is open and what each
//! action does belong to the caller's state machine:
//!
//! - clicking a trigger dispatches [`MenuToggle`]; while a menu is open,
//!   hovering another trigger dispatches [`MenuToggle`] as well (hover
//!   transfer — the caller's toggle logic closes the old menu and opens
//!   the new one)
//! - clicking an enabled item dispatches [`MenuAction`] (the caller
//!   usually closes the menu at the same time)
//! - after closing, the caller keeps the dropdown mounted briefly via
//!   `closing_menus` so the component can complete a real fade-out; the
//!   caller schedules final unmounting according to [`MENU_EXIT_MS`]
//!
//! Triggers and the dropdown stop mouse-down propagation so the outer
//! layer can close menus on clicks elsewhere. Dropdowns paint after the
//! whole main scene as deferred draws; absolute positioning keeps them
//! from disturbing the menu strip layout.
//!
//! 用法 / Usage：
//! ```ignore
//! MenuBar::new(menus())
//!     .open_menu(self.open_menu)
//!     .closing_menus(self.closing_menu_ids())
//!     .on_toggle(cx.listener(|this, ev, _, cx| this.toggle_menu(ev.menu, cx)))
//!     .on_action(cx.listener(|this, ev, window, cx| menus::dispatch(this, ev.action, window, cx)))
//! ```

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{App, ElementId, MouseButton, StyleRefinement, Styled, Window, div};

use super::events::{
    MenuAction, MenuActionHandler, MenuSubmenuToggle, MenuSubmenuToggleHandler, MenuToggle,
    MenuToggleHandler,
};
use super::model::MenuSpec;
use super::popup::menu_dropdown;
use crate::fade::fade_div_ephemeral;
use crate::theme::ActiveTheme;
use crate::theme::color::ThemeColor;
use crate::theme::tokens;

/// 菜单行高（shadcn 密度的 32px 菜单条，比参考布局的 25px 更舒展）。 / Menu row height (a 32px strip at shadcn density, roomier than the reference layout's 25px).
pub const MENU_BAR_HEIGHT: f32 = 32.0;
/// 关闭菜单后保留下拉层做淡出动画的时间（毫秒）。
/// How long a closed dropdown stays mounted for its fade-out animation, in milliseconds.
pub const MENU_EXIT_MS: u64 = 220;

/// 菜单条横向内边距。归零——菜单栏贴齐窗口左缘（用户产品决策）：
/// 第一个触发器盒落在 x=0，触发器文字保留自身 8px 内边距（hover
/// 高亮盒包裹文字所需）/ Menu bar horizontal padding. Zeroed — the
/// menu bar hugs the window's left edge (user product decision): the
/// first trigger box lands at x=0 while the trigger text keeps its own
/// 8px inner padding (needed for the hover highlight box to wrap it).
const BAR_PADDING_X: f32 = 0.0;
/// 触发器横向内边距。 / Trigger horizontal padding.
const TRIGGER_PADDING_X: f32 = 8.0;
/// 触发器圆角。 / Trigger corner radius.
const TRIGGER_RADIUS: f32 = 4.0;

/// 窗内菜单栏。 / In-window menu bar.
///
/// gpui-kit 同款形态：实现 [`RenderOnce`]，在调用方 `render` 中链式构造；
/// 回调不带视图泛型，需要宿主视图时用 `cx.listener(...)` 适配。配色在
/// `render` 内经 `cx.theme()` 读取。
/// The gpui-kit shape: implements [`RenderOnce`] and is built fluently in
/// the caller's `render`; callbacks are view-agnostic — use
/// `cx.listener(...)` when the host view is needed. Colors are read via
/// `cx.theme()` inside `render`.
#[derive(IntoElement)]
pub struct MenuBar {
    /// 顶层菜单定义（按帧重建）。 / Top-level menu definitions (rebuilt per frame).
    menus: Vec<MenuSpec>,
    /// 当前打开的菜单 id。 / Currently open menu id.
    open_menu: Option<&'static str>,
    /// 正在淡出、仍需临时挂载的菜单 id。 / Menu ids that are fading out and still need temporary mounting.
    closing_menus: Vec<&'static str>,
    /// 当前展开子菜单的 id（受控状态，由调用方状态机维护）。
    /// Currently expanded submenu id (controlled state maintained by the caller's state machine).
    open_submenu: Vec<&'static str>,
    /// 顶层菜单切换回调。 / Top-level toggle callback.
    on_toggle: Option<MenuToggleHandler>,
    /// 子菜单展开切换回调。 / Submenu expansion toggle callback.
    on_submenu_toggle: Option<MenuSubmenuToggleHandler>,
    /// 菜单动作回调。 / Menu action callback.
    on_action: Option<MenuActionHandler>,
    /// 样式覆盖（[`Styled`] 链写入，最后应用于菜单条容器）。
    /// Style overrides (written by the [`Styled`] chain, applied last on the bar container).
    style: StyleRefinement,
}

impl MenuBar {
    /// 创建菜单栏（仅菜单模型；其余全部链式指定）。
    /// Create a menu bar (menu model only; everything else is chained).
    ///
    /// Params：
    /// - `menus`（`Vec<MenuSpec>`）：顶层菜单定义 / top-level menu definitions
    pub fn new(menus: Vec<MenuSpec>) -> Self {
        Self {
            menus,
            open_menu: None,
            closing_menus: Vec::new(),
            open_submenu: Vec::new(),
            on_toggle: None,
            on_action: None,
            on_submenu_toggle: None,
            style: StyleRefinement::default(),
        }
    }

    /// 设置当前打开的菜单 id（受控状态，由调用方状态机维护）。
    /// Set the currently open menu id (controlled state maintained by the
    /// caller's state machine).
    ///
    /// Params：
    /// - `open_menu`（`Option<&'static str>`）：当前打开的菜单 id / currently open menu id
    #[must_use]
    pub fn open_menu(mut self, open_menu: Option<&'static str>) -> Self {
        self.open_menu = open_menu;
        self
    }

    /// 设置正在淡出、仍需临时挂载的菜单 id 列表。菜单关闭后下拉层不立即
    /// 卸载，而是在保留期内继续挂载并以透明度 0 为目标推进弹簧；保留期
    /// 内条目动作不再接线。
    /// Set the ids of fading-out menus that still need temporary mounting.
    /// A closed dropdown is not unmounted immediately; it stays mounted for
    /// the retention period while its opacity spring drives towards zero,
    /// and item actions stay unwired for that period.
    ///
    /// Params：
    /// - `closing_menus`（`impl IntoIterator<Item = &'static str>`）：正在淡出的菜单 id / fading-out menu ids
    #[must_use]
    pub fn closing_menus(mut self, closing_menus: impl IntoIterator<Item = &'static str>) -> Self {
        self.closing_menus = closing_menus.into_iter().collect();
        self
    }

    /// 设置当前展开的子菜单 id（受控状态，由调用方状态机维护）。
    /// Set the currently expanded submenu id (controlled state maintained
    /// by the caller's state machine).
    ///
    /// Params：
    /// - `open_submenu`（`Vec<&'static str>`）：当前展开路径（按深度
    ///   索引，空 vec 即全部收起）/ the current expansion path
    ///   (indexed by depth; empty vec means fully collapsed)
    #[must_use]
    pub fn open_submenu(mut self, open_submenu: Vec<&'static str>) -> Self {
        self.open_submenu = open_submenu;
        self
    }

    /// 注册子菜单展开切换回调：悬停进入子菜单项时以 `Some(id)` 派发，
    /// 悬停进入同层普通动作项时以 `None` 派发。 / Register the submenu
    /// expansion toggle callback: dispatched with `Some(id)` when hover
    /// enters a submenu item, and with `None` when hover enters a sibling
    /// plain action item.
    ///
    /// Params：
    /// - `on_submenu_toggle`（`impl Fn(&MenuSubmenuToggle, &mut Window, &mut App) + 'static`）：切换回调 / toggle callback
    #[must_use]
    pub fn on_submenu_toggle(
        mut self,
        on_submenu_toggle: impl Fn(&MenuSubmenuToggle, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submenu_toggle = Some(Rc::new(on_submenu_toggle));
        self
    }

    /// 注册顶层菜单切换回调：点击触发器、或菜单打开期间悬停转移到另一
    /// 触发器时派发 [`MenuToggle`]。
    /// Register the top-level toggle callback: [`MenuToggle`] is dispatched
    /// when a trigger is clicked, or when hover moves onto another trigger
    /// while a menu is open.
    ///
    /// Params：
    /// - `on_toggle`（`impl Fn(&MenuToggle, &mut Window, &mut App) + 'static`）：切换回调 / toggle callback
    #[must_use]
    pub fn on_toggle(
        mut self,
        on_toggle: impl Fn(&MenuToggle, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(on_toggle));
        self
    }

    /// 注册菜单动作回调：点击启用条目时派发 [`MenuAction`]。淡出保留期
    /// 内的条目与禁用条目不派发。
    /// Register the menu action callback: [`MenuAction`] is dispatched when
    /// an enabled item is clicked. Items in their fade-out retention period
    /// and disabled items never dispatch.
    ///
    /// Params：
    /// - `on_action`（`impl Fn(&MenuAction, &mut Window, &mut App) + 'static`）：动作回调 / action callback
    #[must_use]
    pub fn on_action(
        mut self,
        on_action: impl Fn(&MenuAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(on_action));
        self
    }

    /// 渲染一个顶层触发器。打开态使用选中填充与主文字色；非打开态悬停
    /// 显示强调填充。点击派发切换回调；菜单打开期间悬停进入非打开的
    /// 触发器同样派发切换回调（hover 转移）。
    /// Render one top-level trigger. The open state uses the selected fill
    /// and primary text color; hovering a closed trigger shows the accent
    /// fill. Clicks dispatch the toggle callback; while a menu is open,
    /// hovering into a non-open trigger dispatches it too (hover transfer).
    ///
    /// Params：
    /// - `menu`（`&MenuSpec`）：顶层菜单定义 / top-level menu definition
    /// - `open`（`bool`）：该菜单当前是否打开 / whether this menu is currently open
    /// - `transfer_active`（`bool`）：是否有菜单处于打开状态（hover 转移前提） / whether any menu is open (the precondition of hover transfer)
    /// - `colors`（`&ThemeColor`）：主题颜色令牌 / theme color tokens
    /// - `on_toggle`（`Option<Rc<dyn Fn(&MenuToggle, &mut Window, &mut App)>>`）：切换回调 / toggle callback
    fn trigger(
        menu: &MenuSpec,
        open: bool,
        transfer_active: bool,
        colors: &ThemeColor,
        on_toggle: Option<MenuToggleHandler>,
    ) -> gpui::Stateful<gpui::Div> {
        let menu_id = menu.id;
        let mut trigger = div()
            .id(ElementId::from(format!("menu-{menu_id}")))
            .h_full()
            .px(tokens::ui_rem(TRIGGER_PADDING_X))
            .flex()
            .items_center()
            .rounded(tokens::ui_rem(TRIGGER_RADIUS))
            .text_color(if open {
                colors.foreground
            } else {
                colors.muted_foreground
            })
            .child(menu.label);
        if open {
            trigger = trigger.bg(colors.secondary);
        } else {
            trigger = trigger.hover(|style| style.bg(colors.accent).text_color(colors.foreground));
        }
        if let Some(toggle) = on_toggle {
            // hover 转移：任一菜单打开期间，悬停进入另一触发器即切换；
            // 当前已打开的触发器排除在外，否则悬停会把打开菜单“切换”关闭。
            // Hover transfer: while any menu is open, hovering into another
            // trigger switches to it; the currently open trigger is excluded,
            // otherwise hovering would toggle the open menu closed.
            let hover_toggle = toggle.clone();
            trigger = trigger
                .cursor_pointer()
                .on_hover(move |hovering, window, cx| {
                    if *hovering && transfer_active && !open {
                        (hover_toggle)(&MenuToggle { menu: menu_id }, window, cx);
                    }
                })
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    (toggle)(&MenuToggle { menu: menu_id }, window, cx);
                });
        } else {
            trigger = trigger
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                });
        }
        trigger
    }
}

impl Styled for MenuBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MenuBar {
    /// Params：
    /// - `_window`（`&mut Window`）：窗口上下文 / window context
    /// - `cx`（`&mut App`）：应用上下文（主题读取需要） / app context (needed for theme access)
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // 颜色令牌按帧复制一次（`ThemeColor` 为 `Copy`），避免向闭包/子函数
        // 透传全局引用。 / Copy the color tokens once per frame (`ThemeColor`
        // is `Copy`) instead of threading the global reference into closures
        // and helper functions.
        let colors: ThemeColor = **cx.theme();
        let transfer_active = self.open_menu.is_some();
        let mut bar = div()
            .h(tokens::ui_rem(MENU_BAR_HEIGHT))
            .w_full()
            .flex()
            .items_center()
            .px(tokens::ui_rem(BAR_PADDING_X))
            .bg(colors.background)
            .text_size(tokens::ui_rem(tokens::TEXT_UI_BASE_SIZE))
            // 调用方样式覆盖最后应用（可整体推翻默认）。
            // Caller style refinement applies last (it can override the
            // defaults wholesale).
            .refine_style(&self.style);
        for menu in &self.menus {
            let open = self.open_menu == Some(menu.id);
            let trigger =
                Self::trigger(menu, open, transfer_active, &colors, self.on_toggle.clone());
            let mut wrap = div().relative().flex_none().h_full().child(trigger);
            // 关闭后的短暂保留期仍挂载下拉层，但目标透明度已经变为 0；
            // 这段时间不响应条目动作，避免“正在消失”的菜单继续触发业务。
            // A dropdown stays mounted during the short post-close retention
            // period while its target opacity is already zero; item actions
            // are suppressed in that period so a disappearing menu cannot
            // still trigger business logic.
            let present = open || self.closing_menus.contains(&menu.id);
            if present {
                let dropdown = menu_dropdown(
                    menu,
                    open,
                    &colors,
                    self.on_action
                        .clone()
                        .unwrap_or_else(|| Rc::new(|_, _, _| {})),
                    &self.open_submenu,
                    self.on_submenu_toggle
                        .clone()
                        .unwrap_or_else(|| Rc::new(|_, _, _| {})),
                    super::popup::MenuPlacement::BelowTrigger,
                );
                // 下拉出现/消失共用同一条弹簧透明度轨道，并作为延迟绘制层
                // 排在整个主场景之后；布局仍由绝对定位承担，不挤压菜单条。
                // Select appearance and disappearance share one spring
                // opacity track and are deferred after the whole main scene;
                // absolute positioning keeps them from disturbing the menu
                // strip layout.
                wrap = wrap.child(
                    gpui::deferred(fade_div_ephemeral(
                        format!("menu-popup-{}", menu.id),
                        open,
                        dropdown,
                    ))
                    .priority_auto(),
                );
            }
            bar = bar.child(wrap);
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::{MENU_BAR_HEIGHT, MENU_EXIT_MS, MenuBar};
    use crate::menu::model::{MenuEntry, MenuSpec};

    /// 验证公开度量常量与布局契约一致（32px 菜单条、220ms 淡出保留）。
    /// Verify the public metrics constants match the reference layout
    /// contract (32px strip, 220ms fade-out retention).
    #[test]
    fn public_metrics_match_layout_contract() {
        assert_eq!(MENU_BAR_HEIGHT, 32.0);
        assert_eq!(MENU_EXIT_MS, 220);
    }

    /// 验证构建器落位受控状态（打开菜单 + 淡出保留列表）。
    /// Verify the builder places controlled state (open menu + retention list).
    #[test]
    fn builder_places_controlled_state() {
        let bar = MenuBar::new(vec![MenuSpec::new(
            "file",
            "File",
            vec![MenuEntry::action("add", "Add")],
        )])
        .open_menu(Some("file"))
        .closing_menus(["help", "screen"]);
        assert_eq!(bar.open_menu, Some("file"));
        assert_eq!(bar.closing_menus, vec!["help", "screen"]);
        assert_eq!(bar.menus.len(), 1);
    }

    /// 验证默认状态下没有打开菜单、没有淡出保留、没有回调。
    /// Verify the default state has no open menu, no retention, no callbacks.
    #[test]
    fn default_state_is_closed() {
        let bar = MenuBar::new(Vec::new());
        assert_eq!(bar.open_menu, None);
        assert!(bar.closing_menus.is_empty());
        assert!(bar.on_toggle.is_none());
        assert!(bar.on_action.is_none());
    }
}
