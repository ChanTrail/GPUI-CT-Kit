//! 编辑动作及其默认键位绑定。
//!
//! 动作即命令结构体；其快捷键由 [`default_bindings`] 单独定义。
//! 请在应用启动时将该集合注册到应用的键位绑定中。提供的字段会把分发的命令转发给
//! [`EditableTextState`](crate::input::EditableTextState) 上的
//! [`EditableTextActionHandler`]。仅实现该 trait 并不会注册键位绑定。
//!
//! 标准的 [`EditableTextState`](crate::input::EditableTextState) 会执行每个动作所命名的操作：
//!
//! * 删除会先移除选区。无选区时，移除所请求的字素簇、词或硬行范围。
//!   硬行以换行符结束，而非软换行。
//! * 存在当前布局时，字素簇、词与可视行导航遵循已布局的文本；
//!   没有布局时回落到存储边界。文档起始与文档末尾命令始终使用存储边界。
//! * 删除使用逻辑范围，因此在双向文本中 `DeleteLeft` 删除的未必是
//!   `NavLeft` 会跨过的那个字素簇。方向选择从现有锚点扩展。
//! * 单行字段中 [`Enter`] 不执行任何操作，[`Tab`] 插入一个制表符；
//!   多行字段两者都插入对应字符。
//! * 输入被禁用时，导航、选择以及复制非空选区仍然可用；
//!   插入、删除、剪切与粘贴不执行任何操作。
//!
//! Editing actions and their default keyboard bindings.
//!
//! The actions are command structs; their shortcuts are defined separately by [`default_bindings`].
//! Register that collection in the app's key bindings at startup. The supplied fields forward
//! dispatched commands to [`EditableTextActionHandler`] on
//! [`EditableTextState`](crate::input::EditableTextState). Implementing the trait alone does
//! not register key bindings.
//!
//! The standard [`EditableTextState`](crate::input::EditableTextState) applies the operation
//! named by each action:
//!
//! * Deletion removes the selection. Without a selection, it removes the requested cluster, word, or
//!   hard-line range. Hard lines end at newlines, not soft wraps.
//! * With a current layout, cluster, word, and visual-line navigation follows the laid-out text.
//!   Without one, it falls back to storage boundaries. Document-start and document-end commands
//!   always use storage bounds.
//! * Deletion uses logical ranges, so in bidirectional text `DeleteLeft` need not remove the cluster
//!   that `NavLeft` would cross. Directional selection extends from the existing anchor.
//! * In a single-line field, [`Enter`] does nothing and [`Tab`] inserts a tab. A multi-line
//!   field inserts either character.
//! * With input disabled, navigation, selection, and copying a non-empty selection remain
//!   available; insertion, deletion, cut, and paste do nothing.
use gpui::{
    Action, App, InteractiveElement, KeyBinding, KeyBindingContextPredicate, SharedString,
    WeakEntity, Window,
};
use std::{any::TypeId, cell::RefCell, collections::HashMap, rc::Rc};

/// 一个共享键上下文下「动作—按键」绑定的通用集合。
///
/// 这是 gpui-ce `ActionBindingCollection` 的小型兼容实现，适配上游 GPUI 的
/// `KeyBinding::load`（后者需要访问应用的键盘映射）。
///
/// A generic collection of action-to-keystroke bindings for one shared key context.
///
/// This is a small compatibility implementation of gpui-ce's
/// `ActionBindingCollection`, adapted to upstream GPUI's `KeyBinding::load`,
/// which needs access to the application's keyboard mapper.
#[derive(Default)]
pub struct ActionBindingCollection {
    /// 按动作类型索引的绑定条目。 / Binding entries indexed by action type.
    entries: HashMap<TypeId, ActionBindingEntry>,
}

/// 单个动作的绑定条目。 / Binding entry for a single action.
struct ActionBindingEntry {
    /// 动作实例。 / The action instance.
    action: Box<dyn Action>,
    /// 绑定到该动作的按键列表。 / Keystrokes bound to the action.
    keystrokes: Vec<SharedString>,
}

impl ActionBindingCollection {
    /// 为集合中的动作添加一个按键。 / Adds a keystroke to an action in the collection.
    ///
    /// Params：
    /// - `keystrokes`（`impl Into<SharedString>`）：按键序列文本 / keystroke text
    pub fn with<A: Action + Default>(mut self, keystrokes: impl Into<SharedString>) -> Self {
        let action_id = TypeId::of::<A>();
        let entry = self.entries.entry(action_id);
        let entry = entry.or_insert_with(|| ActionBindingEntry {
            action: Box::new(A::default()),
            keystrokes: Vec::with_capacity(5),
        });
        entry.keystrokes.push(keystrokes.into());
        self
    }

    /// 为集合中的每个动作与按键创建键位绑定。
    /// Creates key bindings for every action and keystroke in this collection.
    ///
    /// Params：
    /// - `context`（`Option<&str>`）：绑定生效的键上下文 / key context in which the bindings are active
    /// - `cx`（`&App`）：应用上下文（提供平台键盘映射） / app context (provides the platform keyboard mapper)
    pub fn as_keybindings<'a>(
        &'a self,
        context: Option<&'a str>,
        cx: &'a App,
    ) -> impl Iterator<Item = KeyBinding> + 'a {
        let context_predicate =
            context.map(|context| KeyBindingContextPredicate::parse(context).unwrap().into());
        self.entries.values().flat_map(move |entry| {
            let context_predicate = context_predicate.clone();
            entry.keystrokes.iter().map(move |keystrokes| {
                KeyBinding::load(
                    keystrokes.as_str(),
                    entry.action.boxed_clone(),
                    context_predicate.clone(),
                    false,
                    None,
                    cx,
                )
                .expect("failed to load editable-text keybinding")
            })
        })
    }
}

/// 可编辑文本元素为其默认绑定设置的键上下文。
/// The key context that editable text elements set for their default bindings.
pub const DEFAULT_INPUT_CONTEXT: &str = "EditableText";

gpui::actions!(
    actions,
    [
        /// 清除选区，将光标移到起始位置，并移除字段焦点。 / Clears the selection, moves the caret to the start, and removes focus from the field.
        Escape,
        /// 在光标处插入换行符；单行字段中不执行任何操作。 / Inserts a newline at the caret position. Does nothing in a single-line field.
        Enter,
        /// 在光标处插入制表符。 / Inserts a tab character at the caret position.
        Tab,
        /// 删除选区；无选区时后退删除一个文本字素簇。 / Deletes the selection, or the preceding text cluster when nothing is selected.
        DeleteLeft,
        /// 删除选区；无选区时前向删除一个文本字素簇。 / Deletes the selection, or the following text cluster when nothing is selected.
        DeleteRight,
        /// 删除选区；无选区时后退删除至前一个词边界。 / Deletes the selection, or back to the preceding word boundary.
        DeleteWordLeft,
        /// 删除选区；无选区时前向删除至后一个词边界。 / Deletes the selection, or forward to the following word boundary.
        DeleteWordRight,
        /// 删除选区；无选区时删除光标至硬行起始的文本。 / Deletes the selection, or from the caret to the hard-line start.
        DeleteToLineStart,
        /// 删除选区；无选区时删除光标至硬行末尾的文本。 / Deletes the selection, or from the caret to the hard-line end.
        DeleteToLineEnd,
        /// 将光标左移一个文本字素簇。 / Moves the caret one text cluster to the left.
        NavLeft,
        /// 将光标右移一个文本字素簇。 / Moves the caret one text cluster to the right.
        NavRight,
        /// 上移一个可视行；单行字段移动到其唯一可视行的起始。 / Moves up one visual line. A single-line field moves to its only visual line's start.
        NavUp,
        /// 下移一个可视行；单行字段移动到其唯一可视行的末尾。 / Moves down one visual line. A single-line field moves to its only visual line's end.
        NavDown,
        /// 移动到当前硬行的起始，忽略软换行。 / Moves to the start of the current hard line, ignoring soft wraps.
        NavLineStart,
        /// 移动到当前硬行的末尾，忽略软换行。 / Moves to the end of the current hard line, ignoring soft wraps.
        NavLineEnd,
        /// 将光标移动到内容的起始。 / Moves the caret to the beginning of the content.
        NavDocumentStart,
        /// 将光标移动到内容的末尾。 / Moves the caret to the end of the content.
        NavDocumentEnd,
        /// 将光标左移一个词。 / Moves the caret one word to the left.
        NavWordLeft,
        /// 将光标右移一个词。 / Moves the caret one word to the right.
        NavWordRight,
        /// 选中全部文本内容。 / Selects all text content.
        SelectAll,
        /// 将选区向左扩展一个文本字素簇。 / Extends the selection one text cluster to the left.
        SelectLeft,
        /// 将选区向右扩展一个文本字素簇。 / Extends the selection one text cluster to the right.
        SelectRight,
        /// 将选区向上扩展一个可视行；单行字段中扩展到文档起始。 / Extends the selection up one visual line. In a single-line field, extends to the document start.
        SelectUp,
        /// 将选区向下扩展一个可视行；单行字段中扩展到文档末尾。 / Extends the selection down one visual line. In a single-line field, extends to the document end.
        SelectDown,
        /// 将选区扩展到内容的起始。 / Extends the selection to the beginning of the content.
        SelectDocumentStart,
        /// 将选区扩展到内容的末尾。 / Extends the selection to the end of the content.
        SelectDocumentEnd,
        /// 将选区向左扩展一个词。 / Extends the selection one word to the left.
        SelectWordLeft,
        /// 将选区向右扩展一个词。 / Extends the selection one word to the right.
        SelectWordRight,
        /// 剪切选区，或剪切当前硬行及一个相邻换行。 / Cuts the selection, or the current hard line and an adjacent line break.
        Cut,
        /// 复制选中文本；无选区时剪贴板保持不变。 / Copies selected text. With no selection, leaves the clipboard unchanged.
        Copy,
        /// 用剪贴板文本替换标记文本或选区，或插入到光标处。 / Replaces marked text or the selection with clipboard text, or inserts at the caret.
        Paste,
        /// 撤销上一次编辑；快速连续的编辑作为一步一起撤销。 / Undo the last edit. Edits made in quick succession undo together as one step.
        Undo,
        /// 重做上一次被撤销的编辑。 / Redo the last undone edit.
        Redo,
        /// 显示平台字符面板。 / Show the platform character palette.
        ShowCharacterPalette,
    ]
);

/// 创建可编辑文本动作的默认绑定集合。
/// 绑定的构建方式参见 [`ActionBindingCollection`]。
///
/// 在 macOS 上，Command+方向键绑定负责行与文档导航；其他平台上，
/// Home 与 End 负责行导航，Ctrl+Home 与 Ctrl+End 负责文档导航。
/// Enter 与 Tab 在所有平台均有绑定；单行字段忽略 Enter。
/// 下表绑定中，`secondary` 在 macOS 上表示 Command，在其他平台上表示 Control。
///
/// Creates the default binding collection for editable-text actions.
/// See [`ActionBindingCollection`] for how bindings are built.
///
/// On macOS, Command-arrow bindings handle line and document navigation. On other targets,
/// Home and End handle line navigation, while Ctrl+Home and Ctrl+End handle document navigation.
/// Enter and Tab are bound on every platform; single-line fields ignore Enter.
/// In the bindings below, `secondary` means Command on macOS and Control on
/// other platforms.
///
/// 表头：Action=动作，All=全平台，Other targets=其他平台。
/// Header: Action, All (all platforms), Other targets (non-macOS targets).
///
/// | Action                | All         | Other targets             | macOS           |
/// | --------------------- | ----------- | ------------------------- | --------------- |
/// | Escape                | escape      |                           |                 |
/// | Enter                 | enter       |                           |                 |
/// | Tab                   | tab         |                           |                 |
/// | DeleteLeft            | backspace   |                           |                 |
/// | DeleteRight           | delete      |                           |                 |
/// | DeleteWordLeft        |             | ctrl + backspace          | alt + backspace |
/// | DeleteWordRight       |             | ctrl + delete             | alt + delete    |
/// | DeleteToLineStart     |             | ctrl + shift + backspace  | cmd + backspace |
/// | DeleteToLineEnd       |             | ctrl + shift + delete     | ctrl + k        |
/// | NavLeft               | 🡄          |                           |                  |
/// | NavRight              | 🡆          |                           |                  |
/// | NavUp                 | 🡅          |                           |                  |
/// | NavDown               | 🡇          |                           |                  |
/// | NavLineStart          | shift + home | home                      | cmd + 🡄, cmd + shift + 🡄 |
/// | NavLineEnd            | shift + end  | end                       | cmd + 🡆, cmd + shift + 🡆 |
/// | NavDocumentStart      |             | ctrl + home               | cmd + 🡅         |
/// | NavDocumentEnd        |             | ctrl + end                | cmd + 🡇         |
/// | NavWordLeft           |             | ctrl + 🡄                 | alt + 🡄         |
/// | NavWordRight          |             | ctrl + 🡆                 | alt + 🡆         |
/// | SelectAll             |             | ctrl + a                  | cmd + a         |
/// | SelectLeft            | shift + 🡄  |                           |                  |
/// | SelectRight           | shift + 🡆  |                           |                  |
/// | SelectUp              | shift + 🡅  |                           |                  |
/// | SelectDown            | shift + 🡇  |                           |                  |
/// | SelectDocumentStart   |             | ctrl + shift + home       | cmd + shift + 🡅 |
/// | SelectDocumentEnd     |             | ctrl + shift + end        | cmd + shift + 🡇 |
/// | SelectWordLeft        |             | ctrl + shift + 🡄         | alt + shift + 🡄 |
/// | SelectWordRight       |             | ctrl + shift + 🡆         | alt + shift + 🡆 |
/// | Cut                   |             | ctrl + x                  | cmd + x          |
/// | Copy                  |             | ctrl + c                  | cmd + c          |
/// | Paste                 |             | ctrl + v                  | cmd + v          |
/// | Undo                  |             | ctrl + z                  | cmd + z          |
/// | Redo                  |             | ctrl + shift + z          | cmd + shift + z  |
/// | ShowCharacterPalette  |             | ctrl + space              | cmd + space      |
///
/// 该集合暂时无法移除默认按键；调用方可在将集合转换为键位绑定前，
/// 使用 [`ActionBindingCollection::with`]
/// 添加额外按键。
///
/// The collection cannot remove a default keystroke yet; callers can add additional
/// keystrokes with [`ActionBindingCollection::with`]
/// before converting the collection to key bindings.
///
/// TODO：集合尚未提供解绑默认按键的方式 / TODO: Collection does not supply a way to unbind a default keystroke
pub fn default_bindings() -> ActionBindingCollection {
    let mut bindings = ActionBindingCollection::default()
        .with::<DeleteLeft>("backspace")
        .with::<DeleteRight>("delete")
        .with::<Tab>("tab")
        .with::<Enter>("enter")
        .with::<NavLeft>("left")
        .with::<NavRight>("right")
        .with::<NavUp>("up")
        .with::<NavDown>("down")
        .with::<SelectAll>("secondary-a")
        .with::<SelectLeft>("shift-left")
        .with::<SelectRight>("shift-right")
        .with::<SelectUp>("shift-up")
        .with::<SelectDown>("shift-down")
        // Shift+Home 与 Shift+End 有意使用导航动作，使选区在请求的行边界处折叠。
        // Shift+Home and Shift+End intentionally use navigation actions so they collapse the
        // selection at the requested line boundary.
        .with::<NavLineStart>("shift-home")
        .with::<NavLineEnd>("shift-end")
        .with::<Copy>("secondary-c")
        .with::<Cut>("secondary-x")
        .with::<Paste>("secondary-v")
        .with::<Undo>("secondary-z")
        .with::<Redo>("secondary-shift-z")
        .with::<Escape>("escape")
        .with::<ShowCharacterPalette>("secondary-space");

    #[cfg(target_os = "macos")]
    {
        bindings = bindings
            .with::<DeleteWordLeft>("alt-backspace")
            .with::<DeleteWordRight>("alt-delete")
            .with::<DeleteToLineStart>("cmd-backspace")
            .with::<DeleteToLineEnd>("ctrl-k")
            // Mac 键盘没有 Home/End 键，因此 Command+方向键是行与文档导航的标准。
            // Mac keyboards have no Home/End keys, so Command-arrows are the standard for line
            // and document navigation.
            .with::<NavLineStart>("cmd-left")
            .with::<NavLineEnd>("cmd-right")
            .with::<NavDocumentStart>("cmd-up")
            .with::<NavDocumentEnd>("cmd-down")
            .with::<NavLineStart>("cmd-shift-left")
            .with::<NavLineEnd>("cmd-shift-right")
            .with::<SelectDocumentStart>("cmd-shift-up")
            .with::<SelectDocumentEnd>("cmd-shift-down")
            .with::<NavWordLeft>("alt-left")
            .with::<NavWordRight>("alt-right")
            .with::<SelectWordLeft>("alt-shift-left")
            .with::<SelectWordRight>("alt-shift-right");
    }

    #[cfg(not(target_os = "macos"))]
    {
        bindings = bindings
            .with::<DeleteWordLeft>("ctrl-backspace")
            .with::<DeleteWordRight>("ctrl-delete")
            .with::<DeleteToLineStart>("ctrl-shift-backspace")
            .with::<DeleteToLineEnd>("ctrl-shift-delete")
            .with::<NavLineStart>("home")
            .with::<NavLineEnd>("end")
            .with::<NavDocumentStart>("ctrl-home")
            .with::<NavDocumentEnd>("ctrl-end")
            .with::<SelectDocumentStart>("ctrl-shift-home")
            .with::<SelectDocumentEnd>("ctrl-shift-end")
            .with::<NavWordLeft>("ctrl-left")
            .with::<NavWordRight>("ctrl-right")
            .with::<SelectWordLeft>("ctrl-shift-left")
            .with::<SelectWordRight>("ctrl-shift-right");
    }

    bindings
}

/// 注册可编辑文本的默认键位绑定。 / Register the default editable-text key bindings.
///
/// Params：
/// - `cx`（`&mut App`）：应用上下文 / application context
pub fn init(cx: &mut App) {
    let bindings: Vec<_> = default_bindings()
        .as_keybindings(Some(DEFAULT_INPUT_CONTEXT), cx)
        .collect();
    cx.bind_keys(bindings);
}

/// 可编辑文本元素将动作分发到的编辑操作。
///
/// 元素会安装监听器，把分发的动作经由其状态实体转发到这些方法。
/// 编辑与指针方法默认不执行任何操作；请重写你的状态所支持的操作。
/// [`Self::show_character_palette`] 则默认打开平台字符面板。
///
/// The editing operations an editable-text element dispatches actions to.
///
/// The element installs listeners that forward dispatched actions through its state entity to
/// these methods. Editing and pointer methods do nothing by default; override the operations your
/// state supports. [`Self::show_character_palette`] instead opens the platform palette by default.
pub trait EditableTextActionHandler<Context>: Sized {
    /// 清除选区，将光标移到起始位置，并移除字段焦点。 / Clears the selection, moves the caret to the start, and removes focus from the field.
    ///
    /// Params：
    /// - `_`（`&Escape`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn escape(&mut self, _: &Escape, _w: &mut Window, _cx: &mut Context) {}

    /// 在光标处插入换行符；单行字段将其忽略。 / Inserts a newline at the caret. Single-line fields ignore it.
    ///
    /// Params：
    /// - `_`（`&Enter`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn insert_enter(&mut self, _: &Enter, _w: &mut Window, _cx: &mut Context) {}
    /// 在光标处插入制表符。 / Inserts a tab at the caret.
    ///
    /// Params：
    /// - `_`（`&Tab`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn insert_tab(&mut self, _: &Tab, _w: &mut Window, _cx: &mut Context) {}

    /// 删除选区；无选区时后退删除一个文本字素簇。 / Deletes the selection, or the preceding text cluster when nothing is selected.
    ///
    /// Params：
    /// - `_`（`&DeleteLeft`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn delete_left(&mut self, _: &DeleteLeft, _w: &mut Window, _cx: &mut Context) {}
    /// 删除选区；无选区时前向删除一个文本字素簇。 / Deletes the selection, or the following text cluster when nothing is selected.
    ///
    /// Params：
    /// - `_`（`&DeleteRight`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn delete_right(&mut self, _: &DeleteRight, _w: &mut Window, _cx: &mut Context) {}
    /// 删除选区；无选区时后退删除至前一个词边界。 / Deletes the selection, or the text back to the preceding word boundary.
    ///
    /// Params：
    /// - `_`（`&DeleteWordLeft`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn delete_word_left(&mut self, _: &DeleteWordLeft, _w: &mut Window, _cx: &mut Context) {}
    /// 删除选区；无选区时前向删除至后一个词边界。 / Deletes the selection, or the text forward to the following word boundary.
    ///
    /// Params：
    /// - `_`（`&DeleteWordRight`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn delete_word_right(&mut self, _: &DeleteWordRight, _w: &mut Window, _cx: &mut Context) {}
    /// 删除选区；无选区时删除光标至硬行起始的文本。 / Deletes the selection, or the text from the caret to the hard-line start.
    ///
    /// Params：
    /// - `_`（`&DeleteToLineStart`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn delete_to_line_start(&mut self, _: &DeleteToLineStart, _w: &mut Window, _cx: &mut Context) {}
    /// 删除选区；无选区时删除光标至硬行末尾的文本。 / Deletes the selection, or the text from the caret to the hard-line end.
    ///
    /// Params：
    /// - `_`（`&DeleteToLineEnd`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn delete_to_line_end(&mut self, _: &DeleteToLineEnd, _w: &mut Window, _cx: &mut Context) {}

    /// 将光标左移一个可视文本字素簇。 / Moves the caret one visual text cluster left.
    ///
    /// Params：
    /// - `_`（`&NavLeft`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_left(&mut self, _: &NavLeft, _w: &mut Window, _cx: &mut Context) {}
    /// 将光标右移一个可视文本字素簇。 / Moves the caret one visual text cluster right.
    ///
    /// Params：
    /// - `_`（`&NavRight`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_right(&mut self, _: &NavRight, _w: &mut Window, _cx: &mut Context) {}
    /// 上移一个可视行；单行字段移动到其唯一行的起始。 / Moves up one visual line. A single-line field moves to the start of its only line.
    ///
    /// Params：
    /// - `_`（`&NavUp`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_up(&mut self, _: &NavUp, _w: &mut Window, _cx: &mut Context) {}
    /// 下移一个可视行；单行字段移动到其唯一行的末尾。 / Moves down one visual line. A single-line field moves to the end of its only line.
    ///
    /// Params：
    /// - `_`（`&NavDown`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_down(&mut self, _: &NavDown, _w: &mut Window, _cx: &mut Context) {}
    /// 移动到当前硬行的起始，忽略软换行。 / Moves to the start of the current hard line, ignoring soft wraps.
    ///
    /// Params：
    /// - `_`（`&NavLineStart`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_line_start(&mut self, _: &NavLineStart, _w: &mut Window, _cx: &mut Context) {}
    /// 移动到当前硬行的末尾，忽略软换行。 / Moves to the end of the current hard line, ignoring soft wraps.
    ///
    /// Params：
    /// - `_`（`&NavLineEnd`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_line_end(&mut self, _: &NavLineEnd, _w: &mut Window, _cx: &mut Context) {}
    /// 移动到文档的起始。 / Moves to the start of the document.
    ///
    /// Params：
    /// - `_`（`&NavDocumentStart`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_start(&mut self, _: &NavDocumentStart, _w: &mut Window, _cx: &mut Context) {}
    /// 移动到文档的末尾。 / Moves to the end of the document.
    ///
    /// Params：
    /// - `_`（`&NavDocumentEnd`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_end(&mut self, _: &NavDocumentEnd, _w: &mut Window, _cx: &mut Context) {}
    /// 左移一个词（可视方向）。 / Moves one word visually left.
    ///
    /// Params：
    /// - `_`（`&NavWordLeft`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_left_word(&mut self, _: &NavWordLeft, _w: &mut Window, _cx: &mut Context) {}
    /// 右移一个词（可视方向）。 / Moves one word visually right.
    ///
    /// Params：
    /// - `_`（`&NavWordRight`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn nav_right_word(&mut self, _: &NavWordRight, _w: &mut Window, _cx: &mut Context) {}

    /// 选中整个文档。 / Selects the entire document.
    ///
    /// Params：
    /// - `_`（`&SelectAll`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_all(&mut self, _: &SelectAll, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区向左扩展一个可视文本字素簇。 / Extends the selection one visual text cluster left.
    ///
    /// Params：
    /// - `_`（`&SelectLeft`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_left(&mut self, _: &SelectLeft, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区向右扩展一个可视文本字素簇。 / Extends the selection one visual text cluster right.
    ///
    /// Params：
    /// - `_`（`&SelectRight`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_right(&mut self, _: &SelectRight, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区向上扩展一个可视行；单行字段扩展到文档起始。 / Extends the selection up one visual line. A single-line field extends to the document start.
    ///
    /// Params：
    /// - `_`（`&SelectUp`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_up(&mut self, _: &SelectUp, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区向下扩展一个可视行；单行字段扩展到文档末尾。 / Extends the selection down one visual line. A single-line field extends to the document end.
    ///
    /// Params：
    /// - `_`（`&SelectDown`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_down(&mut self, _: &SelectDown, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区扩展到文档的起始。 / Extends the selection to the start of the document.
    ///
    /// Params：
    /// - `_`（`&SelectDocumentStart`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_start(&mut self, _: &SelectDocumentStart, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区扩展到文档的末尾。 / Extends the selection to the end of the document.
    ///
    /// Params：
    /// - `_`（`&SelectDocumentEnd`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_end(&mut self, _: &SelectDocumentEnd, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区向左扩展一个词（可视方向）。 / Extends the selection one word visually left.
    ///
    /// Params：
    /// - `_`（`&SelectWordLeft`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_left_word(&mut self, _: &SelectWordLeft, _w: &mut Window, _cx: &mut Context) {}
    /// 将选区向右扩展一个词（可视方向）。 / Extends the selection one word visually right.
    ///
    /// Params：
    /// - `_`（`&SelectWordRight`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn select_right_word(&mut self, _: &SelectWordRight, _w: &mut Window, _cx: &mut Context) {}

    /// 剪切选区；无选区时剪切当前硬行及一个相邻换行。 / Cuts the selection, or the current hard line and an adjacent line break when nothing is selected.
    ///
    /// Params：
    /// - `_`（`&Cut`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn cut(&mut self, _: &Cut, _w: &mut Window, _cx: &mut Context) {}
    /// 复制选区；选区为空时剪贴板保持不变。 / Copies the selection, leaving the clipboard unchanged when the selection is empty.
    ///
    /// Params：
    /// - `_`（`&Copy`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn copy(&mut self, _: &Copy, _w: &mut Window, _cx: &mut Context) {}
    /// 用剪贴板文本替换 IME 标记范围或选区，或将其插入到光标处。 / Replaces an IME marked range or the selection with clipboard text, or inserts it at the caret.
    ///
    /// Params：
    /// - `_`（`&Paste`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn paste(&mut self, _: &Paste, _w: &mut Window, _cx: &mut Context) {}

    /// 撤销上一次编辑；快速连续的编辑会归为一组。 / Undoes the last edit, grouping quick successive edits.
    ///
    /// Params：
    /// - `_`（`&Undo`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn undo(&mut self, _: &Undo, _w: &mut Window, _cx: &mut Context) {}
    /// 重做上一次被撤销的编辑。 / Redoes the last undone edit.
    ///
    /// Params：
    /// - `_`（`&Redo`）：分发的动作 / the dispatched action
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn redo(&mut self, _: &Redo, _w: &mut Window, _cx: &mut Context) {}

    /// 显示平台字符面板。 / Shows the platform character palette.
    ///
    /// Params：
    /// - `_`（`&ShowCharacterPalette`）：分发的动作 / the dispatched action
    /// - `window`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _cx: &mut Context,
    ) {
        #[cfg(target_os = "macos")]
        window.show_character_palette();
        #[cfg(not(target_os = "macos"))]
        let _ = window;
    }

    /// 在字段内按下鼠标左键时调用。`text_position` 是相对于文本左上角的指针位置。
    /// Called when the left mouse button is pressed inside the field. `text_position`
    /// is the pointer position relative to the top-left of the text.
    ///
    /// Params：
    /// - `_event`（`&gpui::MouseDownEvent`）：鼠标按下事件 / mouse-down event
    /// - `_text_position`（`gpui::Point<gpui::Pixels>`）：相对于文本左上角的指针位置 / pointer position relative to the top-left of the text
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn on_mouse_down(
        &mut self,
        _event: &gpui::MouseDownEvent,
        _text_position: gpui::Point<gpui::Pixels>,
        _w: &mut Window,
        _cx: &mut Context,
    ) {
    }
    /// 在窗口中松开鼠标左键时调用，即使在字段之外。 / Called when the left mouse button is released in the window, even outside the field.
    ///
    /// Params：
    /// - `_event`（`&gpui::MouseUpEvent`）：鼠标松开事件 / mouse-up event
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn on_mouse_up(&mut self, _event: &gpui::MouseUpEvent, _w: &mut Window, _cx: &mut Context) {}
    /// 指针在窗口中移动时调用，包括拖动选区超出字段的范围。`text_position` 相对于文本左上角。
    /// Called when the pointer moves in the window, including beyond the field while dragging
    /// a selection. `text_position` is relative to the top-left of the text.
    ///
    /// Params：
    /// - `_event`（`&gpui::MouseMoveEvent`）：鼠标移动事件 / mouse-move event
    /// - `_text_position`（`gpui::Point<gpui::Pixels>`）：相对于文本左上角的指针位置 / pointer position relative to the top-left of the text
    /// - `_w`（`&mut Window`）：窗口 / the window
    /// - `_cx`（`&mut Context`）：上下文 / the context
    fn on_mouse_move(
        &mut self,
        _event: &gpui::MouseMoveEvent,
        _text_position: gpui::Point<gpui::Pixels>,
        _w: &mut Window,
        _cx: &mut Context,
    ) {
    }
}

/// 注册一个动作监听器：升级元素的状态实体，并将每个动作转发到对应的
/// [`EditableTextActionHandler`] 方法。
/// Registers an action listener that upgrades the element's state entity and forwards each
/// action to the corresponding [`EditableTextActionHandler`] method.
macro_rules! register_action {
    ($action_element:expr, $func:ident) => {{
        let entity_rc = $action_element.state_entity_rc().clone();
        $action_element
            .interactivity()
            .on_action(move |action, window, cx| {
                let weak_entity = entity_rc.borrow();
                if let Some(entity) = weak_entity.upgrade() {
                    entity.update(cx, |state, cx| {
                        state.$func(action, window, cx);
                    });
                }
            });
    }};
}

/// 将交互元素连接到其状态实体，并为所有可编辑文本动作注册监听器。
/// Connects an interactive element to its state entity and registers listeners for all
/// editable-text actions.
pub(super) trait EditableTextActionElement<State> {
    /// 返回状态实体的弱引用容器。 / Returns the cell holding the weak reference to the state entity.
    fn state_entity_rc(&self) -> &Rc<RefCell<WeakEntity<State>>>;

    /// 为全部可编辑文本动作注册监听转发。 / Registers forwarding listeners for all editable-text actions.
    fn register_actions(&mut self)
    where
        Self: InteractiveElement,
        State: for<'app> EditableTextActionHandler<gpui::Context<'app, State>>,
        State: 'static,
    {
        register_action!(self, escape);
        register_action!(self, insert_enter);
        register_action!(self, insert_tab);
        register_action!(self, delete_left);
        register_action!(self, delete_right);
        register_action!(self, delete_word_left);
        register_action!(self, delete_word_right);
        register_action!(self, delete_to_line_start);
        register_action!(self, delete_to_line_end);
        register_action!(self, nav_left);
        register_action!(self, nav_right);
        register_action!(self, nav_up);
        register_action!(self, nav_down);
        register_action!(self, nav_line_start);
        register_action!(self, nav_line_end);
        register_action!(self, nav_start);
        register_action!(self, nav_end);
        register_action!(self, nav_left_word);
        register_action!(self, nav_right_word);
        register_action!(self, select_all);
        register_action!(self, select_left);
        register_action!(self, select_right);
        register_action!(self, select_up);
        register_action!(self, select_down);
        register_action!(self, select_start);
        register_action!(self, select_end);
        register_action!(self, select_left_word);
        register_action!(self, select_right_word);
        register_action!(self, cut);
        register_action!(self, copy);
        register_action!(self, paste);
        register_action!(self, undo);
        register_action!(self, redo);
        register_action!(self, show_character_palette);
    }
}
