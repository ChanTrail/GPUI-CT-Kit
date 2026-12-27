//! 可编辑文本元素的呈现层：负责 `EditableTextElement` 的布局请求、预绘制与绘制。
//! Presentation layer for editable text elements: layout requests, prepaint and
//! painting of [`EditableTextElement`].
//!
//! 本文件实现单行/多行输入框的元素逻辑，涵盖光标、选区、IME 标记文本下划线、
//! 占位符以及无障碍数据的构建与绘制。文本与编辑状态存放于 [`EditableTextState`]，
//! 元素通过 id 查找该状态，或经 [`EditableTextElement::state`] 手动附加。
//! This file implements the element logic for single-line and multi-line input
//! fields, covering construction and painting of the caret, selection, IME
//! marked-text underline, placeholder and accessibility data. Text and editing
//! state live in [`EditableTextState`], which the element finds through its id
//! or which you attach with [`EditableTextElement::state`].
use crate::input::{
    BLINK_INTERVAL_500MS, Caret, EditableTextState, ParagraphDirection, ShapedText,
    TextLayoutOptions, UnicodeBidi,
    actions::{DEFAULT_INPUT_CONTEXT, EditableTextActionElement, EditableTextActionHandler},
    layout::{EditableTextLayoutResult, EditableTextLayoutState},
};
use gpui::{
    A11ySubtreeBuilder, App, Bounds, CursorStyle, DefiniteLength, DispatchPhase, Display, Element,
    ElementId, ElementInputHandler, Entity, FocusHandle, Focusable, Hitbox, HitboxBehavior, Hsla,
    InteractiveElement, Interactivity, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, SharedString, Size, StatefulInteractiveElement, Style,
    StyleRefinement, Styled, TextAlign, TextStyle, WeakEntity, Window, accesskit, point, px,
    relative, size,
};
use smallvec::SmallVec;
use std::{cell::RefCell, ops::Range, rc::Rc, sync::Arc, time::Duration};

/// 创建一个默认多行的可编辑文本元素。 / Creates an editable text element that is multiline by default.
///
/// 在调用 [`EditableTextElement::multiline`] 传入 `false` 之前，该元素与
/// [`text_area`] 相同。`id` 用于跨帧键控元素的状态与光标，因此必须在帧与帧之间保持不变。
/// 用法参见 [`EditableTextElement`]。
/// The element is the same as [`text_area`] until you call
/// [`EditableTextElement::multiline`] with `false`. The `id` keys the element's
/// state and caret across frames, so it must stay the same from frame to frame.
/// See [`EditableTextElement`] for usage.
///
/// Params：
/// - `id`（`impl Into<ElementId>`）：元素 ID，跨帧键控状态与光标 / element ID keying state and caret across frames
#[track_caller]
pub fn editable_text(id: impl Into<ElementId>) -> EditableTextElement {
    let mut this = EditableTextElement {
        interactivity: Interactivity::default(),
        state_entity: Rc::new(RefCell::new(WeakEntity::new_invalid())),
        supports_multiline: true,
        placeholder: None,
        accepts_input: true,
        colors: EditableTextColors::default(),
        caret_blink_interval: None,
        caret_width: px(2.),
        caret_height: relative(1.),
    };
    this.interactivity.element_id = Some(id.into());

    this = this.key_context(DEFAULT_INPUT_CONTEXT);
    this.register_actions();

    this
}

/// 创建一个单行文本输入框。 / Creates a single-line text input.
///
/// 插入文本中的换行符会被移除，因此键入的内容保持在一行内。
/// Enter 不执行任何操作，Up 与 Down 按可视行移动。用法参见 [`EditableTextElement`]。
/// Newlines are removed from inserted text, so typed input stays on one line.
/// Enter does nothing, and Up and Down move by visual line. See
/// [`EditableTextElement`] for usage.
///
/// Params：
/// - `id`（`impl Into<ElementId>`）：元素 ID，跨帧键控状态与光标 / element ID keying state and caret across frames
#[track_caller]
pub fn text_input(id: impl Into<ElementId>) -> EditableTextElement {
    editable_text(id).multiline(false)
}

/// 创建一个多行文本区域。 / Creates a multi-line text area.
///
/// Enter 插入换行符，Tab 插入制表符。文本按元素的 `whitespace_*` 样式回绕。
/// 用法参见 [`EditableTextElement`]。
/// Enter inserts a newline, and Tab inserts a tab character. Text wraps according
/// to the element's `whitespace_*` style. See [`EditableTextElement`] for usage.
///
/// Params：
/// - `id`（`impl Into<ElementId>`）：元素 ID，跨帧键控状态与光标 / element ID keying state and caret across frames
#[track_caller]
pub fn text_area(id: impl Into<ElementId>) -> EditableTextElement {
    editable_text(id).multiline(true)
}

/// 可供用户键入文本的输入框元素。 / An input field which users can type text into.
///
/// 单行用 [`text_input`] 创建，多行用 [`text_area`] 创建，或使用 [`editable_text`]。
/// 使用常规的 [`Styled`] 方法设置样式。元素的文本存放于 [`EditableTextState`]，
/// 元素通过其 id 查找该状态，也可以经 [`EditableTextElement::state`] 手动附加。
/// 示例参见模块文档。
/// Create one with [`text_input`] for a single line, with [`text_area`] for
/// several lines, or with [`editable_text`]. Style it with the usual
/// [`Styled`] methods. The element's text lives in an
/// [`EditableTextState`], which the element finds through its id, or which you
/// attach with [`EditableTextElement::state`]. See the
/// [module documentation](crate::input) for examples.
pub struct EditableTextElement {
    interactivity: Interactivity,
    // 在首次渲染时填充存储/附加到视图上的实体。
    // 此引用与动作处理器共享；动作处理器在渲染之间处理，
    // 因此无法以其他方式访问附加到视图上的状态。
    // Populated on first render with an entity stored/attached to the view.
    // This reference is shared with the action handlers, which are processed between renders
    // and therefore cannot otherwise access state attached to the view.
    state_entity: Rc<RefCell<WeakEntity<EditableTextState>>>,
    /// 字段是否持有多行文本。 / Whether the field holds several lines of text.
    ///
    /// 为 `false` 时，Enter 不执行任何操作，Tab 插入制表符，Up 与 Down 按可视行移动。
    /// 插入文本（包括粘贴文本）中的换行符会被移除。
    /// With `false`, Enter does nothing and Tab inserts a tab. Up and Down move by
    /// visual line. Newlines in inserted text, including pasted text, are removed.
    supports_multiline: bool,
    /// 字段为空时显示的文本。 / The text shown while the field is empty.
    placeholder: Option<SharedString>,
    /// 字段是否接受编辑。 / Whether the field accepts edits.
    ///
    /// 为 `false` 时，键入、粘贴、剪切、删除、Enter 与 Tab 均不生效。
    /// 字段仍可聚焦，因此用户可以选择并复制文本。
    /// When `false`, typing, paste, cut, delete, Enter and Tab do nothing. The field
    /// can still be focused, so the user can select and copy the text.
    accepts_input: bool,
    /// 超出 [`StyleRefinement`] 能力范围的颜色配置。 / Color configuration beyond what [`StyleRefinement`] supports.
    colors: EditableTextColors,
    /// 光标闪烁的时间间隔，应用于该字段的光标。 / The time between caret blinks, applied to the field's caret.
    ///
    /// 时长为零则关闭闪烁。该间隔在元素布局的每一帧应用，无需额外设置即可生效。
    /// A zero duration turns blinking off. The interval is applied on each frame
    /// that the element lays out, so it takes effect without any extra setup.
    caret_blink_interval: Option<Duration>,
    /// 光标的宽度。 / The width of the caret.
    caret_width: Pixels,
    /// 光标的高度。 / The height of the caret.
    ///
    /// 相对长度按当前行高解析。 / Relative lengths are resolved against the current line height.
    caret_height: DefiniteLength,
}

/// 超出 Style/StyleRefinement 支持范围的 EditableText 样式。
/// EditableText styling that goes beyond what Style/StyleRefinement supports.
struct EditableTextColors {
    /// 存储为空时占位文本的颜色。
    /// 可以重新构想为字段为空时对 text_color 的精化。
    /// Color of the placeholder text when the storage is empty.
    /// Could be reconceived as a refinement of text_color when the field is empty.
    placeholder: Hsla,
    /// 选区框的颜色。
    /// 是否可以由平台提供的样式驱动？
    /// Color of the selection box.
    /// Could be driven by platform-provided styling?
    selection: Hsla,
    /// 光标（文本光标）的颜色。 / Color of the caret or text cursor.
    caret: Hsla,
    /// IME 标记文本下划线的颜色。 / Color of IME marked underlines.
    ime_underline: Hsla,
}
impl Default for EditableTextColors {
    fn default() -> Self {
        const WHITE_50PC: Hsla = gpui::hsla(0., 0., 1., 0.5);
        const WHITE_70PC: Hsla = gpui::hsla(0., 0., 1., 0.7);
        // 约等于 rgb(38 79 120) 或 oklch(41.9% 0.0829 250.4)。
        // approx rgb(38 79 120) or oklch(41.9% 0.0829 250.4)
        const LIGHT_NAVY_BLUE_50PC: Hsla = gpui::hsla(210. / 360., 0.519, 0.31, 0.5);
        Self {
            placeholder: WHITE_50PC,
            selection: LIGHT_NAVY_BLUE_50PC,
            caret: gpui::white(),
            ime_underline: WHITE_70PC,
        }
    }
}

impl EditableTextElement {
    /// 设置字段是否持有多行文本。 / Set whether the field holds multiple lines of text.
    ///
    /// Params：
    /// - `multiline`（`bool`）：是否支持多行 / whether multiline input is supported
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.supports_multiline = multiline;
        self
    }

    /// 设置字段为空时显示的占位文本。 / Set the placeholder shown while the field is empty.
    ///
    /// Params：
    /// - `placeholder`（`impl Into<SharedString>`）：占位文本 / placeholder text
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// 设置字段是否接受编辑。 / Set whether the field accepts edits.
    ///
    /// Params：
    /// - `accepts_input`（`bool`）：是否接受输入 / whether input is accepted
    pub fn accepts_input(mut self, accepts_input: bool) -> Self {
        self.accepts_input = accepts_input;
        self
    }

    /// 设置光标闪烁间隔。 / Set the caret blink interval.
    ///
    /// Params：
    /// - `interval`（`Duration`）：闪烁间隔 / blink interval
    pub fn caret_blink_interval(mut self, interval: Duration) -> Self {
        self.caret_blink_interval = Some(interval);
        self
    }

    /// 设置光标宽度。 / Set the caret width.
    ///
    /// Params：
    /// - `width`（`impl Into<Pixels>`）：光标宽度 / caret width
    pub fn caret_w(mut self, width: impl Into<Pixels>) -> Self {
        self.caret_width = width.into();
        self
    }

    /// 设置光标高度。 / Set the caret height.
    ///
    /// Params：
    /// - `height`（`impl Into<DefiniteLength>`）：光标高度 / caret height
    pub fn caret_h(mut self, height: impl Into<DefiniteLength>) -> Self {
        self.caret_height = height.into();
        self
    }
}

impl EditableTextElement {
    /// 附加持有此元素文本的状态。 / Attaches the state that holds this element's text.
    ///
    /// 状态必须比单个帧存活更久。要么创建一次并保存在视图中，
    /// 要么使用 [`EditableTextState::use_keyed`] 将其绑定到元素的 id。
    /// 若不附加状态，元素会在首次渲染时通过 `Window::use_keyed_state` 自行创建。
    /// The state must outlive individual frames. Either create it once and keep
    /// it in your view, or use [`EditableTextState::use_keyed`] so that it is
    /// tied to the element's id. If you attach no state, the element creates one
    /// on its first render with `Window::use_keyed_state`.
    ///
    /// Params：
    /// - `state`（`WeakEntity<EditableTextState>`）：编辑状态实体的弱引用 / weak reference to the editing state entity
    pub fn state(self, state: WeakEntity<EditableTextState>) -> Self {
        *self.state_entity.borrow_mut() = state;
        self
    }

    /// 将光标闪烁间隔设为 [`BLINK_INTERVAL_500MS`]。 / Sets the caret blink interval to [`BLINK_INTERVAL_500MS`].
    pub fn caret_blink_interval_500ms(self) -> Self {
        self.caret_blink_interval(BLINK_INTERVAL_500MS)
    }

    /// 设置占位文本的颜色，占位文本在文本为空时显示。 / Sets the color of the placeholder text, which is shown while the text is empty.
    ///
    /// 受 [`Style`] 字段的限制，无法通过 [`StyleRefinement`] 精化。
    /// Cannot be refined via [`StyleRefinement`] due to limitations in the fields of [`Style`].
    ///
    /// Params：
    /// - `color`（`impl Into<Hsla>`）：占位文本颜色 / placeholder text color
    pub fn placeholder_color(mut self, color: impl Into<Hsla>) -> Self {
        self.colors.placeholder = color.into();
        self
    }

    /// 设置选中文本背后选区框的颜色。 / Sets the color of the box behind selected text.
    ///
    /// 受 [`Style`] 字段的限制，无法通过 [`StyleRefinement`] 精化。
    /// Cannot be refined via [`StyleRefinement`] due to limitations in the fields of [`Style`].
    ///
    /// Params：
    /// - `color`（`Hsla`）：选区颜色 / selection color
    pub fn selection_color(mut self, color: Hsla) -> Self {
        self.colors.selection = color;
        self
    }

    /// 设置光标的颜色。 / Sets the color of the caret.
    ///
    /// 受 [`Style`] 字段的限制，无法通过 [`StyleRefinement`] 精化。
    /// Cannot be refined via [`StyleRefinement`] due to limitations in the fields of [`Style`].
    ///
    /// Params：
    /// - `color`（`Hsla`）：光标颜色 / caret color
    pub fn caret_color(mut self, color: Hsla) -> Self {
        self.colors.caret = color;
        self
    }

    /// 设置输入法编辑器（IME）正在组合的文本（如中文、日文或韩文输入）下方下划线的颜色。
    /// Sets the color of the underline under text that an input method editor
    /// (IME) is composing, such as Chinese, Japanese or Korean input.
    ///
    /// 受 [`Style`] 字段的限制，无法通过 [`StyleRefinement`] 精化。
    /// Cannot be refined via [`StyleRefinement`] due to limitations in the fields of [`Style`].
    ///
    /// Params：
    /// - `color`（`Hsla`）：IME 标记文本下划线颜色 / IME marked-text underline color
    pub fn marked_color(mut self, color: Hsla) -> Self {
        self.colors.ime_underline = color;
        self
    }
}

impl InteractiveElement for EditableTextElement {
    /// 返回可变的交互状态。 / Return the mutable interactivity state.
    fn interactivity(&mut self) -> &mut Interactivity {
        &mut self.interactivity
    }
}

// 强制实现，因为此元素的 API 不使用 Stateful<Element>。
// Forced implementation because this element's API does not use Stateful<Element>.
impl StatefulInteractiveElement for EditableTextElement {}

impl Styled for EditableTextElement {
    /// 返回可变的样式精化。 / Return the mutable style refinement.
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.interactivity.base_style
    }
}

impl EditableTextActionElement<EditableTextState> for EditableTextElement {
    /// 返回共享的编辑状态弱引用，供动作处理器访问。 / Return the shared weak reference to the editing state for action handlers.
    fn state_entity_rc(&self) -> &Rc<RefCell<WeakEntity<EditableTextState>>> {
        &self.state_entity
    }
}

/// 布局阶段收集的预布局状态，在文本布局回调中消费。
/// Pre-layout state collected during layout, consumed by the text layout callback.
struct PrelayoutState {
    /// 编辑状态实体。 / Editing state entity.
    state: Entity<EditableTextState>,
    /// 上一帧的布局状态，用于判断尺寸是否可复用。 / Previous frame's layout state, used to decide whether the size is reusable.
    prev_layout_state: EditableTextLayoutState,
    /// 文本存储的版本号。 / Version number of the text storage.
    storage_version: u16,
    /// 是否显示占位文本。 / Whether to show the placeholder.
    show_placeholder: bool,
    /// 待布局的文本。 / Text to lay out.
    text: Option<SharedString>,
    /// 占位文本颜色。 / Placeholder text color.
    placeholder_color: Hsla,
    /// 是否支持多行。 / Whether multiline is supported.
    supports_multiline: bool,
    /// 是否接受输入。 / Whether input is accepted.
    accepts_input: bool,
}

/// 从布局传递到绘制的内部状态，不属于公开 API。
/// Internal state passed from layout to paint. Not part of the public API.
#[doc(hidden)]
pub struct LayoutState {
    /// 元素的布局 ID。 / Layout ID of the element.
    layout_id: LayoutId,
    /// 编辑状态实体。 / Editing state entity.
    state: Entity<EditableTextState>,
    /// 光标实体。 / Caret entity.
    caret: Entity<Caret>,
}

/// 交互层的预绘制结果。 / Interactivity-layer prepaint results.
struct InteractivityPrepaint {
    /// 命中测试框。 / Hitbox for hit testing.
    hitbox: Option<Hitbox>,
    /// 滚动偏移。 / Scroll offset.
    scroll_offset: Point<Pixels>,
    /// 文档偏移（对齐平移）。 / Document offset (alignment translation).
    document_offset: Point<Pixels>,
    /// 去除内边距后的内部包围盒。 / Inner bounds with padding removed.
    inner_bounds: Bounds<Pixels>,
    /// 光标是否可见。 / Whether the caret is visible.
    caret_visible: bool,
}

impl InteractivityPrepaint {
    /// 计算文档原点：内部包围盒原点加滚动偏移与文档偏移。
    /// Compute the document origin: inner bounds origin plus scroll and document offsets.
    fn document_origin(&self) -> Point<Pixels> {
        self.inner_bounds.origin + self.scroll_offset + self.document_offset
    }
}

/// 无障碍预绘制数据。 / Accessibility prepaint data.
struct AccessibilityPrepaint {
    /// 文本运行节点。 / Text run node.
    text_run: accesskit::Node,
    /// 选区锚点的字符索引。 / Character index of the selection anchor.
    anchor: usize,
    /// 选区焦点的字符索引。 / Character index of the selection focus.
    focus: usize,
}

/// 包含绘制元素所需预绘制信息的内部类型。
/// Internal type containing prepaint information used to paint the element.
#[doc(hidden)]
pub struct PrepaintState {
    /// 元素包围盒。 / Element bounds.
    bounds: Bounds<Pixels>,
    /// 交互层的预绘制结果。 / Interactivity-layer prepaint results.
    interactivity: InteractivityPrepaint,
    /// 焦点句柄。 / Focus handle.
    focus_handle: FocusHandle,
    /// 预绘制期间构建的可绘制元素。 / Paintable elements built during prepaint.
    elements: PrepaintElements,
    /// 无障碍预绘制数据。 / Accessibility prepaint data.
    accessibility: Option<AccessibilityPrepaint>,
}

impl Element for EditableTextElement {
    type RequestLayoutState = LayoutState;
    type PrepaintState = PrepaintState;

    /// 返回元素 ID。 / Return the element ID.
    fn id(&self) -> Option<ElementId> {
        self.interactivity.element_id.clone()
    }

    /// 返回元素创建处的源码位置。 / Return the source location where the element was created.
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.interactivity.source_location()
    }

    /// 返回无障碍角色：多行输入或单行输入。 / Return the accessibility role: multiline or single-line text input.
    fn a11y_role(&self) -> Option<accesskit::Role> {
        Some(if self.supports_multiline {
            accesskit::Role::MultilineTextInput
        } else {
            accesskit::Role::TextInput
        })
    }

    /// 写入无障碍节点信息；不接受输入时标记为只读。 / Write accessibility node info; mark read-only when input is not accepted.
    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        if !self.accepts_input {
            node.set_read_only();
        }
    }

    /// 构建无障碍合成子节点并设置文本选区。 / Build synthetic accessibility children and set the text selection.
    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        let accessibility = prepaint
            .accessibility
            .take()
            .expect("accessibility data was prepared while building the tree");
        let text_run_id = builder.synthetic_node_id("text");
        builder.push_child(text_run_id, accessibility.text_run);
        builder
            .parent_node()
            .set_text_selection(accesskit::TextSelection {
                anchor: accesskit::TextPosition {
                    node: text_run_id,
                    character_index: accessibility.anchor,
                },
                focus: accesskit::TextPosition {
                    node: text_run_id,
                    character_index: accessibility.focus,
                },
            });
    }

    /// 请求布局：解析或创建编辑状态与光标，执行文本布局。
    /// Request layout: resolve or create the editing state and caret, then perform text layout.
    fn request_layout(
        &mut self,
        global_id: Option<&gpui::GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, Self::RequestLayoutState) {
        let entity = self.find_or_create_state(window, cx);
        entity.update(cx, |state, cx| state.observe_blur(window, cx));
        let caret = self.find_or_create_caret(&entity, window, cx);

        if let Some(duration) = self.caret_blink_interval.take()
            && caret.read(cx).blink_interval() != duration
        {
            caret.update(cx, |caret, _cx| caret.set_blink_interval(duration));
        }

        // 从底层实体读取新的状态信息。
        // 用块包裹，以便读取中的状态在继续之前被释放。
        // Read new state information from the underlying entity.
        // Block-wrapped so that the state being read is dropped before continuing.
        let (prelayout, next_scroll_offset) = {
            let state = entity.read(cx);
            let show_placeholder = state.as_str().is_empty();
            let direction_text = SharedString::from(state.as_str());
            let text = match show_placeholder {
                false => Some(direction_text.clone()),
                true => self.placeholder.clone(),
            };

            let prelayout = PrelayoutState {
                state: entity.clone(),
                prev_layout_state: state.layout_data.state.clone(),
                show_placeholder,
                storage_version: state.version(),
                text,
                placeholder_color: self.colors.placeholder,
                supports_multiline: self.supports_multiline,
                accepts_input: self.accepts_input,
            };
            (prelayout, state.layout_data.next_scroll_offset)
        };

        // 当用户的光标移出可视范围时，更新元素的滚动偏移。
        // Update the scroll offset of the element when the user's caret goes out of scope.
        if let Some(scroll_offset) = next_scroll_offset {
            self.interactivity
                .set_scroll_offset(global_id, window, -scroll_offset);

            // 在此处清除 scroll_layout，因为很可能无需重新计算布局，
            // 此时布局结果不会在 `perform_text_layout` 期间重建。
            // Clear scroll_layout here in the very likely event that we won't need to
            // recompute layout, in which case the layout result isn't rebuilt during `perform_text_layout`.
            entity.update(cx, |state, _cx| {
                state.layout_data.next_scroll_offset = None;
            });
        }

        let layout_id = self.interactivity.request_layout(
            global_id,
            inspector_id,
            window,
            cx,
            |style, window, cx| {
                window.with_text_style(style.text_style().cloned(), move |window| {
                    let text_layout_id =
                        prelayout.perform_text_layout(UnicodeBidi::Plaintext, window);
                    window.request_layout(style.clone(), Some(text_layout_id), cx)
                })
            },
        );
        (
            layout_id,
            LayoutState {
                layout_id,
                state: entity,
                caret,
            },
        )
    }

    /// 预绘制：计算包围盒与内容尺寸，处理滚动与焦点，构建可绘制元素与无障碍数据。
    /// Prepaint: compute bounds and content size, handle scrolling and focus,
    /// and build paintable elements and accessibility data.
    fn prepaint(
        &mut self,
        global_id: Option<&gpui::GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let bounds = window.layout_bounds(request_layout.layout_id);

        // 应反映存储文本的内容布局尺寸，
        // 以便滚动在预绘制期间将其纳入考量。
        // should reflect the text content layout size of the stored text,
        // so that scrolling can take it into account during prepaint.
        let (content_size, focus_handle) = {
            let state = request_layout.state.read(cx);
            let content_size = state.layout_data.state.size.unwrap_or(bounds.size);
            let focus_handle = state.focus_handle(cx);
            (content_size, focus_handle)
        };

        let is_focused = focus_handle.is_focused(window);
        let caret_visible = request_layout
            .caret
            .update(cx, |caret, cx| caret.update_focus(is_focused, cx));
        window.set_focus_handle(&focus_handle, cx);

        let prepaint = self.interactivity.prepaint(
            global_id,
            inspector_id,
            bounds,
            content_size,
            window,
            cx,
            |style, scroll_offset, hitbox, window, cx| {
                let hitbox =
                    hitbox.or_else(|| Some(window.insert_hitbox(bounds, HitboxBehavior::Normal)));
                let inner_bounds = {
                    let padding = style
                        .padding
                        .to_pixels(bounds.size.into(), window.rem_size());

                    let mut bounds = bounds;
                    bounds.origin += point(padding.left, padding.top);
                    bounds.size.width -= padding.left + padding.right;
                    bounds.size.height -= padding.top + padding.bottom;
                    bounds
                };
                request_layout.state.update(cx, |state, _cx| {
                    // gpui 以负值跟踪 scroll_offset，
                    // 此处将其转换为正值以便与包围盒一起使用。
                    // while gpui tracks scroll_offset with negative values,
                    // this is converted into positive for usage with bounds
                    state.layout_data.scroll_bounds =
                        Bounds::new(-scroll_offset, inner_bounds.size);
                });
                let document_offset = request_layout.state.read(cx).layout_data.document_offset;
                InteractivityPrepaint {
                    hitbox,
                    scroll_offset,
                    document_offset,
                    inner_bounds,
                    caret_visible,
                }
            },
        );

        let state = request_layout.state.read(cx);
        let accessibility = window.is_a11y_active().then(|| {
            let metrics = state.accessibility_text_metrics();
            let (anchor, focus) = metrics.character_indices_for_selection(state.caret_selection());
            let mut text_run = accesskit::Node::new(accesskit::Role::TextRun);
            text_run.set_value(state.as_str());
            text_run.set_character_lengths(metrics.character_lengths.clone());

            AccessibilityPrepaint {
                text_run,
                anchor,
                focus,
            }
        });
        let elements = PrepaintElements::build_elements(
            state,
            &prepaint,
            &self.colors,
            self.caret_width,
            self.caret_height,
            window,
        );

        PrepaintState {
            bounds,
            interactivity: prepaint,
            focus_handle,
            elements,
            accessibility,
        }
    }

    /// 绘制：设置光标样式、注册事件监听，并绘制文档、选区、标记文本下划线与光标。
    /// Paint: set the cursor style, register event listeners, and paint the
    /// document, selection, marked-text underline and caret.
    fn paint(
        &mut self,
        global_id: Option<&gpui::GlobalElementId>,
        inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let bounds = prepaint.bounds;

        if let Some(hitbox) = &prepaint.interactivity.hitbox {
            window.set_cursor_style(CursorStyle::IBeam, hitbox);
        }

        let accepts_input = self.accepts_input;
        let hitbox = prepaint.interactivity.hitbox.clone();
        let line_height = request_layout.state.read(cx).layout_data.line_height;
        let perform_paint = |style: &Style, window: &mut Window, cx: &mut App| {
            if style.display == Display::None {
                return;
            }

            // 为下一帧向窗口注册事件监听器。
            // Register event listeners to the window for the next frame
            if accepts_input {
                Self::process_frame_events(prepaint, bounds, &request_layout.state, window, cx);
            }

            // 实际绘制我们在预绘制期间构建的元素。
            // Actually draw the elements we constructed during prepaint
            if let Some(document) = prepaint.elements.document.take() {
                let _ = document.paint(
                    prepaint.interactivity.document_origin(),
                    line_height,
                    TextAlign::Left,
                    Some(bounds),
                    window,
                    cx,
                );
            }

            for quad in prepaint.elements.ime_marked.drain(..) {
                window.paint_quad(quad);
            }

            for quad in prepaint.elements.selection.drain(..) {
                window.paint_quad(quad);
            }

            if let Some(quad) = prepaint.elements.caret.take() {
                window.paint_quad(quad);
            }
        };

        self.interactivity.paint(
            global_id,
            inspector_id,
            bounds,
            hitbox.as_ref(),
            window,
            cx,
            perform_paint,
        );
    }
}

impl EditableTextElement {
    /// 查找或创建编辑状态实体：优先升级已附加的弱引用，否则按元素 id 创建键控状态。
    /// Find or create the editing state entity: upgrade the attached weak reference
    /// if possible, otherwise create a keyed state by element id.
    fn find_or_create_state(&self, window: &mut Window, cx: &mut App) -> Entity<EditableTextState> {
        if let Some(entity) = self.state_entity.borrow().upgrade() {
            return entity;
        }
        let Some(element_id) = self.interactivity.element_id.clone() else {
            unimplemented!("all input elements must be assigned an id")
        };

        let state = EditableTextState::use_keyed(element_id, window, cx);
        // 存储元素所拥有的实体的引用，供动作处理器访问。
        // store a reference to the entity owned by the element for access in action handlers
        *self.state_entity_rc().borrow_mut() = state.downgrade();
        state
    }

    /// 查找或创建光标实体，并使其订阅编辑状态。
    /// Find or create the caret entity, subscribed to the editing state.
    fn find_or_create_caret(
        &self,
        state: &Entity<EditableTextState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Caret> {
        let Some(element_id) = self.interactivity.element_id.clone() else {
            unimplemented!("all input elements must be assigned an id")
        };

        window.use_keyed_state(element_id, cx, |_window, cx| {
            let mut caret = Caret::default();
            caret.subscribe_to(state, cx);
            caret
        })
    }

    /// 注册本帧的输入处理器与鼠标事件监听（按下/抬起/移动）。
    /// Register this frame's input handler and mouse event listeners (down/up/move).
    fn process_frame_events(
        prepaint: &PrepaintState,
        bounds: Bounds<Pixels>,
        entity: &Entity<EditableTextState>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let inner_bounds = prepaint.interactivity.inner_bounds;
        let document_origin = prepaint.interactivity.document_origin();

        let ime_handler = ElementInputHandler::new(inner_bounds, entity.clone());
        window.handle_input(&prepaint.focus_handle, ime_handler, cx);

        window.on_mouse_event({
            let focus_handle = prepaint.focus_handle.clone();
            let state = entity.clone();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                if !bounds.contains(&event.position) {
                    return;
                }
                if event.button != MouseButton::Left {
                    return;
                }

                cx.stop_propagation();
                window.focus(&focus_handle, cx);

                let text_position = event.position - document_origin;
                state.update(cx, |state, cx| {
                    state.on_mouse_down(event, text_position, window, cx);
                });
            }
        });
        window.on_mouse_event({
            let state = entity.clone();
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                if event.button != MouseButton::Left {
                    return;
                }

                state.update(cx, |state, cx| {
                    state.on_mouse_up(event, window, cx);
                });
            }
        });
        window.on_mouse_event({
            let state = entity.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }

                let text_position = event.position - document_origin;
                state.update(cx, |state, cx| {
                    state.on_mouse_move(event, text_position, window, cx);
                });
            }
        });
    }
}

impl PrelayoutState {
    /// 执行文本布局并返回文本布局 ID；布局结果写回编辑状态，供预绘制、绘制与动作处理器使用。
    /// Perform text layout and return the text layout ID; the result is written back
    /// to the editing state for prepaint, paint and action handlers.
    fn perform_text_layout(self, unicode_bidi: UnicodeBidi, window: &mut Window) -> LayoutId {
        // 注意：大体上镜像 TextLayout::layout。
        // NOTE: Loosely mirrors TextLayout::layout
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let line_height = window.pixel_snap(
            text_style
                .line_height
                .to_pixels(font_size.into(), window.rem_size()),
        );

        let color = match self.show_placeholder {
            false => text_style.color,
            true => self.placeholder_color,
        };

        let text = self.text.unwrap_or_default();
        let shaped_text_style = TextStyle {
            color,
            ..text_style.clone()
        };

        window.request_measured_layout(
            Default::default(),
            // 此回调在不久的将来（预绘制之前，但并非立即）被调用，
            // 因此在布局引擎就绪之前，我们避免任何预先的工作。
            // This is invoked sometime in the near future (before prepaint but not immediately),
            // so we avoid doing any pre-emptive work until the layout engine is ready.
            move |known_dimensions, available_space, window, cx| {
                let runs = vec![gpui::TextRun {
                    len: text.len(),
                    font: text_style.font(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }];

                let width = known_dimensions.width.or(match available_space.width {
                    gpui::AvailableSpace::Definite(width) => Some(width),
                    gpui::AvailableSpace::MinContent | gpui::AvailableSpace::MaxContent => None,
                });
                let wrap_width = match text_style.white_space {
                    gpui::WhiteSpace::Normal => width,
                    gpui::WhiteSpace::Nowrap => None,
                };
                let alignment_width = width;
                let direction = ParagraphDirection::Auto;
                let options = TextLayoutOptions {
                    wrap_width,
                    line_clamp: text_style.line_clamp,
                    alignment_width,
                    text_align: text_style.text_align,
                    direction,
                    unicode_bidi,
                };

                let next_layout_state = EditableTextLayoutState {
                    size: None,
                    last_seen_storage_version: self.storage_version,
                    options,
                    text_style: shaped_text_style.clone(),
                    source: text.clone(),
                    font_size,
                    line_height,
                    supports_multiline: self.supports_multiline,
                    accepts_input: self.accepts_input,
                };

                if let Some(size) = self.prev_layout_state.reusable_size(&next_layout_state) {
                    return size;
                }

                // 上游 GPUI 自动整形双向文本，且其可编辑输入路径不应用 text-overflow 截断。
                // 因此对齐表示为文档平移，而非后端布局状态。
                // Upstream GPUI shapes bidirectional text automatically and its editable
                // input path does not apply text-overflow truncation. Alignment is therefore
                // represented as a document translation rather than as backend layout state.
                let document =
                    ShapedText::shape(text.clone(), font_size, &runs, options, line_height, window)
                        .map(Arc::new);
                let size = document
                    .as_ref()
                    .map_or_else(Size::default, |document| document.size(line_height));
                let alignment_offset = options.alignment_width.map_or(Pixels::ZERO, |width| {
                    match options.text_align {
                        TextAlign::Left => Pixels::ZERO,
                        TextAlign::Center => ((width - size.width) / 2.).max(Pixels::ZERO),
                        TextAlign::Right => (width - size.width).max(Pixels::ZERO),
                    }
                });
                let document_offset = point(alignment_offset, Pixels::ZERO);

                let layout_data = EditableTextLayoutResult {
                    supports_multiline: self.supports_multiline,
                    accepts_input: self.accepts_input,
                    // 在预绘制期间更新。 / updated during prepaint
                    scroll_bounds: Bounds::default(),
                    state: EditableTextLayoutState {
                        size: Some(size),
                        ..next_layout_state
                    },
                    document,
                    line_height,
                    document_offset,
                    next_scroll_offset: None,
                };

                // 更新状态，供预绘制、绘制与动作处理器使用。
                // request_measured_layout 会缓存此作用域，稍后在布局与预绘制之间处理，
                // 因此我们无法将这些值复制或移动到外部作用域。
                // Update the state for use in prepaint, paint, and action handlers.
                // request_measured_layout caches this scope for processing later
                // between layout and prepaint, so we cannot copy or move these values to the outer scope.
                self.state.update(cx, move |state, _cx| {
                    state.layout_data = layout_data;
                });

                size
            },
        )
    }
}

/// 预绘制期间构建的可绘制元素集合。 / Paintable elements built during prepaint.
#[derive(Default)]
struct PrepaintElements {
    /// 整形后的文本文档。 / Shaped text document.
    document: Option<Arc<ShapedText>>,
    /// 选区填充方块。 / Selection fill quads.
    selection: SmallVec<[PaintQuad; 20]>,
    /// IME 标记文本下划线方块。 / IME marked-text underline quads.
    ime_marked: SmallVec<[PaintQuad; 2]>,
    /// 光标方块。 / Caret quad.
    caret: Option<PaintQuad>,
}

impl PrepaintElements {
    /// 根据编辑状态与预绘制信息，构建文档、选区、IME 标记文本下划线与光标方块。
    /// Build document, selection, IME marked-text underline and caret quads from
    /// the editing state and prepaint information.
    fn build_elements(
        state: &EditableTextState,
        prepaint: &InteractivityPrepaint,
        colors: &EditableTextColors,
        caret_width: Pixels,
        caret_height: DefiniteLength,
        window: &mut Window,
    ) -> PrepaintElements {
        let mut elements = PrepaintElements::default();
        let Some(document) = &state.layout_data.document else {
            return elements;
        };

        let line_height = state.layout_data.line_height;
        let document_top = prepaint.scroll_offset.y;
        let document_bottom = document_top + line_height * document.line_count() as f32;

        if document_bottom < Pixels::ZERO || document_top > prepaint.inner_bounds.size.height {
            return elements;
        }

        let document_origin = prepaint.document_origin();
        let quads = |range: Range<usize>, color, offset_y| {
            let start = range.start.min(document.text.len());
            let end = range.end.min(document.text.len());

            document
                .selection_bounds(start..end, line_height)
                .into_iter()
                .map(move |bounds| {
                    gpui::fill(
                        Bounds::from_corners(
                            document_origin + bounds.origin + point(Pixels::ZERO, offset_y),
                            document_origin + bounds.bottom_right(),
                        ),
                        color,
                    )
                })
        };

        elements.document = Some(document.clone());

        elements.selection.extend(quads(
            state.selected_byte_range(),
            colors.selection,
            Pixels::ZERO,
        ));

        if let Some(range) = state.marked_range() {
            elements
                .ime_marked
                .extend(quads(range, colors.ime_underline, line_height - px(2.)));
        }

        if prepaint.caret_visible {
            let caret_point = document_origin
                + document
                    .visual_position_for_caret(state.visible_caret(), line_height)
                    .unwrap_or_default();
            let caret_height = caret_height.to_pixels(line_height.into(), window.rem_size());
            let vertical_offset = (line_height - caret_height) / 2.;
            elements.caret = Some(gpui::fill(
                Bounds::new(
                    caret_point + point(Pixels::ZERO, vertical_offset),
                    size(caret_width, caret_height),
                ),
                colors.caret,
            ));
        }

        elements
    }
}

#[cfg(test)]
mod upstream_migration_tests {
    //! 上游迁移后的真实事件链回归测试。 / Regression tests for the real
    //! event chain after the upstream migration.

    use super::*;
    use crate::input::{CaretPosition, StringStorage, actions};
    use gpui::{
        AppContext, Context, IntoElement, Modifiers, MouseButton, ParentElement, Render,
        TestAppContext, VisualTestContext, div, point, px,
    };

    /// 测试使用的平台编辑快捷键；macOS 使用 Command，其他平台使用 Control。 /
    /// Platform editing keystrokes used by tests: Command on macOS and Control elsewhere.
    #[cfg(target_os = "macos")]
    mod platform_keys {
        pub(super) const SELECT_ALL: &str = "cmd-a";
        pub(super) const CUT: &str = "cmd-x";
        pub(super) const PASTE: &str = "cmd-v";
        pub(super) const UNDO: &str = "cmd-z";
        pub(super) const REDO: &str = "cmd-shift-z";
    }

    /// 测试使用的平台编辑快捷键；macOS 使用 Command，其他平台使用 Control。 /
    /// Platform editing keystrokes used by tests: Command on macOS and Control elsewhere.
    #[cfg(not(target_os = "macos"))]
    mod platform_keys {
        pub(super) const SELECT_ALL: &str = "ctrl-a";
        pub(super) const CUT: &str = "ctrl-x";
        pub(super) const PASTE: &str = "ctrl-v";
        pub(super) const UNDO: &str = "ctrl-z";
        pub(super) const REDO: &str = "ctrl-shift-z";
    }

    /// 输入元素探针视图。 / Input-element probe view.
    struct ProbeView {
        /// 被测编辑状态 / editing state under test
        input: Entity<EditableTextState>,
        /// 是否居中文本 / whether to center text
        center: bool,
        /// 是否多行输入 / whether multiline input is enabled
        multiline: bool,
    }

    impl Render for ProbeView {
        /// 渲染一个尺寸确定的单行输入元素。 / Render one fixed-size single-line input element.
        ///
        /// Params：
        /// - `_window`（`&mut Window`）：窗口上下文（未使用） / window context (unused)
        /// - `_cx`（`&mut Context<Self>`）：视图上下文（未使用） / view context (unused)
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let input = editable_text("probe-input")
                .multiline(self.multiline)
                .state(self.input.downgrade())
                .w(px(200.))
                .h(px(30.))
                .text_size(px(18.))
                .line_height(px(24.))
                .whitespace_nowrap()
                .overflow_x_scroll();
            div().child(if self.center {
                input.text_align(TextAlign::Center)
            } else {
                input
            })
        }
    }

    /// 建立带焦点的输入探针窗口。 / Build a focused input probe window.
    ///
    /// Params：
    /// - `cx`（`&mut TestAppContext`）：测试应用上下文 / test app context
    /// - `text`（`&str`）：初始文本 / initial text
    /// - `center`（`bool`）：是否启用居中对齐 / whether center alignment is enabled
    fn harness(
        cx: &mut TestAppContext,
        text: &str,
        center: bool,
    ) -> (Entity<EditableTextState>, VisualTestContext) {
        cx.update(actions::init);
        let input = cx.new(|cx| EditableTextState::new(StringStorage::from(text), cx));
        let probe = input.clone();
        let (_view, visual) = cx.add_window_view(move |_window, _cx| ProbeView {
            input: probe,
            center,
            multiline: false,
        });
        let mut visual = visual;
        visual.update(|window, cx| {
            let focus_handle = input.read(cx).focus_handle(cx);
            window.focus(&focus_handle, cx);
            window.draw(cx).clear(cx);
        });
        visual.run_until_parked();
        (input, visual)
    }

    /// 验证真实键盘输入、方向键、退格、全选与替换输入沿完整事件链工作。
    /// Verify real typed input, arrows, Backspace, select-all and replacement
    /// input through the complete event chain.
    #[gpui::test]
    fn typed_text_and_editing_keys_work_through_event_chain(cx: &mut TestAppContext) {
        let (input, mut cx) = harness(cx, "", false);

        cx.simulate_input("abc");
        cx.read(|cx| {
            let input = input.read(cx);
            assert_eq!(input.as_str(), "abc");
            assert_eq!(input.caret_selection().caret.index, 3);
        });

        cx.simulate_keystrokes("left");
        cx.read(|cx| assert_eq!(input.read(cx).caret_selection().caret.index, 2));

        cx.simulate_keystrokes("backspace");
        cx.read(|cx| {
            let input = input.read(cx);
            assert_eq!(input.as_str(), "ac");
            assert_eq!(input.caret_selection().caret.index, 1);
        });

        cx.simulate_keystrokes(platform_keys::SELECT_ALL);
        cx.read(|cx| assert_eq!(input.read(cx).selected_byte_range(), 0..2));

        cx.simulate_input("z");
        cx.read(|cx| {
            let input = input.read(cx);
            assert_eq!(input.as_str(), "z");
            assert_eq!(input.caret_selection().caret.index, 1);
        });
    }

    /// 返回指定字节光标在测试窗口中的可视坐标（行垂直中心）。
    /// Return the visual test-window coordinate of the given byte caret
    /// (vertically centered on its line).
    ///
    /// Params：
    /// - `cx`（`&mut VisualTestContext`）：测试窗口上下文 / test window context
    /// - `input`（`&Entity<EditableTextState>`）：编辑状态 / editing state
    /// - `index`（`usize`）：UTF-8 字节光标 / UTF-8 byte caret
    fn point_for_caret_index(
        cx: &mut VisualTestContext,
        input: &Entity<EditableTextState>,
        index: usize,
    ) -> gpui::Point<gpui::Pixels> {
        cx.read(|cx| {
            let input = input.read(cx);
            let line_height = input.layout_data.line_height;
            let position = input
                .layout_data
                .document
                .as_ref()
                .expect("probe document laid out")
                .visual_position_for_caret(
                    CaretPosition::attached_to_next_cluster(index),
                    line_height,
                )
                .expect("probe caret position");
            position
                + input.layout_data.document_offset
                + point(gpui::Pixels::ZERO, line_height / 2.)
        })
    }

    /// 验证鼠标按下/拖动/抬起沿真实命中链建立字节选择。
    /// Verify mouse press, drag and release build a byte selection through
    /// the real hit-test chain.
    #[gpui::test]
    fn mouse_drag_selects_text_through_hit_testing(cx: &mut TestAppContext) {
        let (input, mut cx) = harness(cx, "abcd", false);
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let zero = point_for_caret_index(&mut cx, &input, 0);
        let one = point_for_caret_index(&mut cx, &input, 1);
        let two = point_for_caret_index(&mut cx, &input, 2);
        let start = point(one.x + (two.x - one.x) * 0.75, one.y);
        let end = point(zero.x + (one.x - zero.x) * 0.25, one.y);

        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());

        cx.read(|cx| assert_eq!(input.read(cx).selected_byte_range(), 0..2));
    }

    /// 验证单行 Enter 不插入换行。 / Verify Enter inserts no newline in
    /// single-line input.
    #[gpui::test]
    fn enter_is_transparent_in_single_line_input(cx: &mut TestAppContext) {
        let (single, mut cx) = harness(cx, "", false);
        cx.simulate_input("ab");
        cx.simulate_keystrokes("enter");
        cx.simulate_input("c");
        cx.read(|cx| assert_eq!(single.read(cx).as_str(), "abc"));
    }

    /// 验证多行 Enter 插入换行。 / Verify Enter inserts a newline in a
    /// multiline text area.
    #[gpui::test]
    fn enter_inserts_newline_in_multiline_area(cx: &mut TestAppContext) {
        cx.update(actions::init);
        let input = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let probe = input.clone();
        let (_view, visual) = cx.add_window_view(move |_window, _cx| ProbeView {
            input: probe,
            center: false,
            multiline: true,
        });
        let mut visual = visual;
        visual.update(|window, cx| {
            let focus_handle = input.read(cx).focus_handle(cx);
            window.focus(&focus_handle, cx);
            window.draw(cx).clear(cx);
        });
        visual.run_until_parked();

        visual.simulate_input("ab");
        visual.simulate_keystrokes("enter");
        visual.simulate_input("c");
        visual.read(|cx| {
            assert_eq!(
                input.read(cx).as_str(),
                "ab
c"
            )
        });
    }

    /// 验证剪切/粘贴键绑定经过测试平台剪贴板完成真实往返。
    /// Verify cut/paste bindings round-trip through the test platform
    /// clipboard.
    #[gpui::test]
    fn cut_and_paste_roundtrip_through_clipboard(cx: &mut TestAppContext) {
        let (input, mut cx) = harness(cx, "", false);
        cx.simulate_input("abc");
        cx.simulate_keystrokes(platform_keys::SELECT_ALL);
        cx.simulate_keystrokes(platform_keys::CUT);
        cx.read(|cx| assert_eq!(input.read(cx).as_str(), ""));

        cx.simulate_keystrokes(platform_keys::PASTE);
        cx.read(|cx| {
            let input = input.read(cx);
            assert_eq!(input.as_str(), "abc");
            assert_eq!(input.caret_selection().caret.index, 3);
        });
    }

    /// 验证撤销/重做键绑定驱动画面上真实编辑历史。
    /// Verify undo/redo bindings drive the real editing history.
    #[gpui::test]
    fn undo_and_redo_keys_restore_typed_text(cx: &mut TestAppContext) {
        let (input, mut cx) = harness(cx, "", false);
        cx.simulate_input("z");
        cx.read(|cx| assert_eq!(input.read(cx).as_str(), "z"));

        cx.simulate_keystrokes(platform_keys::UNDO);
        cx.read(|cx| assert_eq!(input.read(cx).as_str(), ""));

        cx.simulate_keystrokes(platform_keys::REDO);
        cx.read(|cx| assert_eq!(input.read(cx).as_str(), "z"));
    }

    /// 验证居中对齐转换为文档偏移，使文本确实进入内容盒中心。
    /// Verify center alignment becomes a document offset so text truly enters
    /// the center of the content box.
    #[gpui::test]
    fn centered_text_gets_a_positive_document_offset(cx: &mut TestAppContext) {
        let (input, mut cx) = harness(cx, "abc", true);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.read(|cx| {
            let layout = &input.read(cx).layout_data;
            assert!(
                layout.document_offset.x > gpui::Pixels::ZERO,
                "centered short text should be translated right: {:?}",
                layout.document_offset
            );
        });
    }
}
