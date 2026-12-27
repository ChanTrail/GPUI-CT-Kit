//! Story 抽象与画廊注册表 / Story abstraction and the gallery registry
//!
//! 每个组件一个 story：故事即一个普通 GPUI 视图，自建自持有的状态
//! 实体。画廊按注册表罗列故事名，点击切换。本抽象刻意保持单薄——
//! 它是开发门户，不是运行时框架。 / One story per component: a story is
//! an ordinary GPUI view owning its state entities. The gallery lists
//! story names from the registry and switches on click. The abstraction
//! stays deliberately thin — it is a development portal, not a runtime
//! framework.

use gpui::{AnyView, App, SharedString, Window};

/// 故事工厂：创建故事视图实体。 / Story factory: creates the story view entity.
///
/// 签名取 `&mut Window` 与 `&mut App`，与 `cx.new` 的闭包内部一致，
/// 使故事可以构造输入框之类需要 `Window` 的状态实体。 / The signature
/// takes `&mut Window` and `&mut App`, mirroring the inside of a `cx.new`
/// closure so stories can construct window-dependent state entities such
/// as inputs.
///
/// Params：
/// - `window`（`&mut Window`）：窗口 / window
/// - `cx`（`&mut App`）：应用上下文 / app context
pub type StoryFactory = fn(&mut Window, &mut App) -> AnyView;

/// 注册表条目。 / One registry entry.
pub struct StoryEntry {
    /// 侧栏显示名 / sidebar display name
    pub name: SharedString,
    /// 创建工厂 / creation factory
    pub factory: StoryFactory,
}

/// 画廊全部故事的注册表（按侧栏顺序）。 / The gallery's full story
/// registry (in sidebar order).
#[must_use]
pub fn story_registry() -> Vec<StoryEntry> {
    crate::stories::all_stories()
}
