//! 菜单数据模型 / Menu data model
//!
//! 菜单栏的纯数据描述：顶层菜单（[`MenuSpec`]）+ 下拉条目
//! （[`MenuEntry`]）。模型与渲染完全分离，调用方通常按帧重建模型
//! （例如随界面语言切换重取文本），组件只对最新模型做呈现。
//!
//! Pure data description of the menu bar: top-level menus ([`MenuSpec`])
//! plus dropdown entries ([`MenuEntry`]). Model and rendering are fully
//! separated; callers typically rebuild the model every frame (e.g. to
//! re-resolve text after a language switch) while the component only
//! renders the latest model.

/// 菜单条目。 / Menu entry.
#[derive(Clone, Debug)]
pub enum MenuEntry {
    /// 可点击动作项。 / Clickable action item.
    Action {
        /// 动作 id（回调原样返回）。 / Action id (returned verbatim to the callback).
        id: &'static str,
        /// 显示文本。 / Display label.
        label: &'static str,
        /// 是否启用。 / Whether enabled.
        enabled: bool,
        /// 是否呈现选中标记（复选对勾语义；单选组的互斥由调用方
        /// 状态机保证，组件不区分单选/复选的呈现差异）。
        /// Whether the checkmark is shown (checkbox semantics; radio
        /// exclusivity is the caller state machine's business — the
        /// component does not render radio/check differently).
        checked: bool,
        /// 快捷键提示文本（右列右对齐 muted 呈现，`None` 不渲染）——
        /// 对齐 shadcn DropdownMenu 的 shortcut 槽语义。 / Shortcut hint
        /// text (right-aligned muted presentation in the trailing column,
        /// not rendered when `None`) — mirroring shadcn DropdownMenu's
        /// shortcut slot semantics.
        shortcut: Option<&'static str>,
    },
    /// 分隔线。 / Separator.
    Separator,
    /// 级联子菜单项。 / Cascading submenu item.
    Submenu {
        /// 子菜单 id（受控展开状态按 id 匹配）。 / Submenu id (controlled expansion state matches by id).
        id: &'static str,
        /// 显示文本。 / Display label.
        label: &'static str,
        /// 是否启用。 / Whether enabled.
        enabled: bool,
        /// 子菜单条目（类型递归，天然支持多级）。 / Submenu entries (the recursive type naturally supports multiple levels).
        entries: Vec<MenuEntry>,
    },
}

impl MenuEntry {
    /// 创建启用动作项。 / Create an enabled action item.
    ///
    /// Params：
    /// - `id`（`&'static str`）：动作 id / action id
    /// - `label`（`&'static str`）：显示文本 / display label
    #[must_use]
    pub const fn action(id: &'static str, label: &'static str) -> Self {
        Self::Action {
            id,
            label,
            enabled: true,
            checked: false,
            shortcut: None,
        }
    }

    /// 创建带选中态的启用动作项（复选/单选条目）。
    /// Create an enabled action item with a checked state
    /// (checkbox/radio entry).
    ///
    /// Params：
    /// - `id`（`&'static str`）：动作 id / action id
    /// - `label`（`&'static str`）：显示文本 / display label
    /// - `checked`（`bool`）：是否呈现选中标记 / whether checked
    #[must_use]
    pub const fn checkable(id: &'static str, label: &'static str, checked: bool) -> Self {
        Self::Action {
            id,
            label,
            enabled: true,
            checked,
            shortcut: None,
        }
    }

    /// 创建启用的级联子菜单项。 / Create an enabled cascading submenu item.
    ///
    /// Params：
    /// - `id`（`&'static str`）：子菜单 id / submenu id
    /// - `label`（`&'static str`）：显示文本 / display label
    /// - `entries`（`Vec<MenuEntry>`）：子菜单条目 / submenu entries
    #[must_use]
    pub fn submenu(id: &'static str, label: &'static str, entries: Vec<MenuEntry>) -> Self {
        Self::Submenu {
            id,
            label,
            enabled: true,
            entries,
        }
    }

    /// 创建禁用动作项。 / Create a disabled action item.
    ///
    /// Params：
    /// - `id`（`&'static str`）：动作 id / action id
    /// - `label`（`&'static str`）：显示文本 / display label
    #[must_use]
    pub const fn disabled(id: &'static str, label: &'static str) -> Self {
        Self::Action {
            id,
            label,
            enabled: false,
            checked: false,
            shortcut: None,
        }
    }

    /// 创建带快捷键提示的禁用动作项。快捷键在禁用态仍应可见：
    /// 它表达“条件满足后可用什么键触发”，而不是当前可点击性。
    /// Create a disabled action item with a shortcut hint. The hint
    /// remains visible while disabled because it communicates which key
    /// will trigger the action once its precondition is met, rather than
    /// current clickability.
    ///
    /// Params：
    /// - `id`（`&'static str`）：动作 id / action id
    /// - `label`（`&'static str`）：显示文本 / display label
    /// - `shortcut`（`&'static str`）：快捷键提示文本 / shortcut hint text
    #[must_use]
    pub const fn disabled_shortcut(
        id: &'static str,
        label: &'static str,
        shortcut: &'static str,
    ) -> Self {
        Self::Action {
            id,
            label,
            enabled: false,
            checked: false,
            shortcut: Some(shortcut),
        }
    }

    /// 创建状态指示项——禁用（不可交互）但可呈现选中标记（勾选
    /// 表达系统/外部状态而非用户操作，如参考实现 HDR 菜单的
    /// Advanced Color 状态组）。 / Create a status-indicator item —
    /// disabled (non-interactive) yet able to show a checkmark (the
    /// check expresses system/external state rather than user action,
    /// like the reference implementation's Advanced Color status group
    /// in the HDR menu).
    ///
    /// Params：
    /// - `id`（`&'static str`）：动作 id / action id
    /// - `label`（`&'static str`）：显示文本 / display label
    /// - `checked`（`bool`）：是否呈现选中标记 / whether checked
    #[must_use]
    pub const fn status_indicator(id: &'static str, label: &'static str, checked: bool) -> Self {
        Self::Action {
            id,
            label,
            enabled: false,
            checked,
            shortcut: None,
        }
    }

    /// 创建带快捷键提示的启用动作项。 / Create an enabled action item
    /// with a shortcut hint.
    ///
    /// Params：
    /// - `id`（`&'static str`）：动作 id / action id
    /// - `label`（`&'static str`）：显示文本 / display label
    /// - `shortcut`（`&'static str`）：快捷键提示文本 / shortcut hint text
    #[must_use]
    pub const fn action_shortcut(
        id: &'static str,
        label: &'static str,
        shortcut: &'static str,
    ) -> Self {
        Self::Action {
            id,
            label,
            enabled: true,
            checked: false,
            shortcut: Some(shortcut),
        }
    }
}

/// 顶层菜单定义。 / Top-level menu definition.
#[derive(Clone, Debug)]
pub struct MenuSpec {
    /// 菜单 id。 / Menu id.
    pub id: &'static str,
    /// 顶层显示文本。 / Top-level label.
    pub label: &'static str,
    /// 下拉条目。 / Select entries.
    pub entries: Vec<MenuEntry>,
}

impl MenuSpec {
    /// 创建顶层菜单定义。 / Create a top-level menu definition.
    ///
    /// Params：
    /// - `id`（`&'static str`）：菜单 id / menu id
    /// - `label`（`&'static str`）：顶层显示文本 / top-level label
    /// - `entries`（`Vec<MenuEntry>`）：下拉条目 / dropdown entries
    #[must_use]
    pub fn new(id: &'static str, label: &'static str, entries: Vec<MenuEntry>) -> Self {
        Self { id, label, entries }
    }
}

#[cfg(test)]
mod tests {
    use super::{MenuEntry, MenuSpec};

    /// 验证动作项构建器按启用/禁用语义落位字段。
    /// Verify the action builders place fields per enabled/disabled semantics.
    #[test]
    fn action_builders_set_enabled_flag() {
        let enabled = MenuEntry::action("open", "Open");
        match enabled {
            MenuEntry::Action {
                id,
                label,
                enabled: flag,
                ..
            } => {
                assert_eq!(id, "open");
                assert_eq!(label, "Open");
                assert!(flag);
            }
            _ => panic!("action() must build an Action entry"),
        }

        let disabled = MenuEntry::disabled("close", "Close");
        match disabled {
            MenuEntry::Action {
                id,
                label,
                enabled: flag,
                ..
            } => {
                assert_eq!(id, "close");
                assert_eq!(label, "Close");
                assert!(!flag);
            }
            _ => panic!("disabled() must build an Action entry"),
        }
    }

    /// 验证快捷键提示在启用和禁用动作项中均保留。
    /// Verify shortcut hints survive on both enabled and disabled action items.
    #[test]
    fn shortcut_builders_preserve_hints() {
        for (entry, expected_enabled, expected_hint) in [
            (MenuEntry::action_shortcut("start", "Start", "I"), true, "I"),
            (MenuEntry::disabled_shortcut("end", "End", "O"), false, "O"),
        ] {
            match entry {
                MenuEntry::Action {
                    enabled, shortcut, ..
                } => {
                    assert_eq!(enabled, expected_enabled);
                    assert_eq!(shortcut, Some(expected_hint));
                }
                _ => panic!("shortcut builders must build Action entries"),
            }
        }
    }

    /// 验证子菜单构建器落位 id/标签/条目且默认启用。
    /// Verify the submenu builder places id/label/entries and defaults to enabled.
    #[test]
    fn submenu_builder_places_entries() {
        let submenu = MenuEntry::submenu(
            "add",
            "Add",
            vec![MenuEntry::action("add-files", "Add Files")],
        );
        match submenu {
            MenuEntry::Submenu {
                id,
                label,
                enabled,
                entries,
            } => {
                assert_eq!(id, "add");
                assert_eq!(label, "Add");
                assert!(enabled);
                assert_eq!(entries.len(), 1);
            }
            _ => panic!("submenu() must build a Submenu entry"),
        }
    }

    /// 验证菜单模型组装保持插入顺序与字段原值。
    /// Verify assembling a menu model preserves insertion order and field values.
    #[test]
    fn menu_spec_builds_in_order() {
        let spec = MenuSpec::new(
            "file",
            "File",
            vec![
                MenuEntry::action("add", "Add"),
                MenuEntry::Separator,
                MenuEntry::disabled("remove", "Remove"),
            ],
        );
        assert_eq!(spec.id, "file");
        assert_eq!(spec.label, "File");
        assert_eq!(spec.entries.len(), 3);
        assert!(matches!(spec.entries[1], MenuEntry::Separator));
    }
}
