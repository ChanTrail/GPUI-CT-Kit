//! 分割容器组件装配 / Split-container assembly
//!
//! 外层只装配导出；方向、约束与比例数学在 `types.rs`，元素呈现与拖拽
//! 接线在 `view.rs`。
//!
//! The outer layer only assembles exports; direction, constraints, and
//! ratio math live in `types.rs`, while element presentation and drag
//! wiring live in `view.rs`.

mod view;

pub use gpui_ct_kit_base::state::SplitDirection;
pub use view::{DEFAULT_SPLITTER_SIZE, SPLITTER_HIT_SLOP, Split, SplitRatioCallback};
