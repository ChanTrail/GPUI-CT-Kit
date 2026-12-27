//! 主题颜色令牌 / Theme color tokens
//!
//! 对齐 gpui-kit `ThemeColor` 的平铺令牌结构：所有颜色集中在
//! 一个结构体中，组件渲染时经 `cx.theme()` 直接读取，不再层层
//! 透传调色板参数。命名沿用 shadcn/ui CSS 变量（zinc 主题），
//! 并补充按钮三态（rest/hover/active）与状态色等窗口控件常用令牌。
//!
//! Mirrors the flat token structure of gpui-kit's `ThemeColor`: all
//! colors live in one struct, components read them via `cx.theme()`
//! during render, and no palette threading is needed. Names follow the
//! shadcn/ui CSS variables (zinc theme), extended with button tri-state
//! (rest/hover/active) and status-color tokens used by window chrome.

use gpui::{Hsla, rgb, rgba};

/// 由 0xRRGGBB 整数构造不透明 `Hsla`。
/// Build an opaque `Hsla` from a 0xRRGGBB integer.
///
/// 六位的 `0xRRGGBB` 与八位的 `0xRRGGBBAA` 在数值上存在二义性
/// （例如 `0x000000cc` 可以是纯蓝，也可以是半透明黑），因此不透明
/// 颜色与透明颜色必须分别调用 [`hex`] / [`hex_alpha`]，不能用同一个
/// 入口按数值猜格式。
/// Six-digit `0xRRGGBB` and eight-digit `0xRRGGBBAA` are numerically
/// ambiguous (`0x000000cc` may be opaque blue or translucent black), so
/// opaque and alpha colors must call [`hex`] / [`hex_alpha`] explicitly
/// instead of letting one entry point guess the format from the integer.
///
/// Params：
/// - `color`（`u32`）：0xRRGGBB 颜色整数 / 0xRRGGBB color integer
fn hex(color: u32) -> Hsla {
    rgb(color).into()
}

/// 由 0xRRGGBBAA 整数构造带透明通道的 `Hsla`。
/// Build an alpha-bearing `Hsla` from a 0xRRGGBBAA integer.
///
/// Params：
/// - `color`（`u32`）：0xRRGGBBAA 颜色整数 / 0xRRGGBBAA color integer
fn hex_alpha(color: u32) -> Hsla {
    rgba(color).into()
}

/// 一套已解析的主题颜色令牌（单一主题）。
/// One resolved set of theme color tokens (single theme).
///
/// 字段分四组：
/// 1. shadcn 核心令牌（background/foreground/…/ring）
/// 2. 按钮三态令牌（`button_*` rest/hover/active）
/// 3. 窗口控件别名与结构色（caret、overlay 等）
/// 4. 状态色（success/warning/note/info）
///
/// Fields come in four groups:
/// 1. shadcn core tokens (background/foreground/…/ring)
/// 2. button tri-state tokens (`button_*` rest/hover/active)
/// 3. window-chrome aliases and structural colors (caret, overlay, …)
/// 4. status colors (success/warning/note/info)
#[derive(Clone, Copy, Debug)]
pub struct ThemeColor {
    // ---- shadcn 核心令牌 / shadcn core tokens ----
    /// 窗口根背景（`--background`）。 / Root window background.
    pub background: Hsla,
    /// 前景 / 主文字色（`--foreground`）。 / Foreground / primary text.
    pub foreground: Hsla,
    /// 卡片表面（`--card`）。 / Card surface.
    pub card: Hsla,
    /// 卡片前景（`--card-foreground`）。 / Card foreground.
    pub card_foreground: Hsla,
    /// 浮层表面（`--popover`）。 / Popover surface.
    pub popover: Hsla,
    /// 浮层前景（`--popover-foreground`）。 / Popover foreground.
    pub popover_foreground: Hsla,
    /// 主按钮底色（`--primary`）。 / Primary button fill.
    pub primary: Hsla,
    /// 主按钮前景（`--primary-foreground`）。 / Primary button foreground.
    pub primary_foreground: Hsla,
    /// 次级填充（`--secondary`）。 / Secondary fill.
    pub secondary: Hsla,
    /// 次级前景（`--secondary-foreground`）。 / Secondary foreground.
    pub secondary_foreground: Hsla,
    /// 弱化表面（`--muted`）。 / Muted surface.
    pub muted: Hsla,
    /// 弱化文字（`--muted-foreground`）。 / Muted text.
    pub muted_foreground: Hsla,
    /// 强调表面 / 悬停填充（`--accent`）。 / Accent surface / hover fill.
    pub accent: Hsla,
    /// 强调前景（`--accent-foreground`）。 / Accent foreground.
    pub accent_foreground: Hsla,
    /// 破坏性操作底色（`--destructive`）。 / Destructive action fill.
    pub destructive: Hsla,
    /// 破坏性操作前景（`--destructive-foreground`）。 / Destructive foreground.
    pub destructive_foreground: Hsla,
    /// 分隔线 / 边框（`--border`）。 / Hairline border.
    pub border: Hsla,
    /// 输入框边框（`--input`）。 / Input border.
    pub input: Hsla,
    /// 焦点环（`--ring`）。 / Focus ring.
    pub ring: Hsla,

    // ---- 按钮三态令牌 / Button tri-state tokens ----
    // gpui-kit 为每个按钮变体给出 rest/hover/active/foreground 四色；
    // 这里对应用到的变体同构展开。hover 未单独定义时由组件以
    // 透明度叠加推导（对齐 gpui-kit 的 Colorize 约定）。
    // gpui-kit defines rest/hover/active/foreground per variant; the
    // variants this application uses unfold the same way. Where no
    // dedicated hover token exists, components derive it with opacity
    // overlays (gpui-kit's Colorize convention).
    /// 主按钮悬停底色。 / Primary button hover fill.
    pub button_primary_hover: Hsla,
    /// 主按钮按下底色。 / Primary button active fill.
    pub button_primary_active: Hsla,
    /// 次级按钮悬停填充。 / Secondary hover fill.
    pub button_secondary_hover: Hsla,
    /// 次级按钮按下填充。 / Secondary active fill.
    pub button_secondary_active: Hsla,
    /// 危险按钮悬停底色。 / Danger button hover fill.
    pub button_danger_hover: Hsla,
    /// 危险按钮按下底色。 / Danger button active fill.
    pub button_danger_active: Hsla,
    /// 幽灵按钮悬停填充（= accent）。 / Ghost hover fill (= accent).
    pub button_ghost_hover: Hsla,
    /// 幽灵按钮按下填充（= secondary）。 / Ghost active fill (= secondary).
    pub button_ghost_active: Hsla,

    // ---- 窗口控件别名与结构色 / Window-chrome aliases and structural colors ----
    /// 输入框光标色。 / Text-input caret color.
    pub caret: Hsla,
    /// 遮罩底色（模态背后的压暗层）。 / Overlay backdrop behind modals.
    pub overlay_backdrop: Hsla,
    /// 表格斑马纹填充。 / Table zebra-stripe fill.
    pub table_row_even: Hsla,
    /// 滚动条滑块。 / Scrollbar thumb.
    pub scrollbar_thumb: Hsla,
    /// 完全透明（占位/推导基准）。 / Fully transparent (placeholder/derivation base).
    pub transparent: Hsla,

    // ---- 状态色 / Status colors ----
    /// 成功 / 就绪（green-500）。 / Success / ready (green-500).
    pub success: Hsla,
    /// 警示说明（amber）。 / Warning note (amber).
    pub warning: Hsla,
    /// 推荐提示（emerald）。 / Recommendation note (emerald).
    pub note: Hsla,
    /// 信息提示（blue-500）。 / Informational note (blue-500).
    pub info: Hsla,
}

impl ThemeColor {
    /// shadcn zinc 浅色令牌组。 / Light shadcn zinc token set.
    pub fn light() -> Self {
        let accent = hex(0xf4f4f5);
        let secondary = hex(0xf4f4f5);
        Self {
            background: hex(0xffffff),
            foreground: hex(0x09090b),
            card: hex(0xffffff),
            card_foreground: hex(0x09090b),
            popover: hex(0xffffff),
            popover_foreground: hex(0x09090b),
            primary: hex(0x18181b),
            primary_foreground: hex(0xfafafa),
            secondary,
            secondary_foreground: hex(0x18181b),
            muted: hex(0xf4f4f5),
            muted_foreground: hex(0x71717a),
            accent,
            accent_foreground: hex(0x18181b),
            destructive: hex(0xe7000b),
            destructive_foreground: hex(0xfafafa),
            border: hex(0xe4e4e7),
            input: hex(0xe4e4e7),
            ring: hex(0xa1a1aa),
            button_primary_hover: hex(0x27272a),
            button_primary_active: hex(0x3f3f46),
            button_secondary_hover: hex(0xe4e4e7),
            button_secondary_active: hex(0xd4d4d8),
            button_danger_hover: hex(0xc10007),
            button_danger_active: hex(0x9f0712),
            button_ghost_hover: accent,
            button_ghost_active: secondary,
            caret: hex(0x09090b),
            overlay_backdrop: hex_alpha(0x000000cc),
            table_row_even: hex_alpha(0x09090b08),
            scrollbar_thumb: hex_alpha(0x09090b33),
            transparent: hex_alpha(0x00000000),
            success: hex(0x22c55e),
            warning: hex(0xd97706),
            note: hex(0x059669),
            info: hex(0x3b82f6),
        }
    }

    /// shadcn zinc 深色令牌组。 / Dark shadcn zinc token set.
    pub fn dark() -> Self {
        let accent = hex(0x27272a);
        let secondary = hex(0x27272a);
        Self {
            background: hex(0x09090b),
            foreground: hex(0xfafafa),
            card: hex(0x18181b),
            card_foreground: hex(0xfafafa),
            popover: hex(0x18181b),
            popover_foreground: hex(0xfafafa),
            primary: hex(0xe4e4e7),
            primary_foreground: hex(0x18181b),
            secondary,
            secondary_foreground: hex(0xfafafa),
            muted: hex(0x27272a),
            muted_foreground: hex(0xa1a1aa),
            accent,
            accent_foreground: hex(0xfafafa),
            destructive: hex(0xff6467),
            destructive_foreground: hex(0xfafafa),
            border: hex_alpha(0xffffff1a),
            input: hex_alpha(0xffffff26),
            ring: hex(0x71717a),
            button_primary_hover: hex(0xd4d4d8),
            button_primary_active: hex(0xa1a1aa),
            button_secondary_hover: hex(0x3f3f46),
            button_secondary_active: hex(0x52525b),
            button_danger_hover: hex(0xff3f42),
            button_danger_active: hex(0xe7000b),
            button_ghost_hover: accent,
            button_ghost_active: secondary,
            caret: hex(0xfafafa),
            overlay_backdrop: hex_alpha(0x000000cc),
            table_row_even: hex_alpha(0xffffff06),
            scrollbar_thumb: hex_alpha(0xffffff33),
            transparent: hex_alpha(0x00000000),
            success: hex(0x22c55e),
            warning: hex(0xf59e0b),
            note: hex(0x10b981),
            info: hex(0x3b82f6),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{hex, hex_alpha};

    /// 验证六位颜色恒为不透明，且不会被误当作 RGBA 字节重排。
    /// Verify six-digit colors are always opaque and are never
    /// reinterpreted as byte-shifted RGBA values.
    #[test]
    fn hex_is_opaque_rgb() {
        let color = hex(0x09090b);
        assert_eq!(color.a, 1.0);
        // 若错误地走 `rgba(0x09090b)`，alpha 会变为 11/255。
        // With the incorrect `rgba(0x09090b)` path, alpha becomes 11/255.
        assert!(color.a > 0.999);
    }

    /// 验证八位颜色保留显式 alpha 通道。
    /// Verify eight-digit colors preserve their explicit alpha channel.
    #[test]
    fn hex_alpha_preserves_alpha() {
        let color = hex_alpha(0xffffff1a);
        assert!((color.a - 26.0 / 255.0).abs() < 0.001);
    }

    /// 验证全零 RGBA 是真透明，而不是不透明黑。
    /// Verify zero RGBA is truly transparent rather than opaque black.
    #[test]
    fn zero_rgba_is_transparent() {
        assert_eq!(hex_alpha(0x00000000).a, 0.0);
    }
}
