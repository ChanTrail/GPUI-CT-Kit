//! 缩放百分比纯数学测试。
//!
//! Pure zoom-percentage math tests.
//!
//! 期望值逐一对齐 StripchatRecorder `imageZoom.ts` 的文档化语义（含
//! 其注释中的具体数字例），保证移植无漂移。 / expected values follow
//! the documented semantics of StripchatRecorder's `imageZoom.ts` one by
//! one (including the concrete numeric examples in its comments),
//! guaranteeing a drift-free port.

use crate::image_viewer::zoom::{
    IMAGE_MAX_ZOOM_PERCENT, IMAGE_MIN_ZOOM_PERCENT, parse_zoom_percent_input, stepped_zoom_percent,
    transform_scale_for_zoom_percent, zoom_percent_for, zoom_percent_for_slider_position,
    zoom_slider_position_for,
};

/// 显示百分比 = 适配倍率 × 变换缩放。 / displayed percentage = fit ratio
/// times transform scale.
#[test]
fn zoom_percent_combines_fit_ratio_and_transform_scale() {
    // 自然尺寸显示：fit 1 × scale 1 = 100%。 / natural display: fit 1 x
    // scale 1 = 100%.
    assert_eq!(zoom_percent_for(1.0, 1.0), 100);
    // 大图适配进视口缩到 40%：变换 1 也显示 40%（BandiView 口径）。 /
    // a large image fitted into the viewport at 40%: transform 1 still
    // displays 40% (BandiView convention).
    assert_eq!(zoom_percent_for(0.4, 1.0), 40);
    // 适配 40% 再放大两倍变换：80%。 / fitted at 40% with a doubling
    // transform: 80%.
    assert_eq!(zoom_percent_for(0.4, 2.0), 80);
}

/// 滚轮步进是整数百分点加减而非倍率乘法。 / wheel steps add or subtract
/// integer percentage points rather than multiplying ratios.
#[test]
fn stepped_zoom_moves_in_percentage_points() {
    // 参考实现文档例：40% 放大一步是 45% 而不是 44%。 / the reference
    // implementation's documented example: one step up from 40% is 45%,
    // not 44%.
    assert_eq!(stepped_zoom_percent(40, 1), 45);
    assert_eq!(stepped_zoom_percent(40, -1), 35);
    // 边界钳制。 / boundary clamping.
    assert_eq!(
        stepped_zoom_percent(IMAGE_MIN_ZOOM_PERCENT, -1),
        IMAGE_MIN_ZOOM_PERCENT
    );
    assert_eq!(stepped_zoom_percent(998, 1), IMAGE_MAX_ZOOM_PERCENT);
}

/// 变换倍率换算：百分比/适配倍率。 / transform-scale conversion:
/// percentage over fit ratio.
#[test]
fn transform_scale_conversion_inverts_fit_ratio() {
    assert_eq!(transform_scale_for_zoom_percent(100, 1.0), 1.0);
    // 适配 50% 的图片显示 100% 需要两倍变换。 / an image fitted at 50%
    // needs a doubling transform to display at 100%.
    assert_eq!(transform_scale_for_zoom_percent(100, 0.5), 2.0);
    assert_eq!(transform_scale_for_zoom_percent(50, 0.5), 1.0);
    // 非法输入回退 1。 / invalid input falls back to 1.
    assert_eq!(transform_scale_for_zoom_percent(100, 0.0), 1.0);
}

/// 对数滑块映射：端点固定、中点对几何中值。 / logarithmic slider
/// mapping: endpoints fixed, midpoint at the geometric mean.
#[test]
fn slider_logarithmic_mapping_endpoints_and_midpoint() {
    assert_eq!(zoom_slider_position_for(IMAGE_MIN_ZOOM_PERCENT), 0);
    assert_eq!(zoom_slider_position_for(IMAGE_MAX_ZOOM_PERCENT), 1000);
    // 5%-1000% 的几何中值 = 5×sqrt(200) ≈ 70.7，滑块中点应映射回它。 /
    // the geometric mean of 5%-1000% is 5*sqrt(200) ≈ 70.7, and the
    // slider midpoint should map back to it.
    assert_eq!(zoom_percent_for_slider_position(500, 100), 71);
    // 往返一致性。 / round-trip consistency.
    for percent in [5, 20, 71, 100, 400, 1000] {
        let position = zoom_slider_position_for(percent);
        let back = zoom_percent_for_slider_position(position, percent);
        assert!(
            (back - percent).abs() <= 1,
            "round-trip {percent} -> {position} -> {back} drifts"
        );
    }
}

/// 低倍率端的方向性补偿：位置确实移动但四舍五入吞掉方向时补 1 个百
/// 分点。 / directional compensation at the low-zoom end: when the
/// position genuinely moved but rounding swallowed the direction,
/// compensate one percentage point.
#[test]
fn slider_low_end_directional_compensation() {
    let position_5 = zoom_slider_position_for(5);
    // 参考实现文档例：5% 处一个滑块步进约 5.27%，直接四舍五入得 5
    // ——补偿后必须给到 6。 / the reference implementation's documented
    // example: one slider step at 5% is about 5.27%, which plain rounding
    // turns back into 5 — after compensation it must yield 6.
    assert_eq!(zoom_percent_for_slider_position(position_5 + 1, 5), 6);
    // 反向同理。 / the reverse direction likewise.
    let position_6 = zoom_slider_position_for(6);
    if position_6 > 0 {
        let back = zoom_percent_for_slider_position(position_6 - 1, 6);
        assert!(
            back < 6,
            "moving down from 6 must not stay at 6, got {back}"
        );
    }
}

/// 百分比输入解析：整数、小数、可选百分号、边界钳制与非法形状。 /
/// percent input parsing: integers, decimals, optional percent sign,
/// boundary clamping and invalid shapes.
#[test]
fn zoom_input_parsing_shapes_and_clamps() {
    assert_eq!(parse_zoom_percent_input("45"), Some(45));
    assert_eq!(parse_zoom_percent_input("45%"), Some(45));
    assert_eq!(parse_zoom_percent_input(" 45.4 "), Some(45));
    assert_eq!(parse_zoom_percent_input("45.5"), Some(46));
    // 越界按边界收敛而非拒绝（参考实现语义）。 / out-of-range input is
    // clamped rather than rejected (reference semantics).
    assert_eq!(parse_zoom_percent_input("0"), Some(IMAGE_MIN_ZOOM_PERCENT));
    assert_eq!(
        parse_zoom_percent_input("99999"),
        Some(IMAGE_MAX_ZOOM_PERCENT)
    );
    // 非法形状。 / invalid shapes.
    assert_eq!(parse_zoom_percent_input("abc"), None);
    assert_eq!(parse_zoom_percent_input(""), None);
    assert_eq!(parse_zoom_percent_input("%"), None);
    assert_eq!(parse_zoom_percent_input("4.5.6"), None);
    assert_eq!(parse_zoom_percent_input("5."), None);
    assert_eq!(parse_zoom_percent_input("-45"), None);
}
