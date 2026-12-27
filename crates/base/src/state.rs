//! 复合行为状态机 / Composite behavior state machines
//!
//! 树、分割、查看器三类跨组件复用的纯行为状态：它们持有数据与交互
//! 状态（展开、比例、缩放），不做任何绘制。组件层将其内嵌进实体并
//! 叠加主题样式。 / Pure behavior state for trees, splits and viewers:
//! these hold data and interaction state (expansion, ratios, zoom) and do
//! no painting. The component layer embeds them into entities and layers
//! theme styling on top.

pub mod split_state;
pub mod tree_state;
pub mod viewer_state;

pub use split_state::*;
pub use tree_state::*;
pub use viewer_state::*;
