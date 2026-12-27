//! 输入框几何推导 / Input geometry derivation
//!
//! 本文件只负责纯几何与元素 id 计算：尺寸档位到控件高度、内边距
//! 比例推导、内容盒高度地板值以及可编辑元素/边框元素 id。它不读取
//! 主题，也不构造任何 gpui 元素。
//!
//! This file only performs pure geometry and element-id calculation:
//! size-step to control-height resolution, proportional padding
//! derivation, the content-height floor and editable/frame element ids.
//! It neither reads the theme nor constructs any gpui elements.

use super::metrics::{INPUT_PADDING_X, INPUT_PADDING_Y};
use super::model::Input;
use crate::theme::{Size, tokens};
use gpui::{ElementId, EntityId};

/// 输入框单帧几何与 id 解析结果。 / Resolved one-frame input geometry and ids.
pub(super) struct InputGeometry {
    /// 控件高度（基准像素）。 / Control height (base pixels).
    pub(super) height: f32,
    /// 水平内边距（基准像素）。 / Horizontal padding (base pixels).
    pub(super) padding_x: f32,
    /// 垂直内边距（基准像素）。 / Vertical padding (base pixels).
    pub(super) padding_y: f32,
    /// 文本内容盒高度（基准像素，最小 1px）。 / Text content-box height (base pixels, minimum 1px).
    pub(super) content_height: f32,
    /// 可编辑元素 id。 / Editable element id.
    pub(super) editable_id: ElementId,
    /// 边框容器元素 id。 / Frame container element id.
    pub(super) frame_id: ElementId,
}

/// 解析尺寸档位为控件高度（基准像素，与按钮同刻度）。
/// Resolve the size step into a control height (base pixels, same scale
/// as the button).
///
/// Params：
/// - `size`（[`Size`]）：尺寸档位 / size step
pub(super) fn control_height(size: Size) -> f32 {
    match size {
        Size::XSmall => tokens::CONTROL_HEIGHT * 0.6,
        Size::Small => tokens::CONTROL_HEIGHT * 0.8,
        Size::Medium => tokens::CONTROL_HEIGHT,
        Size::Large => tokens::CONTROL_HEIGHT * 1.2,
        Size::Size(px) => f32::from(px),
    }
}

/// 计算单帧输入框几何与元素 id。 / Compute one-frame input geometry and element ids.
///
/// 内边距随高度按比例推导（标准控件高 41px 下水平 10px、垂直 4px）；
/// 显式统一/分轴覆盖优先，分轴值再优先于统一值。内容盒高在 padding
/// 过大时以 1px 地板值保底。 / Padding scales proportionally with the
/// height (10px at the standard 41px control height, same as the legacy
/// implementation); explicit uniform/per-axis overrides win, with per-axis
/// values taking precedence over uniform ones. The content-box height is
/// floored at 1px against oversized padding.
///
/// Params：
/// - `input`（`&Input`）：输入框呈现配置 / input presentation configuration
/// - `entity_id`（[`EntityId`]）：状态实体 id / state entity id
pub(super) fn resolve(input: &Input, entity_id: EntityId) -> InputGeometry {
    let height = control_height(input.size);
    let derived_x = INPUT_PADDING_X * height / tokens::CONTROL_HEIGHT;
    let derived_y = INPUT_PADDING_Y * height / tokens::CONTROL_HEIGHT;
    let padding_x = input.padding_x.or(input.padding).unwrap_or(derived_x);
    let padding_y = input.padding_y.or(input.padding).unwrap_or(derived_y);
    // 内容盒高 = 输入框高 − 2×边框 − 2×垂直 padding——行盒与之同高，
    // glyph 借半行距在内容盒内垂直居中。边框必须计入：28px 框若漏算
    // 双边框，行盒（22.5px）会比实际可用高度（20.5px）大出 2px——
    // 溢出的行盒使半行距居中参考系整体偏移，文本视觉不再居中。
    // borderless 模式无边框可扣。 / Content-box height = input height −
    // 2×border − 2×vertical padding — the line box matches it, centering
    // glyphs inside the content box via half-leading. The border must be
    // counted: a 28px frame missing the two borders leaves the line box
    // (22.5px) 2px taller than the actual available height (20.5px) —
    // the overflowing line box shifts the half-leading centering frame
    // of reference wholesale, decentering the text visually. Borderless
    // mode has no border to deduct.
    let border_px = if input.borderless { 0.0 } else { 1.0 };
    let content_height = (height - 2.0 * border_px - 2.0 * padding_y).max(1.0);
    // 元素 id：可编辑元素用主 id（可覆盖），容器用派生 id（点击
    // 转发焦点需要交互态）。 / Element ids: the editable element takes
    // the primary id (overridable) while the container takes a derived one
    // (click-to-focus forwarding needs interactivity).
    let editable_id = input
        .id
        .clone()
        .unwrap_or_else(|| ElementId::NamedInteger("input".into(), entity_id.as_u64()));
    let frame_id = ElementId::NamedInteger("input-frame".into(), entity_id.as_u64());
    InputGeometry {
        height,
        padding_x,
        padding_y,
        content_height,
        editable_id,
        frame_id,
    }
}
