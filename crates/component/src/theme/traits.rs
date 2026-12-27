//! 组件共享行为 trait / Shared component behavior traits
//!
//! 对齐 gpui-kit（gpui-base）的共享 trait 设计：`Disableable` 与
//! `Selectable` 是所有可禁用/可选中组件的统一接口，调用方可以用
//! 同一套链式方法操作不同组件，而不需要记忆各组件的私有命名。
//!
//! Mirrors the shared-trait design of gpui-kit (gpui-base): `Disableable`
//! and `Selectable` are the uniform interface of every disableable /
//! selectable component, so callers drive different components with one
//! consistent set of fluent methods instead of memorizing private names.

/// 可禁用组件。 / A component that can be disabled.
///
/// 对齐 gpui-kit `Disableable`：禁用是受控状态，组件只负责呈现与
/// 阻断交互，语义解释归调用方。
/// Mirrors gpui-kit's `Disableable`: disabled is controlled state — the
/// component only renders it and blocks interaction; semantics belong to
/// the caller.
#[allow(patterns_in_fns_without_body)]
pub trait Disableable {
    /// 设置禁用态。 / Set the disabled state.
    ///
    /// Params：
    /// - `disabled`（`bool`）：是否禁用 / whether disabled
    fn disabled(mut self, disabled: bool) -> Self;
}

/// 可选中组件。 / A component that exposes controlled selected state.
///
/// 对齐 gpui-kit `Selectable`：`selected` 是应用自己的选中语义
/// （当前视图、活动项、已选项）；`open` 是弹出层触发器在弹出期间
/// 的独立状态。普通按钮两者绘制相同，因此 `open` 默认回落到
/// `selected`，仅实现 `selected` 的触发器行为不变。
/// Mirrors gpui-kit's `Selectable`: `selected` is the application's own
/// selection meaning (current view, active item, chosen option), while
/// `open` is the separate state a popover/menu/dropdown puts on its
/// trigger for as long as it is open. A plain button paints both the
/// same, so `open` falls back to `selected` by default and a trigger
/// implementing only `selected` keeps working unchanged.
#[allow(patterns_in_fns_without_body)]
pub trait Selectable: Sized {
    /// 设置选中态。 / Set the selected state.
    ///
    /// Params：
    /// - `selected`（`bool`）：是否选中 / whether selected
    fn selected(mut self, selected: bool) -> Self;

    /// 当前是否选中。 / Whether currently selected.
    fn is_selected(&self) -> bool;

    /// 设置弹出层打开态；默认回落为 `selected`。
    /// Set the popup-open state; falls back to `selected` by default.
    ///
    /// Params：
    /// - `open`（`bool`）：弹出层是否打开 / whether the popup is open
    fn open(self, open: bool) -> Self {
        self.selected(open)
    }

    /// 当前是否处于弹出打开态；默认与 `is_selected` 相同。
    /// Whether the popup-open state is active; same as `is_selected` by default.
    fn is_open(&self) -> bool {
        self.is_selected()
    }
}

#[cfg(test)]
mod tests {
    use super::Selectable;

    /// 只实现 `selected` 的触发器探针，验证 `open` 的回落语义。
    /// A trigger probe implementing only `selected`, verifying `open` fallback.
    struct Trigger {
        selected: bool,
    }

    impl Selectable for Trigger {
        fn selected(mut self, selected: bool) -> Self {
            self.selected = selected;
            self
        }

        fn is_selected(&self) -> bool {
            self.selected
        }
    }

    /// 验证 `open` 默认回落到 `selected`（对齐 gpui-kit 语义）。
    /// Verify `open` falls back to `selected` (gpui-kit semantics).
    #[test]
    fn open_falls_back_to_selected() {
        let trigger = Trigger { selected: false }.open(true);
        assert!(trigger.is_selected());
        assert!(trigger.is_open());

        let trigger = Trigger { selected: true }.open(false);
        assert!(!trigger.is_selected());
        assert!(!trigger.is_open());
    }
}
