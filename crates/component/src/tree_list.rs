//! 递归树列表组件装配 / Recursive tree-list assembly
//!
//! 公共导出包含节点模型、状态实体、事件与无状态视图；递归呈现逻辑
//! 位于 `view.rs`，状态迁移位于 `state.rs`，节点模型位于 `node.rs`，
//! 事件载荷位于 `events.rs`。
//!
//! Public exports include the node model, state entity, events, and the
//! stateless view; recursive presentation lives in `view.rs`, state
//! transitions in `state.rs`, the node model in `node.rs`, and event
//! payloads in `events.rs`.

mod events;
mod node;
mod state;
mod view;

pub use events::TreeListEvent;
pub use node::TreeNode;
pub use state::TreeListState;
pub use view::{DEFAULT_INDENT_WIDTH, DEFAULT_ROW_HEIGHT, TreeList, TreeNodeCallback};
