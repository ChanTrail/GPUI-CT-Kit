//! 可编辑文本的核心状态实体。
//! Core state entity for editable text.
//!
//! 本文件承载可编辑文本字段的文本存储、选区/光标、编辑历史、IME 组合、
//! 命中测试与滚动状态；它向元素层提供几何查询和编辑操作，并向平台输入
//! 系统暴露 `EntityInputHandler` 接口。
//! This file hosts the text storage, selection/caret, editing history, IME
//! composition, hit-testing, and scrolling state of an editable text field;
//! it exposes geometry queries and editing operations to the element layer and
//! the `EntityInputHandler` interface to the platform input system.

use crate::input::{
    CaretAffinity, CaretPosition, CaretSelection, CaretSelectionMovement, ShapedText,
    StringStorage, TextBoundary, TextDirection as Direction, TextMovement, TextRangeExt,
    TextSelectionKind, UnicodeTextStorage, actions::EditableTextActionHandler, caret::CaretNotify,
    history::EditableTextHistory, layout::EditableTextLayoutResult, utf16_to_utf8_offset,
};
use gpui::{
    App, Bounds, ClipboardItem, ClipboardKind, Context, ElementId, Entity, EntityInputHandler,
    EventEmitter, FocusHandle, Focusable, NavigationDirection, Pixels, Point, Subscription,
    UTF16Selection, Window, point,
};
use std::{borrow::Cow, ops::Range};

const CARET_PIXELS_EPSILON: Pixels = gpui::px(4.);

/// 选择操作作用的文本粒度。 / Text granularity targeted by a selection operation.
#[derive(Clone, Copy)]
enum SelectionGroup {
    /// 按词选择。 / Select by word.
    Word,
    /// 按硬行选择。 / Select by hard line.
    Line,
    /// 选择整个文档。 / Select the entire document.
    Document,
}

impl SelectionGroup {
    /// 返回该分组对应的布局选区类型；文档选择不依赖布局。
    /// Returns the layout selection kind for this group; document selection does not depend on layout.
    fn layout_kind(self) -> Option<TextSelectionKind> {
        match self {
            Self::Word => Some(TextSelectionKind::Word),
            Self::Line => Some(TextSelectionKind::HardLine),
            Self::Document => None,
        }
    }
}

/// 当前布局文档的版本落后于存储版本时使用的错误标记。
/// Error marker used when the current layout document is older than the storage version.
#[derive(Debug)]
struct OldDocumentVersion;

/// 拖拽选区期间显示的视觉光标。 / Visual caret displayed while dragging a selection.
#[derive(Clone, Copy)]
struct SelectionDragVisualCaret {
    /// `position` 作为显示光标时所对应的选区状态。
    /// The selection state for which `position` is the displayed caret.
    selection: CaretSelection,
    /// 指针正下方的光标位置。
    /// The caret position directly under the pointer.
    position: CaretPosition,
}

/// 可编辑文本字段的文本、选区和编辑状态。
/// The text, selection and editing state of an editable text field.
///
/// 创建状态、将其附加到元素以及观察编辑的方法，请参阅
/// [模块文档](crate::input)。
/// See the [module documentation](crate::input) for creating the state, attaching it to an
/// element, and observing edits.
pub struct EditableTextState {
    /// 后备文本存储，通常为 `StringStorage`；自定义存储可支持长文档。
    /// Backing text storage, usually `StringStorage`; custom storage can support long documents.
    storage: Box<dyn UnicodeTextStorage>,

    /// 此输入具有亲和性意识的选区，以及垂直导航期间保留的水平坐标。
    /// 光标即插入光标，锚点是选区的另一端点。该坐标从布局左边缘测量，
    /// 并会被除连续垂直移动之外的操作重置。
    /// This input's affinity-aware selection and horizontal coordinate retained during vertical
    /// navigation. The caret is the cursor, and the anchor is the other selection endpoint.
    /// The coordinate is measured from the layout's left edge and is reset by operations
    /// other than consecutive vertical movements.
    selection_movement: CaretSelectionMovement,

    /// IME 输入期间正在组合的 `storage` UTF-8 字节范围。
    /// UTF-8 byte range in `storage` being composed during IME input.
    marked_range: Option<Range<usize>>,

    /// 用户按住鼠标按钮选择文本（包括拖拽期间）时为 `true`。
    /// 在鼠标抬起或此输入失去焦点时清除。
    /// True while the user holds the mouse button to select text, including while dragging.
    /// Cleared on mouse-up or when this input loses focus.
    is_selecting: bool,
    /// 单击拖拽开始时捕获的光标。由于边缘处理可能移动
    /// `selection_movement.result.anchor`，因此由
    /// `adjust_drag_endpoint_at_visual_line_edge` 复用。
    /// Caret captured at single-click drag start. Reused by
    /// `adjust_drag_endpoint_at_visual_line_edge` because edge handling can shift
    /// `selection_movement.result.anchor`.
    selection_drag_anchor: Option<CaretPosition>,
    /// 当前拖拽选区中与指针对齐的光标。
    /// The pointer-aligned caret for the current drag selection.
    selection_drag_visual_caret: Option<SelectionDragVisualCaret>,
    /// 上一次点击相对于此元素的位置，用于匹配邻近点击。
    /// Last click's position relative to this element, used to match nearby clicks.
    last_click_position: Option<Point<Pixels>>,
    /// 连续邻近点击的次数，用于选择单击、双击或三击行为。
    /// Count of consecutive nearby clicks, used to choose single, double, or triple-click behavior.
    click_count: usize,

    /// 输入实体的焦点句柄。 / Focus handle of the input entity.
    focus_handle: FocusHandle,
    /// 失焦时清理选区的订阅，在首次注册后保留。
    /// Subscription that clears the selection on blur, retained after first registration.
    blur_subscription: Option<Subscription>,
    /// 撤销/重做历史；`None` 表示不记录历史。
    /// Undo/redo history; `None` means history is not recorded.
    history: Option<EditableTextHistory>,
    /// UTF-8 偏移与辅助功能字符索引之间的映射缓存。
    /// Cached mapping between UTF-8 offsets and accessibility character indices.
    accessibility_text_metrics: AccessibilityTextMetrics,

    /// 元素层最近一次布局产生的几何与交互状态。
    /// Geometry and interaction state produced by the element layer's most recent layout.
    pub(super) layout_data: EditableTextLayoutResult,
}

impl EventEmitter<CaretNotify> for EditableTextState {}

/// [`EditableTextState`] 的文本改变后发出的事件。
/// Event emitted after the text of an [`EditableTextState`] changes.
///
/// 使用 `cx.subscribe` 订阅，以响应键入、粘贴、剪切、删除和 [`EditableTextState::emplace`]。
/// 事件在变更之后发出，因此不能拒绝或净化输入。
/// Subscribe with `cx.subscribe` to react to typing, paste, cut, deletion, and [`EditableTextState::emplace`].
/// The event comes after the change, so it can't reject or sanitize input.
pub struct TextChanged;
impl EventEmitter<TextChanged> for EditableTextState {}

impl Focusable for EditableTextState {
    /// 返回用于聚焦此输入状态的焦点句柄。
    /// Returns the focus handle used to focus this input state.
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl AsRef<str> for EditableTextState {
    /// 以字符串切片查看当前文本。
    /// Views the current text as a string slice.
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl EditableTextState {
    /// 返回当前视图中存放在 `key` 下的状态，首次使用时创建。
    /// Returns the state stored under `key` in the current view, creating it on first use.
    ///
    /// 新状态持有空的 [`StringStorage`]。只要连续帧中渲染具有相同 `key` 的元素，
    /// 状态就会保留。使用 [`Self::use_keyed_init`] 可携带初始文本启动。
    /// A new state holds an empty [`StringStorage`]. The state is kept as long as an element
    /// with the same `key` is rendered in consecutive frames. Use [`Self::use_keyed_init`]
    /// to start with text.
    ///
    /// Params：
    /// - `key`（`impl Into<ElementId>`）：状态的元素键 / element key of the state
    /// - `window`（`&mut Window`）：窗口上下文 / window context
    /// - `cx`（`&mut App`）：应用上下文 / application context
    pub fn use_keyed(key: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        Self::use_keyed_init(key, window, cx, |_, _| StringStorage::default())
    }

    /// 返回存放在 `key` 下的状态，首次使用时通过 `init` 创建。
    /// Returns the state stored under `key`, creating it with `init` on first use.
    ///
    /// 状态的键控方式及跨帧保留规则请参阅 [`Window::use_keyed_state`]；
    /// `init` 遵循相同的一次性执行行为。
    /// See [`Window::use_keyed_state`] for how the state is keyed and kept across frames; `init`
    /// follows the same one-time behavior.
    ///
    /// ```
    /// # use gpui::{RenderOnce, Window, App, IntoElement, ElementId};
    /// # use gpui_ct_kit_base::input::{EditableTextState, StringStorage, editable_text};
    /// pub struct Form;
    /// impl RenderOnce for Form {
    ///     fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
    ///         let field_a_id = ElementId::from("field_a");
    ///         let field_a = EditableTextState::use_keyed_init(field_a_id.clone(), window, cx,
    ///             |_window, _cx| StringStorage::from("this is some default editable text content"));
    ///         editable_text(field_a_id).state(field_a.downgrade())
    ///     }
    /// }
    /// ```
    ///
    /// Params：
    /// - `key`（`impl Into<ElementId>`）：状态的元素键 / element key of the state
    /// - `window`（`&mut Window`）：窗口上下文 / window context
    /// - `cx`（`&mut App`）：应用上下文 / application context
    /// - `init`（`F`）：首次创建状态时调用一次的存储初始化闭包 / one-time storage-initialization closure invoked when the state is first created
    pub fn use_keyed_init<F, StorageType>(
        key: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
        init: F,
    ) -> Entity<Self>
    where
        F: 'static + FnOnce(&mut Window, &mut Context<'_, EditableTextState>) -> StorageType,
        StorageType: 'static + UnicodeTextStorage,
    {
        window.use_keyed_state(key, cx, |window, cx| Self::new(init(window, cx), cx))
    }

    /// 创建一个将文本存放在 `storage` 中的状态。
    /// Creates a state that stores its text in `storage`.
    ///
    /// 该状态不绑定到元素，也不会自行跨帧保留；因此应在渲染函数中使用
    /// [`Self::use_keyed`] 或 [`Self::use_keyed_init`]。通过 `cx.new` 调用它，例如：
    /// The state isn't tied to an element. It is not kept across frames by itself, so
    /// use [`Self::use_keyed`] or [`Self::use_keyed_init`] inside a render function. Call
    /// this through `cx.new`, for example:
    /// ```
    /// # use gpui::{AppContext, Window, App, Entity};
    /// # use gpui_ct_kit_base::input::{StringStorage, EditableTextState};
    /// # fn new(_window: &mut Window, cx: &mut App) -> Entity<EditableTextState> {
    /// cx.new(|cx| EditableTextState::new(StringStorage::default(), cx))
    /// # }
    /// ```
    ///
    /// Params：
    /// - `storage`（`impl UnicodeTextStorage + 'static`）：初始文本存储 / initial text storage
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn new(storage: impl UnicodeTextStorage + 'static, cx: &mut Context<Self>) -> Self {
        let accessibility_text_metrics = AccessibilityTextMetrics::new(storage.content_utf8());

        Self {
            storage: Box::new(storage),

            selection_movement: CaretSelectionMovement::default(),
            marked_range: None,

            is_selecting: false,
            selection_drag_anchor: None,
            selection_drag_visual_caret: None,
            last_click_position: None,
            click_count: 0,

            focus_handle: cx.focus_handle(),
            blur_subscription: None,
            // TODO：怎样才最适合让用户通过元素配置此项？
            // TODO: what is the best way to give users access to configure this via element
            history: Some(EditableTextHistory::default()),
            accessibility_text_metrics,

            layout_data: EditableTextLayoutResult::default(),
        }
    }

    /// 以字符串切片返回 [`storage`](crate::input::UnicodeTextStorage) 的当前内容。
    /// Returns the current contents of the [`storage`](crate::input::UnicodeTextStorage)
    /// as a string slice.
    pub fn as_str(&self) -> &str {
        self.storage.content_utf8()
    }

    /// 返回存储版本；文本每次变化时该版本都会改变。
    /// Returns the version of the storage, which changes whenever the text does.
    pub fn version(&self) -> u16 {
        self.storage.version()
    }

    /// 用 `content` 替换全部文本，并将光标移动到其末尾。
    /// Replaces all of the text with `content`, and moves the caret to its end.
    ///
    /// 这是程序化编辑。它会发出 [`TextChanged`]，并像键入编辑一样可撤销。
    /// This is a programmatic edit. It emits [`TextChanged`] and can be undone
    /// like a typed edit.
    ///
    /// Params：
    /// - `content`（`&str`）：用于替换全文的新文本 / new text replacing the entire contents
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn emplace(&mut self, content: &str, cx: &mut Context<Self>) {
        let len = self.storage.content_utf8().len();
        self.replace_text(0..len, content);
        self.emit_text_changed(cx);
        cx.notify();
    }

    /// 以规范的逻辑顺序 UTF-8 字节范围返回当前选区。
    /// Returns the current selection as a canonical logical-order UTF-8 byte range.
    pub(super) fn selected_byte_range(&self) -> Range<usize> {
        self.selection_movement.result.byte_range()
    }

    /// 返回当前具有亲和性的光标选区。 / Returns the current affinity-aware caret selection.
    pub(super) fn caret_selection(&self) -> CaretSelection {
        self.selection_movement.result
    }

    /// 替换当前选区，并清除垂直导航保留的水平坐标。
    /// Replaces the current selection and clears the horizontal coordinate retained for vertical navigation.
    ///
    /// Params：
    /// - `selection`（`impl Into<CaretSelection>`）：要设置的新选区 / new selection to set
    fn set_selection(&mut self, selection: impl Into<CaretSelection>) {
        self.selection_movement = CaretSelectionMovement {
            result: selection.into(),
            vertical_navigation_x: None,
        };
    }

    /// 幂等地注册失焦观察器，使输入在失去焦点后清除选区。
    /// Idempotently registers the blur observer so the input clears its selection after losing focus.
    ///
    /// Params：
    /// - `window`（`&mut Window`）：窗口上下文 / window context
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub(super) fn observe_blur(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.blur_subscription.is_some() {
            return;
        }

        let focus_handle = self.focus_handle.clone();
        let subscription = cx.on_blur(&focus_handle, window, |_state, window, cx| {
            cx.defer_in(window, |state, _window, cx| {
                state.clear_selection(cx);
            });
        });
        self.blur_subscription = Some(subscription);
    }

    /// 将选区折叠到光标处，并重置鼠标选择跟踪状态。
    /// Collapses the selection to the caret and resets mouse-selection tracking state.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.set_selection(self.caret_selection().caret);
        self.is_selecting = false;
        self.selection_drag_anchor = None;
        self.selection_drag_visual_caret = None;
        self.last_click_position = None;
        self.click_count = 0;

        cx.notify();
    }

    /// 返回当前应显示的光标，拖拽期间优先使用指针对齐的视觉光标。
    /// Returns the caret that should currently be displayed, preferring the pointer-aligned visual caret during drags.
    pub(super) fn visible_caret(&self) -> CaretPosition {
        match self.selection_drag_visual_caret {
            Some(drag_caret) if drag_caret.selection == self.selection_movement.result => {
                drag_caret.position
            }
            _ => self.caret_selection().caret,
        }
    }

    /// 返回用于字符操作的 IME 标记范围。
    /// Returns the IME marked range for character operations.
    pub(super) fn marked_range(&self) -> Option<Range<usize>> {
        self.marked_range.clone()
    }

    /// 返回辅助功能使用的文本度量缓存。
    /// Returns the cached text metrics used for accessibility.
    pub(super) fn accessibility_text_metrics(&self) -> &AccessibilityTextMetrics {
        &self.accessibility_text_metrics
    }
}

/// 辅助功能所需的字符索引与 UTF-8 字节偏移映射。
/// Mapping between character indices and UTF-8 byte offsets required by accessibility.
pub(super) struct AccessibilityTextMetrics {
    /// 每个 Unicode 字符的 UTF-8 长度，按字符索引排列。
    /// UTF-8 length of each Unicode character, indexed by character index.
    pub(super) character_lengths: Vec<u8>,
    /// 每个字符起始位置的 UTF-8 字节偏移，末尾额外包含文本长度。
    /// UTF-8 byte offset at the start of each character, with the text length appended at the end.
    byte_offsets: Vec<usize>,
}

impl AccessibilityTextMetrics {
    /// 从初始文本构建辅助功能度量。
    /// Builds accessibility metrics from the initial text.
    ///
    /// Params：
    /// - `text`（`&str`）：要建立索引的文本 / text to index
    fn new(text: &str) -> Self {
        let mut metrics = Self {
            character_lengths: Vec::new(),
            byte_offsets: Vec::new(),
        };
        metrics.refresh(text);

        metrics
    }

    /// 重建字符长度与字节偏移缓存，使缓存与当前文本一致。
    /// Rebuilds the character-length and byte-offset caches so they match the current text.
    ///
    /// Params：
    /// - `text`（`&str`）：当前完整文本 / current full text
    fn refresh(&mut self, text: &str) {
        self.character_lengths.clear();
        self.byte_offsets.clear();

        for (offset, character) in text.char_indices() {
            self.character_lengths.push(character.len_utf8() as u8);
            self.byte_offsets.push(offset);
        }

        self.byte_offsets.push(text.len());
    }

    /// 将选区的锚点和光标的 UTF-8 偏移转换为辅助功能字符索引。
    /// Converts the selection anchor and caret UTF-8 offsets into accessibility character indices.
    ///
    /// Params：
    /// - `selection`（`CaretSelection`）：要转换的选区 / selection to convert
    pub(super) fn character_indices_for_selection(
        &self,
        selection: CaretSelection,
    ) -> (usize, usize) {
        let byte_to_character = |offset: usize| {
            self.byte_offsets
                .partition_point(|byte_offset| *byte_offset <= offset)
                .saturating_sub(1)
        };

        (
            byte_to_character(selection.anchor.index),
            byte_to_character(selection.caret.index),
        )
    }
}

impl EditableTextState {
    /// 替换存储中的范围，并同步刷新辅助功能文本度量。
    /// Replaces a range in storage and refreshes the accessibility text metrics in step.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：要替换的 UTF-8 字节范围 / UTF-8 byte range to replace
    /// - `text`（`&str`）：插入该范围的新文本 / new text inserted into the range
    fn replace_storage_range(&mut self, range: Range<usize>, text: &str) {
        self.storage.replace_range(range, text);
        self.accessibility_text_metrics
            .refresh(self.storage.content_utf8());
    }

    /// 根据字段规则验证/净化传入文本。
    /// Validates/sanitizes incoming text according to the rules of the field.
    ///
    /// Params：
    /// - `_range`（`&Range<usize>`）：将被替换的 UTF-8 字节范围（当前未使用） / UTF-8 byte range being replaced (currently unused)
    /// - `text_to_insert`（`&'text str`）：待插入的原始文本 / raw text to insert
    fn validate_incoming_text<'text>(
        &self,
        _range: &Range<usize>,
        text_to_insert: &'text str,
    ) -> Cow<'text, str> {
        // TODO：应用文本净化，理想情况下使用外部提供的实现。
        // 可选或选择加入的净化示例包括：
        // - 单行字段应移除 `\n` 和 `\r`
        // - 最大 UTF-8 长度
        // - 仅数字
        // 还应考虑验证支持，例如：
        // - 完整语法评估（如密码）
        // - 符合正则或数学规则（如 SSN、电话号码、电子邮件等）
        // TODO: Apply text sanitization, ideally using externally-sourced implementations.
        // Example optional or opt-in sanitization includes:
        // - single-line fields should prune `\n` and `\r`
        // - maximum UTF-8 length
        // - numbers only
        // should also consider validation support, for features such as:
        // - total syntax evaluation (e.g. passwords)
        // - conforms to regex or math (e.g. ssn, phone number, email, etc)
        let mut text_to_insert = Cow::Borrowed(text_to_insert);

        if !self.layout_data.supports_multiline {
            text_to_insert = Cow::Owned(text_to_insert.replace("\n", "").replace("\r", ""));
        }

        /* 以下是从 gpuikit 采样的最大长度实现示例。
        A sample implementation of max-length sampled from gpuikit:
        // 预先决定有效的新文本（遵循 `max_length`）。
        // 这避免了“先应用再截断”的路径；该路径会让光标越过末尾。
        // Decide the effective new text up front (honouring `max_length`).
        // This avoids the "apply, then truncate" path which would leave the caret past the end.
        let max_length = None::<usize>;
        if let Some(cap) = max_length {
            let existing_len = self.as_str().len() - (range.end - range.start);
            let room = cap.saturating_sub(existing_len);
            text_to_insert = &text_to_insert[..text_to_insert.len().min(room)];
        }
        */

        // 目前此函数实质上是空操作。
        // for now, this function is no-op
        text_to_insert
    }

    /// 记录历史变更并在存储中执行文本替换的内部方法。
    /// 选区会移动到插入文本末尾，并清除 IME 标记范围。
    /// Internal method to record historical changes and perform text replacement in storage.
    /// Selection is moved to the end of the inserted text and the IME marked range is cleared.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：要替换的 UTF-8 字节范围 / UTF-8 byte range to replace
    /// - `text_to_insert`（`&str`）：插入的文本 / text to insert
    fn replace_text(&mut self, range: Range<usize>, text_to_insert: &str) {
        let affinity = CaretAffinity::from(text_to_insert);

        self.replace_text_with_affinity(range, text_to_insert, affinity);
    }

    /// 使用显式光标亲和性替换文本，并把选区折叠到插入内容末尾。
    /// Replaces text with an explicit caret affinity and collapses the selection to the end of the inserted content.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：要替换的 UTF-8 字节范围 / UTF-8 byte range to replace
    /// - `text_to_insert`（`&str`）：插入的文本 / text to insert
    /// - `affinity`（`CaretAffinity`）：编辑后光标的亲和性 / caret affinity after the edit
    fn replace_text_with_affinity(
        &mut self,
        range: Range<usize>,
        text_to_insert: &str,
        affinity: CaretAffinity,
    ) {
        let end_pos = range.start + text_to_insert.len();
        self.record_history(range.clone(), text_to_insert.len());
        self.replace_storage_range(range, text_to_insert);

        self.set_selection(CaretPosition::from((end_pos, affinity)));
        self.marked_range = None;
    }

    /// 发出文本已改变事件。
    /// Emits the text-changed event.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn emit_text_changed(&self, cx: &mut Context<Self>) {
        cx.emit(TextChanged);
    }
}

// 屏幕空间（文本布局引擎输出）与字符串空间转换器。
// Screen space (text layout engine output) & String space transformers
impl EditableTextState {
    /// 返回与当前存储版本匹配的布局文档；版本过期时返回 [`OldDocumentVersion`]。
    /// Returns the layout document matching the current storage version, or [`OldDocumentVersion`] when it is stale.
    fn current_document(&self) -> Result<&ShapedText, OldDocumentVersion> {
        if self.layout_data.state.last_seen_storage_version != self.storage.version() {
            return Err(OldDocumentVersion);
        }

        Ok(self
            .layout_data
            .document
            .as_deref()
            .expect("editable text layout invariant violated: current version has no document"))
    }

    /// 将光标位置转换为元素内容坐标系中的像素点。
    /// Converts a caret position into a pixel point in the element's content coordinate space.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：要定位的光标 / caret to locate
    fn point_for_caret(&self, caret: CaretPosition) -> Option<Point<Pixels>> {
        self.current_document()
            .ok()?
            .visual_position_for_caret(caret, self.layout_data.line_height)
            .map(|point| point + self.layout_data.document_offset)
    }

    /// 使用当前文本布局返回删除命令应移除的存储范围。
    /// 当前布局无法提供该范围时返回 `None`。
    /// Returns the storage range a deletion command should remove using the current text layout.
    /// Returns `None` when the current layout cannot provide the range.
    ///
    /// Params：
    /// - `direction`（`NavigationDirection`）：删除方向 / deletion direction
    /// - `boundary`（`TextBoundary`）：删除到达的文本边界 / text boundary reached by deletion
    fn deletion_range_from_layout(
        &self,
        direction: NavigationDirection,
        boundary: TextBoundary,
    ) -> Option<Range<usize>> {
        let document = self.current_document().ok()?;
        let caret = self.caret_selection().caret;

        let movement = match (direction, boundary) {
            (NavigationDirection::Back, TextBoundary::Cluster) => {
                return document
                    .logical_cluster_before(caret)
                    .filter(|range| !range.is_empty() && self.as_str().contains_range(range));
            }
            (NavigationDirection::Forward, TextBoundary::Cluster) => {
                return document
                    .logical_cluster_after(caret)
                    .filter(|range| !range.is_empty() && self.as_str().contains_range(range));
            }
            (NavigationDirection::Back, TextBoundary::Word) => {
                Direction::Left.with_boundary(TextBoundary::Word)
            }
            (NavigationDirection::Forward, TextBoundary::Word) => {
                Direction::Right.with_boundary(TextBoundary::Word)
            }
            (NavigationDirection::Back, TextBoundary::HardLine) => {
                Direction::Start.with_boundary(TextBoundary::HardLine)
            }
            (NavigationDirection::Forward, TextBoundary::HardLine) => {
                Direction::End.with_boundary(TextBoundary::HardLine)
            }
            (_, TextBoundary::VisualLine) => return None,
            (_, TextBoundary::Document) => return None,
        };

        let target = document.caret_movement(caret, movement, None).result.index;

        Some(target.min(caret.index)..target.max(caret.index))
    }

    /// 返回最接近给定像素点的光标。空文本返回默认光标，
    /// 布局过期时返回文本末尾。
    /// Returns the caret closest to the provided pixel-point. Empty text gives the default caret,
    /// and a layout that is out of date gives the end of the text.
    ///
    /// Params：
    /// - `point`（`Point<Pixels>`）：布局坐标系中的像素点 / pixel point in layout coordinates
    /// - `line_height`（`Pixels`）：当前行高 / current line height
    fn caret_for_pixel_point(&self, point: Point<Pixels>, line_height: Pixels) -> CaretPosition {
        let storage_len_utf8 = self.as_str().len();
        if storage_len_utf8 == 0 {
            return CaretPosition::default();
        }

        let Ok(document) = self.current_document() else {
            return CaretPosition::attached_to_previous_cluster(storage_len_utf8);
        };

        document
            .closest_caret_for_pixel_point(point, line_height)
            .unwrap_or_else(|closest| closest)
    }

    /// 返回最接近给定像素点的 UTF-8 字节偏移。
    /// Returns the UTF-8 byte offset closest to the provided pixel point.
    ///
    /// Params：
    /// - `point`（`Point<Pixels>`）：布局坐标系中的像素点 / pixel point in layout coordinates
    /// - `line_height`（`Pixels`）：当前行高 / current line height
    fn index_for_pixel_point(&self, point: Point<Pixels>, line_height: Pixels) -> usize {
        self.caret_for_pixel_point(point, line_height).index
    }

    /// 以 `opposite_endpoint` 作为选区另一端，返回 `endpoint` 对应的光标。
    /// 跨越可视行时，它会把上一行的末尾映射到其开头，或把下一行的开头映射到其末尾；
    /// 否则原样返回 `endpoint`。
    /// Returns the caret for `endpoint`, using `opposite_endpoint` as the selection's other end.
    /// Across visual lines, it maps an upper line's end to its start or a lower line's start to its
    /// end; otherwise, it returns `endpoint` unchanged.
    ///
    /// Params：
    /// - `endpoint`（`CaretPosition`）：正在调整的拖拽端点 / drag endpoint being adjusted
    /// - `opposite_endpoint`（`CaretPosition`）：选区的另一端点 / opposite endpoint of the selection
    fn adjust_drag_endpoint_at_visual_line_edge(
        &self,
        endpoint: CaretPosition,
        opposite_endpoint: CaretPosition,
    ) -> CaretPosition {
        let Ok(document) = self.current_document() else {
            return endpoint;
        };

        let line_height = self.layout_data.line_height;
        let Some(endpoint_visual_position) =
            document.visual_position_for_caret(endpoint, line_height)
        else {
            return endpoint;
        };
        let Some(opposite_visual_position) =
            document.visual_position_for_caret(opposite_endpoint, line_height)
        else {
            return endpoint;
        };

        let (endpoint_edge, target_edge) =
            if opposite_visual_position.y > endpoint_visual_position.y {
                (
                    Direction::End.with_boundary(TextBoundary::VisualLine),
                    Direction::Start.with_boundary(TextBoundary::VisualLine),
                )
            } else if opposite_visual_position.y < endpoint_visual_position.y {
                (
                    Direction::Start.with_boundary(TextBoundary::VisualLine),
                    Direction::End.with_boundary(TextBoundary::VisualLine),
                )
            } else {
                return endpoint;
            };

        if document
            .caret_movement(endpoint, endpoint_edge, None)
            .result
            .index
            != endpoint.index
        {
            return endpoint;
        }

        document.caret_movement(endpoint, target_edge, None).result
    }

    /// 查找光标的像素点；布局不可用时返回原点。
    /// Finds the pixel point for a caret, returning the origin when layout is unavailable.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：要定位的光标 / caret to locate
    fn find_point_for_caret(&self, caret: CaretPosition) -> Point<Pixels> {
        self.point_for_caret(caret).unwrap_or_default()
    }

    /// 计算无选区剪切操作应使用的整行范围，并尽可能包含行尾换行。
    /// Computes the whole-line range used by a cut operation without a selection, including the trailing newline when possible.
    fn line_range_for_cut(&self) -> Range<usize> {
        let caret = self.caret_selection().caret;
        let mut range = match self.current_document() {
            Ok(document) => {
                let [start, end] = [Direction::Start, Direction::End].map(|direction| {
                    let movement = direction.with_boundary(TextBoundary::HardLine);

                    document.caret_movement(caret, movement, None).result.index
                });

                start.min(end)..start.max(end)
            }
            Err(OldDocumentVersion) => {
                let [start, end] =
                    [NavigationDirection::Back, NavigationDirection::Forward].map(|direction| {
                        self.storage.offset_from_caret(
                            caret.index,
                            direction,
                            TextBoundary::HardLine,
                        )
                    });

                start..end
            }
        };

        let adjustment = if range.end < self.as_str().len() {
            Some((&mut range.end, NavigationDirection::Forward))
        } else if range.start > 0 {
            Some((&mut range.start, NavigationDirection::Back))
        } else {
            None
        };

        if let Some((endpoint, direction)) = adjustment {
            *endpoint = self
                .storage
                .offset_from_caret(*endpoint, direction, TextBoundary::Cluster);
        }

        range
    }
}

// 内部用户动作 / 逻辑处理器。
// Internal user action / logical processors
impl EditableTextState {
    /// 必要时更新延迟滚动偏移，使可见光标进入滚动视口。
    /// Updates the deferred scroll offset when needed so the visible caret enters the scroll viewport.
    fn scroll_to_caret(&mut self) {
        if self.layout_data.scroll_bounds.is_empty() {
            return;
        }
        let Some(content_size) = self.layout_data.state.size else {
            return;
        };

        // point 将相对于 content_size，可能位于也可能不在当前 scroll_bounds 内。
        // point will be relative to content_size, and may or may not be within the current scroll_bounds
        let point = self.find_point_for_caret(self.visible_caret());

        // 此 scroll_offset 与 gpui 其余部分不同：它存储在正实数空间
        // （interactivity 将其存储为负数）。
        // this scroll_offset diverges from the rest of gpui, as it is stored in the
        // positive real number space (interactivity stores it in the negatives)
        let mut scroll_offset = Cow::Borrowed(&self.layout_data.scroll_bounds.origin);

        if self.layout_data.scroll_bounds.contains(&point) {
            return;
        }

        // 目前没有其他“移动包围盒原点以包含 <point>”的现成方法，但这里实际做的就是这件事。
        // No existing "shift bounds origin so <point> is contained", but that is effectively what this does
        if point.x < self.layout_data.scroll_bounds.left() {
            scroll_offset.to_mut().x = point.x;
        }
        if point.y < self.layout_data.scroll_bounds.top() {
            scroll_offset.to_mut().y = point.y;
        }
        let right = self.layout_data.scroll_bounds.right();
        if point.x > right {
            scroll_offset.to_mut().x += point.x - right;
        }
        let bottom = self.layout_data.scroll_bounds.bottom();
        let point_bottom = point.y + self.layout_data.line_height;
        if point_bottom > bottom {
            let delta = point_bottom - bottom;
            scroll_offset.to_mut().y += delta;
        }

        if let Cow::Owned(mut offset) = scroll_offset {
            offset.x = offset.x.clamp(Pixels::ZERO, content_size.width);
            offset.y = offset.y.clamp(Pixels::ZERO, content_size.height);
            self.layout_data.next_scroll_offset = Some(offset);
        }
    }

    /// 将光标移动到 UTF-8 字节偏移 `caret_pos`，并清除选区。
    /// Moves the caret to `caret_pos`, a UTF-8 byte offset. Clears the selection.
    ///
    /// 超出文本末尾的位置会将光标移动到末尾。如果光标所在行不在视口内，
    /// 视图将在下一帧滚动。
    /// A position past the end of the text moves the caret to the end. The view
    /// scrolls on the next frame if the caret's line is out of view.
    ///
    /// Params：
    /// - `caret_pos`（`usize`）：目标 UTF-8 字节偏移 / target UTF-8 byte offset
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn move_to(&mut self, caret_pos: usize, cx: &mut Context<Self>) {
        self.move_to_caret(self.caret_for_index(caret_pos), cx);
    }

    /// 将光标移动到已带亲和性的位置，并清除选区。
    /// Moves the caret to an affinity-aware position and clears the selection.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：目标光标位置 / target caret position
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn move_to_caret(&mut self, caret: CaretPosition, cx: &mut Context<Self>) {
        self.apply_selection_movement(self.selection_movement.move_or_select_to(caret, false), cx);
    }

    /// 将 UTF-8 字节偏移转换为附带合适字素亲和性的光标位置。
    /// Converts a UTF-8 byte offset into a caret position with suitable grapheme affinity.
    ///
    /// Params：
    /// - `caret_pos`（`usize`）：要转换的 UTF-8 字节偏移 / UTF-8 byte offset to convert
    fn caret_for_index(&self, caret_pos: usize) -> CaretPosition {
        let len = self.storage.content_utf8().len();
        let index = caret_pos.min(len);

        if index > 0 && index == len {
            CaretPosition::attached_to_previous_cluster(index)
        } else {
            CaretPosition::attached_to_next_cluster(index)
        }
    }

    /// 从锚点把选区扩展到 UTF-8 字节偏移 `caret_pos`。
    /// Extends the selection to `caret_pos`, a UTF-8 byte offset, from the anchor.
    ///
    /// 超出文本末尾的位置会被钳制到末尾。如果光标所在行不在视口内，
    /// 视图将在下一帧滚动。
    /// A position past the end of the text is clamped to the end. The view scrolls
    /// on the next frame if the caret's line is out of view.
    ///
    /// Params：
    /// - `caret_pos`（`usize`）：目标 UTF-8 字节偏移 / target UTF-8 byte offset
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn select_to(&mut self, caret_pos: usize, cx: &mut Context<Self>) {
        self.select_to_caret(self.caret_for_index(caret_pos), cx);
    }

    /// 从锚点把选区扩展到已带亲和性的光标位置。
    /// Extends the selection from the anchor to an affinity-aware caret position.
    ///
    /// Params：
    /// - `caret`（`CaretPosition`）：目标光标位置 / target caret position
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn select_to_caret(&mut self, caret: CaretPosition, cx: &mut Context<Self>) {
        self.apply_selection_movement(self.selection_movement.move_or_select_to(caret, true), cx);
    }

    /// 应用选区移动结果，暂停光标闪烁、滚动到光标并通知重绘。
    /// Applies a selection movement result, pauses caret blinking, scrolls to the caret, and notifies a redraw.
    ///
    /// Params：
    /// - `moved`（`CaretSelectionMovement`）：待应用的选区移动结果 / selection movement result to apply
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn apply_selection_movement(
        &mut self,
        mut moved: CaretSelectionMovement,
        cx: &mut Context<Self>,
    ) {
        let storage_len = self.storage.content_utf8().len();
        moved.result.caret.index = moved.result.caret.index.min(storage_len);
        moved.result.anchor.index = moved.result.anchor.index.min(storage_len);
        self.selection_movement = moved;

        cx.emit(CaretNotify::PauseBlinking);
        self.scroll_to_caret();
        cx.notify();
    }

    /// 删除选中文本；若无选区，则删除从光标到 `boundary` 的文本。
    /// Deletes the selected text, or, with no selection, the text from the caret to `boundary`.
    ///
    /// 如果字段不接受输入，则不执行任何操作。无选区时，`direction` 选择删除光标哪一侧：
    /// [`NavigationDirection::Back`] 删除光标前内容，[`NavigationDirection::Forward`]
    /// 删除光标后内容。`boundary` 决定删除延伸多远。该编辑会发出 [`TextChanged`]。
    /// Does nothing if the field doesn't accept input. Without a selection, `direction` picks
    /// the side of the caret to delete: [`NavigationDirection::Back`] deletes before it, and
    /// [`NavigationDirection::Forward`] deletes after it. `boundary` sets how far the deletion
    /// reaches. The edit emits [`TextChanged`].
    ///
    /// Params：
    /// - `direction`（`NavigationDirection`）：删除方向 / deletion direction
    /// - `boundary`（`TextBoundary`）：删除到达的文本边界 / text boundary reached by deletion
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn delete_linear(
        &mut self,
        direction: NavigationDirection,
        boundary: TextBoundary,
        cx: &mut Context<Self>,
    ) {
        if !self.layout_data.accepts_input {
            return;
        }

        let range = self.selected_byte_range();
        let had_selection = !range.is_empty();
        let range = if had_selection {
            range
        } else {
            self.deletion_range_from_layout(direction, boundary)
                .unwrap_or_else(|| {
                    self.storage.range_from_caret(
                        self.caret_selection().caret.index,
                        direction,
                        boundary,
                    )
                })
        };

        let storage_len_utf8 = self.storage.content_utf8().len();
        let start = range.start.min(storage_len_utf8);
        let end = range.end.max(start).min(storage_len_utf8);

        if !had_selection
            && start < end
            && ((direction == NavigationDirection::Back && start > 0)
                || (direction == NavigationDirection::Forward && end == storage_len_utf8))
        {
            self.replace_text_with_affinity(start..end, "", CaretAffinity::Upstream);
        } else {
            self.replace_text(start..end, "");
        }

        self.emit_text_changed(cx);
        cx.notify();
    }

    /// 按 `direction` 移动光标至 `boundary`，并清除选区。
    /// Moves the caret by `boundary` in `direction`, and clears the selection.
    ///
    /// 存在选区时，光标会根据 `direction` 移动到选区开头或末尾。
    /// [`NavigationDirection::Back`] 向文本前方移动，[`NavigationDirection::Forward`]
    /// 向文本后方移动。
    /// With a selection, the caret moves to the start or end of the selection, based
    /// on `direction`. [`NavigationDirection::Back`] moves earlier in the text and
    /// [`NavigationDirection::Forward`] moves later.
    ///
    /// Params：
    /// - `direction`（`NavigationDirection`）：导航方向 / navigation direction
    /// - `boundary`（`TextBoundary`）：导航到达的文本边界 / text boundary reached by navigation
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn nav_linear(
        &mut self,
        direction: NavigationDirection,
        boundary: TextBoundary,
        cx: &mut Context<Self>,
    ) {
        self.move_linear(direction, boundary, false, cx);
    }

    /// 按语义移动方式导航并清除选区。
    /// Navigates by a semantic movement and clears the selection.
    ///
    /// Params：
    /// - `movement`（`TextMovement`）：语义移动描述 / semantic movement description
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn nav_semantic(&mut self, movement: TextMovement, cx: &mut Context<Self>) {
        self.move_semantic(movement, false, cx);
    }

    /// 按语义移动方式扩展选区。
    /// Extends the selection by a semantic movement.
    ///
    /// Params：
    /// - `movement`（`TextMovement`）：语义移动描述 / semantic movement description
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn select_semantic(&mut self, movement: TextMovement, cx: &mut Context<Self>) {
        self.move_semantic(movement, true, cx);
    }

    /// 为导航和选区扩展计算目标位置。
    /// Calculates destinations for both navigation and selection extension.
    ///
    /// Params：
    /// - `movement`（`TextMovement`）：语义移动描述 / semantic movement description
    /// - `extend`（`bool`）：是否扩展选区；`false` 表示仅移动光标 / whether to extend the selection; `false` moves only the caret
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn move_semantic(&mut self, movement: TextMovement, extend: bool, cx: &mut Context<Self>) {
        let document_endpoint = match (movement.direction, movement.boundary) {
            (Direction::Start, TextBoundary::Document) => Some(0),
            (Direction::End, TextBoundary::Document) => Some(self.storage.content_utf8().len()),
            _ => None,
        };

        if let Some(index) = document_endpoint {
            // 无论布局是否新鲜，文档命令都使用存储边界。
            // Document commands use storage bounds regardless of layout freshness.
            let caret = self.caret_for_index(index);
            self.apply_selection_movement(
                self.selection_movement.move_or_select_to(caret, extend),
                cx,
            );

            return;
        }

        if let Ok(document) = self.current_document() {
            let moved = document.selection_movement(
                self.selection_movement.result,
                movement,
                extend,
                self.selection_movement.vertical_navigation_x,
                self.layout_data.line_height,
            );
            self.apply_selection_movement(moved, cx);

            return;
        }

        let direction = match movement.direction {
            Direction::Left | Direction::Up | Direction::Start => NavigationDirection::Back,
            Direction::Right | Direction::Down | Direction::End => NavigationDirection::Forward,
        };
        let boundary = movement.boundary;
        let horizontal = matches!(movement.direction, Direction::Left | Direction::Right)
            && matches!(boundary, TextBoundary::Cluster | TextBoundary::Word);
        let collapse_selection =
            !extend && !self.selection_movement.result.is_empty() && horizontal;
        let index = if collapse_selection {
            let selected_range = self.selection_movement.result.byte_range();

            match direction {
                NavigationDirection::Back => selected_range.start,
                NavigationDirection::Forward => selected_range.end,
            }
        } else {
            self.storage
                .offset_from_caret(self.caret_selection().caret.index, direction, boundary)
        };
        let caret = CaretPosition::attached_to_next_cluster(index);

        self.apply_selection_movement(self.selection_movement.move_or_select_to(caret, extend), cx);
    }

    /// 在线性文本方向上移动光标或扩展选区。
    /// Moves the caret or extends the selection in a linear text direction.
    ///
    /// Params：
    /// - `direction`（`NavigationDirection`）：线性移动方向 / linear movement direction
    /// - `boundary`（`TextBoundary`）：移动到达的文本边界 / text boundary reached by movement
    /// - `extend`（`bool`）：是否扩展选区；`false` 表示仅移动光标 / whether to extend the selection; `false` moves only the caret
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn move_linear(
        &mut self,
        direction: NavigationDirection,
        boundary: TextBoundary,
        extend: bool,
        cx: &mut Context<Self>,
    ) {
        if boundary == TextBoundary::Document {
            let direction = match direction {
                NavigationDirection::Back => Direction::Start,
                NavigationDirection::Forward => Direction::End,
            };
            self.move_semantic(direction.with_boundary(boundary), extend, cx);

            return;
        }

        let index = if !extend && !self.selection_movement.result.is_empty() {
            let selected_range = self.selection_movement.result.byte_range();

            match direction {
                NavigationDirection::Back => selected_range.start,
                NavigationDirection::Forward => selected_range.end,
            }
        } else {
            self.storage
                .offset_from_caret(self.caret_selection().caret.index, direction, boundary)
        };
        let caret = self.caret_for_index(index);

        self.apply_selection_movement(self.selection_movement.move_or_select_to(caret, extend), cx);
    }

    /// 选择全部文本。
    /// Selects all of the text.
    ///
    /// Params：
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn select_document(&mut self, cx: &mut Context<Self>) {
        self.set_selection(self.storage_selection_at(0, SelectionGroup::Document));
        cx.notify();
    }

    /// 从光标当前位置按 `direction` 把选区扩展到 `boundary`。
    /// Extends the selection by `boundary` in `direction`, from the caret's current location.
    ///
    /// [`NavigationDirection::Back`] 向文本前方扩展选区，
    /// [`NavigationDirection::Forward`] 向文本后方扩展选区。锚点保持原位。
    /// [`NavigationDirection::Back`] extends the selection earlier in the text, and
    /// [`NavigationDirection::Forward`] extends it later. The anchor stays where it was.
    ///
    /// Params：
    /// - `direction`（`NavigationDirection`）：扩展方向 / extension direction
    /// - `boundary`（`TextBoundary`）：扩展到达的文本边界 / text boundary reached by extension
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    pub fn select_linear(
        &mut self,
        direction: NavigationDirection,
        boundary: TextBoundary,
        cx: &mut Context<Self>,
    ) {
        self.move_linear(direction, boundary, true, cx);
    }

    /// 更新鼠标点击跟踪器，以识别一次鼠标点击应触发何种动作。
    /// Updates the mouse-click tracker so we can detect when a mouse click results in different actions.
    ///
    /// Params：
    /// - `click_count`（`usize`）：平台报告的连续点击次数 / consecutive click count reported by the platform
    /// - `text_position`（`Point<Pixels>`）：相对于文本元素的点击位置 / click position relative to the text element
    fn apply_click(&mut self, click_count: usize, text_position: Point<Pixels>) {
        let should_continue_click =
            click_count > 1 && self.is_position_nearly_at_previous_click(text_position);
        self.click_count = if should_continue_click {
            click_count
        } else {
            1
        };
        self.last_click_position = Some(text_position);
    }

    /// 判断像素点是否足够接近上一次点击位置。
    /// Returns whether a pixel point is close enough to the previous click position.
    ///
    /// Params：
    /// - `point`（`Point<Pixels>`）：当前点击位置 / current click position
    fn is_position_nearly_at_previous_click(&self, point: Point<Pixels>) -> bool {
        match self.last_click_position {
            None => false,
            Some(previous_pos) => {
                (point.x - previous_pos.x).abs() <= CARET_PIXELS_EPSILON
                    && (point.y - previous_pos.y).abs() <= CARET_PIXELS_EPSILON
            }
        }
    }

    /// 在存储层计算指定位置处的词、行或文档范围。
    /// Computes the word, line, or document range at a position in the storage layer.
    ///
    /// Params：
    /// - `caret_pos`（`usize`）：用于命中测试的 UTF-8 字节偏移 / UTF-8 byte offset used for the hit test
    /// - `group`（`SelectionGroup`）：要选择的文本粒度 / text granularity to select
    fn storage_selection_at(&self, caret_pos: usize, group: SelectionGroup) -> Range<usize> {
        use NavigationDirection::*;
        use TextBoundary::*;

        match group {
            SelectionGroup::Word => self.storage.word_range_at(caret_pos),
            SelectionGroup::Line => {
                let line_start = self.storage.offset_from_caret(caret_pos, Back, HardLine);
                let line_end = self.storage.offset_from_caret(caret_pos, Forward, HardLine);
                let line_end_with_newline = if line_end < self.storage.content_utf8().len() {
                    self.storage.offset_from_caret(line_end, Forward, Cluster)
                } else {
                    line_end
                };

                line_start..line_end_with_newline
            }
            SelectionGroup::Document => 0..self.storage.content_utf8().len(),
        }
    }

    /// 选择指定像素位置处的词、行或整个文档。
    /// Selects the word, line, or entire document at the given pixel position.
    ///
    /// Params：
    /// - `point`（`Point<Pixels>`）：用于命中测试的像素点 / pixel point used for the hit test
    /// - `line_height`（`Pixels`）：当前行高 / current line height
    /// - `group`（`SelectionGroup`）：要选择的文本粒度 / text granularity to select
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn select_group_at(
        &mut self,
        point: Point<Pixels>,
        line_height: Pixels,
        group: SelectionGroup,
        cx: &mut Context<Self>,
    ) {
        let selection = match group.layout_kind() {
            Some(kind) => match self.current_document() {
                Ok(document) => document.selection_from_pixel_point(point, line_height, kind),
                Err(OldDocumentVersion) => {
                    let caret_pos = self.caret_for_pixel_point(point, line_height).index;

                    self.storage_selection_at(caret_pos, group)
                }
            },
            None => self.storage_selection_at(0, group),
        };
        self.set_selection(selection);
        cx.notify();
    }
}

// 历史管理。
// History management
impl EditableTextState {
    /// 返回字段的撤销和重做历史。
    /// Returns the undo and redo history of the field.
    ///
    /// 状态没有历史时返回 `None`。通过 [`Self::new`] 创建的状态总是带有历史。
    /// Returns `None` when the state has no history. States made with [`Self::new`] always have one.
    pub fn history(&self) -> Option<&EditableTextHistory> {
        self.history.as_ref()
    }

    /// 在执行替换前记录将被覆盖的文本及当前选区。
    /// Records the text that will be overwritten and the current selection before performing a replacement.
    ///
    /// Params：
    /// - `range`（`Range<usize>`）：将被替换的 UTF-8 字节范围 / UTF-8 byte range being replaced
    /// - `new_text_len`（`usize`）：插入文本的 UTF-8 字节长度 / UTF-8 byte length of the inserted text
    fn record_history(&mut self, range: Range<usize>, new_text_len: usize) {
        // IME 组合期间不记录历史。
        // Don't record during IME composition
        if self.marked_range.is_some() {
            return;
        }

        let Some(history) = &mut self.history else {
            return;
        };

        // 捕获将被替换的文本。
        // Capture the text that will be replaced
        let old_text = &self.storage.content_utf8()[range.clone()];
        history.record(
            range,
            old_text,
            new_text_len,
            self.selection_movement.result,
        );
    }

    /// 从一种历史栈取出条目应用，并把逆操作压入另一种历史栈。
    /// Takes an entry from one history stack, applies it, and pushes the inverse operation onto the other stack.
    ///
    /// Params：
    /// - `src`（`HistoryKind`）：要取出条目的源历史栈 / source history stack to take the entry from
    /// - `dst`（`HistoryKind`）：接收逆操作的目标历史栈 / destination history stack receiving the inverse operation
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn apply_from_history(&mut self, src: HistoryKind, dst: HistoryKind, cx: &mut Context<Self>) {
        let Some(entry) = self.history.as_mut().and_then(|history| history.take(src)) else {
            return;
        };

        let range = entry.char_range(self.storage.content_utf8().len());
        // 快照将被替换的子切片。
        // Snapshot the sub-slice that is being replaced
        let removed_text = self.storage.content_utf8()[range.clone()].to_string();

        // 用历史值替换该切片。
        // Replace the slice with the history value
        self.replace_storage_range(range, &entry.old_text);

        // 将条目压入目标历史栈，使当前操作可以反向执行。
        // Push the entry onto the destination history stack so the operation can itself be reversed
        let selection = entry.selected_range;
        // 反向操作应恢复此次编辑之后的选区，而不是它所撤销的选区。
        // Redo should restore the selection from after this edit, not the one it undoes.
        let mut inverse = entry.as_inverted(removed_text);
        inverse.selected_range = self.selection_movement.result;
        self.history
            .as_mut()
            .expect("history was available when the entry was taken")
            .push(dst, inverse);
        self.set_selection(selection);

        self.scroll_to_caret();
        self.emit_text_changed(cx);
        cx.notify();
    }
}

impl EditableTextState {
    /// 将 IME 提供的 UTF-16 范围解析为钳制后的 UTF-8 存储范围。
    /// Resolves an IME-provided UTF-16 range into a clamped UTF-8 storage range.
    ///
    /// Params：
    /// - `range_utf16`（`Option<Range<usize>>`）：IME 提供的 UTF-16 范围 / UTF-16 range provided by the IME
    fn ime_resolve_range(&self, range_utf16: Option<Range<usize>>) -> Range<usize> {
        // 使用一系列回退值选择要操作的范围。
        // 回退顺序：IME 提供的范围、活动 IME 标记范围、选区。
        // Use a series of fallbacks to pick the range to operate on.
        // Fallback order: IME provided range, active IME marked range, selection
        let range = range_utf16.map(|range_utf16| self.storage.utf_range_16to8(&range_utf16));
        let range = range.or_else(|| self.marked_range.clone());
        let range = range.unwrap_or_else(|| self.selected_byte_range());

        let storage_len_utf8 = self.as_str().len();
        range.start.min(storage_len_utf8)..range.end.min(storage_len_utf8)
    }

    /// 根据替换范围和插入文本长度更新 IME 标记范围。
    /// Updates the IME marked range from the replaced range and inserted text length.
    ///
    /// Params：
    /// - `range`（`&Range<usize>`）：刚被替换的 UTF-8 字节范围 / UTF-8 byte range that was just replaced
    /// - `text_len`（`usize`）：插入文本的 UTF-8 字节长度 / UTF-8 byte length of the inserted text
    fn ime_mark_text_in_range(&mut self, range: &Range<usize>, text_len: usize) {
        self.marked_range = match text_len {
            0 => None,
            _ => Some(range.start..range.start + text_len),
        };
    }

    /// 根据 IME 报告的 UTF-16 选区更新内部 UTF-8 选区。
    /// Updates the internal UTF-8 selection from the UTF-16 selection reported by the IME.
    ///
    /// Params：
    /// - `range_overwritten`（`&Range<usize>`）：刚被覆盖的 UTF-8 字节范围 / UTF-8 byte range that was just overwritten
    /// - `new_selected_range_utf16`（`&Option<Range<usize>>`）：IME 在插入文本内报告的 UTF-16 选区 / UTF-16 selection reported by the IME within the inserted text
    /// - `inserted_text`（`&str`）：刚插入的文本 / text that was just inserted
    fn ime_mark_selected_range(
        &mut self,
        range_overwritten: &Range<usize>,
        new_selected_range_utf16: &Option<Range<usize>>,
        inserted_text: &str,
    ) {
        let selection: CaretSelection = {
            let new_range = new_selected_range_utf16.as_ref();
            let new_range = new_range.map(|range_utf16| {
                utf16_to_utf8_offset(inserted_text, range_utf16.start) + range_overwritten.start
                    ..utf16_to_utf8_offset(inserted_text, range_utf16.end) + range_overwritten.start
            });
            let new_range = new_range.unwrap_or_else(|| {
                range_overwritten.start + inserted_text.len()
                    ..range_overwritten.start + inserted_text.len()
            });

            new_range.into()
        };
        self.set_selection(selection);
    }
}

// IME 处理器。
// IME handler
impl EntityInputHandler for EditableTextState {
    /// 返回指定 UTF-16 范围内的文本，并写回实际使用的裁剪范围。
    /// Returns the text in the requested UTF-16 range and writes back the effective clamped range.
    ///
    /// Params：
    /// - `range_utf16`（`Range<usize>`）：请求的 UTF-16 范围 / requested UTF-16 range
    /// - `adjusted_range`（`&mut Option<Range<usize>>`）：接收实际 UTF-16 范围的输出参数 / output parameter receiving the effective UTF-16 range
    /// - `_window`（`&mut Window`）：未使用的窗口上下文 / unused window context
    /// - `_cx`（`&mut Context<Self>`）：未使用的实体上下文 / unused entity context
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.storage.utf_range_16to8(&range_utf16);
        let storage_len_utf8 = self.storage.content_utf8().len();
        let clamped_range = range.start.min(storage_len_utf8)..range.end.min(storage_len_utf8);
        adjusted_range.replace(self.storage.utf_range_8to16(&clamped_range));
        Some(self.storage.content_utf8()[clamped_range].to_string())
    }

    /// 以 UTF-16 范围返回当前选区及其方向。
    /// Returns the current selection as a UTF-16 range together with its direction.
    ///
    /// Params：
    /// - `_ignore_disabled_input`（`bool`）：是否忽略禁用输入状态（当前未使用） / whether disabled input is ignored (currently unused)
    /// - `_window`（`&mut Window`）：未使用的窗口上下文 / unused window context
    /// - `_cx`（`&mut Context<Self>`）：未使用的实体上下文 / unused entity context
    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let selection_range = self.selected_byte_range();

        Some(UTF16Selection {
            range: self.storage.utf_range_8to16(&selection_range),
            reversed: self.selection_movement.result.endpoint_ordering()
                == std::cmp::Ordering::Greater,
        })
    }

    /// 以 UTF-16 范围返回当前 IME 标记文本范围。
    /// Returns the current IME marked text range as a UTF-16 range.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：未使用的窗口上下文 / unused window context
    /// - `_cx`（`&mut Context<Self>`）：未使用的实体上下文 / unused entity context
    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.storage.utf_range_8to16(range))
    }

    /// 清除当前 IME 标记范围。
    /// Clears the current IME marked range.
    ///
    /// Params：
    /// - `_window`（`&mut Window`）：未使用的窗口上下文 / unused window context
    /// - `_cx`（`&mut Context<Self>`）：未使用的实体上下文 / unused entity context
    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    /// 用平台确认的文本替换 IME 解析后的范围。
    /// Replaces the IME-resolved range with text confirmed by the platform.
    ///
    /// Params：
    /// - `range_utf16`（`Option<Range<usize>>`）：IME 提供的 UTF-16 范围 / UTF-16 range provided by the IME
    /// - `text_to_insert`（`&str`）：要插入的文本 / text to insert
    /// - `_window`（`&mut Window`）：未使用的窗口上下文 / unused window context
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text_to_insert: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range_utf8 = self.ime_resolve_range(range_utf16);
        let text_to_insert = self.validate_incoming_text(&range_utf8, text_to_insert);
        self.replace_text(range_utf8, text_to_insert.as_ref());
        cx.emit(CaretNotify::PauseBlinking);
        self.emit_text_changed(cx);
        cx.notify();
    }

    /// 替换 IME 组合文本、更新标记范围，并恢复组合内的选区。
    /// Replaces IME composition text, updates the marked range, and restores the selection inside the composition.
    ///
    /// Params：
    /// - `range_utf16`（`Option<Range<usize>>`）：IME 提供的 UTF-16 范围 / UTF-16 range provided by the IME
    /// - `text_to_insert`（`&str`）：要插入的组合文本 / composition text to insert
    /// - `new_selected_range_utf16`（`Option<Range<usize>>`）：插入文本内的新 UTF-16 选区 / new UTF-16 selection inside the inserted text
    /// - `_window`（`&mut Window`）：未使用的窗口上下文 / unused window context
    /// - `cx`（`&mut Context<Self>`）：实体上下文 / entity context
    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text_to_insert: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.ime_resolve_range(range_utf16);
        let text_to_insert = self.validate_incoming_text(&range, text_to_insert);
        self.replace_text(range.clone(), text_to_insert.as_ref());

        self.ime_mark_text_in_range(&range, text_to_insert.len());
        self.ime_mark_selected_range(&range, &new_selected_range_utf16, text_to_insert.as_ref());

        self.emit_text_changed(cx);
        cx.notify();
    }

    /// 返回指定 UTF-16 文本范围在屏幕上的包围盒，用于 IME 候选窗定位。
    /// Returns the on-screen bounds of the requested UTF-16 text range for IME candidate-window positioning.
    ///
    /// Params：
    /// - `range_utf16`（`Range<usize>`）：请求定位的 UTF-16 范围 / UTF-16 range whose bounds are requested
    /// - `bounds`（`Bounds<Pixels>`）：文本元素自身的包围盒 / bounds of the text element itself
    /// - `window`（`&mut Window`）：窗口上下文 / window context
    /// - `_cx`（`&mut Context<Self>`）：未使用的实体上下文 / unused entity context
    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.storage.utf_range_16to8(&range_utf16);
        let line_height = window.line_height();

        let document = self.current_document().ok()?;
        let document_origin = bounds.origin + self.layout_data.document_offset
            - self.layout_data.scroll_bounds.origin;
        let start = range.start.min(document.text.len());
        let end = range.end.min(document.text.len());

        if start == end {
            let caret = CaretPosition::attached_to_next_cluster(start);
            let position = document.visual_position_for_caret(caret, line_height)?;
            return Some(Bounds::from_corners(
                document_origin + position,
                document_origin + position + point(CARET_PIXELS_EPSILON, line_height),
            ));
        }

        let selection = document
            .selection_bounds(start..end, line_height)
            .into_iter()
            .next()?;
        Some(Bounds::new(
            document_origin + selection.origin,
            selection.size,
        ))
    }

    /// 对屏幕点执行命中测试，并返回对应的 UTF-16 字符索引。
    /// Hit-tests a screen point and returns the corresponding UTF-16 character index.
    ///
    /// Params：
    /// - `point`（`Point<Pixels>`）：屏幕坐标系中的点 / point in screen coordinates
    /// - `window`（`&mut Window`）：窗口上下文 / window context
    /// - `_cx`（`&mut Context<Self>`）：未使用的实体上下文 / unused entity context
    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let point =
            point + self.layout_data.scroll_bounds.origin - self.layout_data.document_offset;
        let index = self.index_for_pixel_point(point, window.line_height());
        Some(self.storage.utf_offset_8to16(index))
    }
}

// 输入动作处理器。
// Input Action handler
use super::{actions::*, history::HistoryKind};
impl<'app> EditableTextActionHandler<Context<'app, Self>> for EditableTextState {
    fn escape(&mut self, _: &Escape, window: &mut Window, cx: &mut Context<'app, Self>) {
        self.set_selection(0);
        cx.notify();

        window.blur(cx);
    }

    fn insert_enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<'app, Self>) {
        if !self.layout_data.supports_multiline {
            // 让外层视图像在 HTML 表单中一样把 Enter 视为“提交”。
            // Let the surrounding view treat Enter as "submit", as in an HTML form.
            cx.propagate();
            return;
        }
        if !self.layout_data.accepts_input {
            return;
        }
        self.replace_text_in_range(None, "\n", window, cx);
    }

    fn insert_tab(&mut self, _: &Tab, window: &mut Window, cx: &mut Context<'app, Self>) {
        if !self.layout_data.supports_multiline {
            // 将 Tab 留给外层视图，用于移动焦点。
            // Leave Tab to the surrounding view, for moving focus.
            cx.propagate();
            return;
        }
        if !self.layout_data.accepts_input {
            return;
        }
        self.replace_text_in_range(None, "\t", window, cx);
    }

    fn delete_left(&mut self, _: &DeleteLeft, _: &mut Window, cx: &mut Context<'app, Self>) {
        self.delete_linear(NavigationDirection::Back, TextBoundary::Cluster, cx);
    }

    fn delete_right(&mut self, _: &DeleteRight, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.delete_linear(NavigationDirection::Forward, TextBoundary::Cluster, cx);
    }

    fn delete_word_left(
        &mut self,
        _: &DeleteWordLeft,
        _w: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        self.delete_linear(NavigationDirection::Back, TextBoundary::Word, cx);
    }

    fn delete_word_right(
        &mut self,
        _: &DeleteWordRight,
        _w: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        self.delete_linear(NavigationDirection::Forward, TextBoundary::Word, cx);
    }

    fn delete_to_line_start(
        &mut self,
        _: &DeleteToLineStart,
        _w: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        self.delete_linear(NavigationDirection::Back, TextBoundary::HardLine, cx);
    }

    fn delete_to_line_end(
        &mut self,
        _: &DeleteToLineEnd,
        _w: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        self.delete_linear(NavigationDirection::Forward, TextBoundary::HardLine, cx);
    }

    fn nav_left(&mut self, _: &NavLeft, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::Left.with_boundary(TextBoundary::Cluster), cx);
    }

    fn nav_right(&mut self, _: &NavRight, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::Right.with_boundary(TextBoundary::Cluster), cx);
    }

    fn nav_up(&mut self, _: &NavUp, _window: &mut Window, cx: &mut Context<'app, Self>) {
        let direction = if self.layout_data.supports_multiline {
            Direction::Up
        } else {
            Direction::Start
        };

        self.nav_semantic(direction.with_boundary(TextBoundary::VisualLine), cx);
    }

    fn nav_down(&mut self, _: &NavDown, _window: &mut Window, cx: &mut Context<'app, Self>) {
        let direction = if self.layout_data.supports_multiline {
            Direction::Down
        } else {
            Direction::End
        };

        self.nav_semantic(direction.with_boundary(TextBoundary::VisualLine), cx);
    }

    fn nav_line_start(&mut self, _: &NavLineStart, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::Start.with_boundary(TextBoundary::HardLine), cx);
    }

    fn nav_line_end(&mut self, _: &NavLineEnd, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::End.with_boundary(TextBoundary::HardLine), cx);
    }

    fn nav_start(&mut self, _: &NavDocumentStart, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::Start.with_boundary(TextBoundary::Document), cx);
    }

    fn nav_end(&mut self, _: &NavDocumentEnd, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::End.with_boundary(TextBoundary::Document), cx);
    }

    fn nav_left_word(&mut self, _: &NavWordLeft, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::Left.with_boundary(TextBoundary::Word), cx);
    }

    fn nav_right_word(&mut self, _: &NavWordRight, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.nav_semantic(Direction::Right.with_boundary(TextBoundary::Word), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.select_document(cx);
    }

    fn select_left(&mut self, _: &SelectLeft, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.select_semantic(Direction::Left.with_boundary(TextBoundary::Cluster), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.select_semantic(Direction::Right.with_boundary(TextBoundary::Cluster), cx);
    }

    fn select_up(&mut self, _: &SelectUp, _window: &mut Window, cx: &mut Context<'app, Self>) {
        let movement = if self.layout_data.supports_multiline {
            Direction::Up.with_boundary(TextBoundary::VisualLine)
        } else {
            Direction::Start.with_boundary(TextBoundary::Document)
        };

        self.select_semantic(movement, cx);
    }

    fn select_down(&mut self, _: &SelectDown, _window: &mut Window, cx: &mut Context<'app, Self>) {
        let movement = if self.layout_data.supports_multiline {
            Direction::Down.with_boundary(TextBoundary::VisualLine)
        } else {
            Direction::End.with_boundary(TextBoundary::Document)
        };

        self.select_semantic(movement, cx);
    }

    fn select_start(
        &mut self,
        _: &SelectDocumentStart,
        _w: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        self.select_semantic(Direction::Start.with_boundary(TextBoundary::Document), cx);
    }

    fn select_end(&mut self, _: &SelectDocumentEnd, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.select_semantic(Direction::End.with_boundary(TextBoundary::Document), cx);
    }

    fn select_left_word(
        &mut self,
        _: &SelectWordLeft,
        _w: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        self.select_semantic(Direction::Left.with_boundary(TextBoundary::Word), cx);
    }

    fn select_right_word(
        &mut self,
        _: &SelectWordRight,
        _w: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        self.select_semantic(Direction::Right.with_boundary(TextBoundary::Word), cx);
    }

    fn cut(&mut self, _: &Cut, _w: &mut Window, cx: &mut Context<'app, Self>) {
        if !self.layout_data.accepts_input {
            return;
        }

        let range = self.selected_byte_range();
        let range_to_cut = if range.is_empty() {
            self.line_range_for_cut()
        } else {
            range
        };

        let slice = &self.storage.content_utf8()[range_to_cut.clone()];
        cx.write_clipboard(
            ClipboardKind::Standard,
            ClipboardItem::new_string(slice.to_string()),
        );
        self.replace_text(range_to_cut, "");

        self.emit_text_changed(cx);
        cx.notify();
    }

    fn copy(&mut self, _: &Copy, _w: &mut Window, cx: &mut Context<'app, Self>) {
        let range = self.selected_byte_range();

        if range.is_empty() {
            return;
        }

        let slice = &self.storage.content_utf8()[range];
        cx.write_clipboard(
            ClipboardKind::Standard,
            ClipboardItem::new_string(slice.to_string()),
        );
    }

    fn paste(&mut self, _: &Paste, _w: &mut Window, cx: &mut Context<'app, Self>) {
        if !self.layout_data.accepts_input {
            return;
        }

        let Some(text) = cx
            .read_clipboard(ClipboardKind::Standard)
            .and_then(|item| item.text())
        else {
            return;
        };

        let range = self.ime_resolve_range(None);
        let text_to_insert = self.validate_incoming_text(&range, &text);
        self.replace_text(range, text_to_insert.as_ref());
        self.emit_text_changed(cx);
        cx.notify();
    }

    fn undo(&mut self, _: &Undo, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.apply_from_history(HistoryKind::Undo, HistoryKind::Redo, cx);
    }

    fn redo(&mut self, _: &Redo, _w: &mut Window, cx: &mut Context<'app, Self>) {
        self.apply_from_history(HistoryKind::Redo, HistoryKind::Undo, cx);
    }

    fn on_mouse_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        text_position: Point<Pixels>,
        _window: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        const DOUBLE_CLICK: usize = 2;
        const TRIPLE_CLICK: usize = 3;

        let line_height = self.layout_data.line_height;
        let caret = self.caret_for_pixel_point(text_position, line_height);

        self.is_selecting = true;
        self.selection_drag_visual_caret = None;
        self.apply_click(event.click_count, text_position);

        match self.click_count {
            DOUBLE_CLICK => {
                self.select_group_at(text_position, line_height, SelectionGroup::Word, cx)
            }
            TRIPLE_CLICK => {
                self.select_group_at(text_position, line_height, SelectionGroup::Line, cx)
            }
            _ if event.modifiers.shift => self.select_to_caret(caret, cx),
            _ => self.move_to_caret(caret, cx),
        }

        self.selection_drag_anchor = (self.click_count == 1 && !event.modifiers.shift)
            .then_some(self.selection_movement.result.anchor);
    }

    fn on_mouse_up(
        &mut self,
        _event: &gpui::MouseUpEvent,
        _w: &mut Window,
        _cx: &mut Context<'app, Self>,
    ) {
        self.is_selecting = false;
        self.selection_drag_anchor = None;
    }

    fn on_mouse_move(
        &mut self,
        _event: &gpui::MouseMoveEvent,
        text_position: Point<Pixels>,
        _window: &mut Window,
        cx: &mut Context<'app, Self>,
    ) {
        if self.is_selecting && self.click_count == 1 {
            let pointer_caret =
                self.caret_for_pixel_point(text_position, self.layout_data.line_height);
            let mut selection_caret = pointer_caret;

            if let Some(anchor) = self.selection_drag_anchor {
                self.selection_movement.result.anchor =
                    self.adjust_drag_endpoint_at_visual_line_edge(anchor, selection_caret);
                selection_caret =
                    self.adjust_drag_endpoint_at_visual_line_edge(selection_caret, anchor);
            }

            self.selection_drag_visual_caret = Some(SelectionDragVisualCaret {
                selection: self.selection_movement.result.with_caret(selection_caret),
                position: pointer_caret,
            });
            self.select_to_caret(selection_caret, cx);
        }
    }
}
