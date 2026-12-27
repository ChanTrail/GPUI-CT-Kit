//! 图片查看器缩放百分比纯数学。
//!
//! Pure zoom-percentage math for the image viewer.
//!
//! 语义逐行移植自 StripchatRecorder 的 `imageZoom.ts`，保证两个项目在
//! 同一图片上的缩放手感完全一致：百分比以图片自然像素尺寸为 100% 基
//! 准（BandiView 口径），滚轮以整数百分点步进而不是倍率乘法，滑块采
//! 用对数映射。 / The semantics are ported verbatim from
//! StripchatRecorder's `imageZoom.ts` so both projects feel identical on
//! the same image: percentages use the image's natural pixel size as the
//! 100% baseline (BandiView convention), the wheel steps in integer
//! percentage points rather than multiplicative factors, and the slider
//! uses a logarithmic mapping.

/// 滚轮缩放步进（百分点）。 / Mouse-wheel zoom step in percentage points.
pub const IMAGE_ZOOM_STEP_PERCENT: i32 = 5;
/// 最小缩放百分比。 / Minimum zoom percentage.
pub const IMAGE_MIN_ZOOM_PERCENT: i32 = 5;
/// 最大缩放百分比。 / Maximum zoom percentage.
pub const IMAGE_MAX_ZOOM_PERCENT: i32 = 1000;
/// 缩放滑块最小位置（对数映射域）。 / Minimum zoom-slider position
/// (logarithmic mapping domain).
pub const IMAGE_ZOOM_SLIDER_MIN_POSITION: i32 = 0;
/// 缩放滑块最大位置（对数映射域）。 / Maximum zoom-slider position
/// (logarithmic mapping domain).
pub const IMAGE_ZOOM_SLIDER_MAX_POSITION: i32 = 1000;

/// 计算图片当前相对自然像素尺寸的缩放百分比。
///
/// Calculate the current zoom percentage relative to the image's natural
/// pixel size.
///
/// 100% 表示图片按自然尺寸显示（一个图片像素对应一个屏幕像素）。适配
/// 倍率 `fit_ratio` 是未应用变换缩放前图片被缩进视口的比例；大图适
/// 配进视口时即使变换缩放为 1，显示倍率也小于 100%。 / 100% means the
/// image is shown at natural size (one image pixel per screen pixel). The
/// fit ratio `fit_ratio` is the proportion the image is shrunk into the
/// viewport before the transform scale is applied; for a large image
/// fitted into the viewport the displayed ratio is below 100% even at
/// transform scale 1.
///
/// Params：
/// - `fit_ratio`（`f64`）：适配倍率（base/natural）/ fit ratio (base/natural)
/// - `transform_scale`（`f64`）：叠加在适配结果上的变换缩放 / transform
///   scale applied on top of the fitted layout
///
/// 返回 / Returns：四舍五入后的缩放百分比 / rounded zoom percentage
pub fn zoom_percent_for(fit_ratio: f64, transform_scale: f64) -> i32 {
    if !fit_ratio.is_finite() || !transform_scale.is_finite() || fit_ratio <= 0.0 {
        return (transform_scale * 100.0).round() as i32;
    }
    (fit_ratio * transform_scale * 100.0).round() as i32
}

/// 按固定百分点计算下一次滚轮缩放百分比。
///
/// Calculate the next wheel zoom percentage using a fixed percentage-point
/// step.
///
/// 以当前界面显示的整数百分比为基准增加或减少固定百分点，而不是对内
/// 部变换做相对乘法，因此从 40% 放大一步变为 45% 而不是 44%。 / the
/// integer percentage shown in the UI is the baseline instead of applying
/// a relative multiplication to the internal transform, so zooming in once
/// from 40% produces 45%, not 44%.
///
/// Params：
/// - `current_percent`（`i32`）：当前缩放百分比 / current zoom percentage
/// - `direction`（`i32`）：缩放方向，正值放大、负值缩小 / zoom direction;
///   positive zooms in, negative zooms out
///
/// 返回 / Returns：限制在允许范围内的下一次百分比 / next percentage
/// clamped to the supported range
pub fn stepped_zoom_percent(current_percent: i32, direction: i32) -> i32 {
    let step = if direction >= 0 {
        IMAGE_ZOOM_STEP_PERCENT
    } else {
        -IMAGE_ZOOM_STEP_PERCENT
    };
    (current_percent + step).clamp(IMAGE_MIN_ZOOM_PERCENT, IMAGE_MAX_ZOOM_PERCENT)
}

/// 把绝对缩放百分比换算为作用在适配布局上的变换倍率。
///
/// Convert an absolute zoom percentage into the transform scale applied on
/// top of the viewport-fitted layout.
///
/// Params：
/// - `zoom_percent`（`i32`）：相对图片自然尺寸的缩放百分比 / zoom
///   percentage relative to the image's natural size
/// - `fit_ratio`（`f64`）：未应用变换时的适配倍率 / fit ratio before the
///   transform
///
/// 返回 / Returns：应应用的变换倍率；输入无效时为 1 / transform scale
/// to apply, or 1 for invalid input
pub fn transform_scale_for_zoom_percent(zoom_percent: i32, fit_ratio: f64) -> f64 {
    if !fit_ratio.is_finite() || fit_ratio <= 0.0 || zoom_percent <= 0 {
        return 1.0;
    }
    // 限制到小数点后 6 位，避免 0.8749999999999999 这类浮点噪声进入
    // 后续几何计算与测试断言。 / round to six decimal places so
    // floating-point noise such as 0.8749999999999999 does not leak into
    // downstream geometry or test assertions.
    (zoom_percent as f64 / 100.0 / fit_ratio * 1_000_000.0).round() / 1_000_000.0
}

/// 将缩放百分比映射为对数滑块位置。
///
/// Map a zoom percentage to a logarithmic slider position.
///
/// 缩放感知是倍率型的：10% 到 20% 与 100% 到 200% 都是"放大一倍"。
/// 对数映射避免 5%-1000% 的宽范围在线性轨道上把常用倍率挤到最左端。 /
/// zoom perception is multiplicative: 10% to 20% and 100% to 200% are both
/// one doubling. A logarithmic mapping prevents the wide 5%-1000% range
/// from squeezing commonly used ratios into the far left of a linear track.
///
/// Params：
/// - `zoom_percent`（`i32`）：相对图片自然尺寸的缩放百分比 / zoom
///   percentage relative to natural size
///
/// 返回 / Returns：限制在滑块位置域内的整数位置 / integer position
/// clamped to the slider position domain
pub fn zoom_slider_position_for(zoom_percent: i32) -> i32 {
    let clamped = zoom_percent.clamp(IMAGE_MIN_ZOOM_PERCENT, IMAGE_MAX_ZOOM_PERCENT);
    let zoom_ratio = IMAGE_MAX_ZOOM_PERCENT as f64 / IMAGE_MIN_ZOOM_PERCENT as f64;
    let logarithmic = (clamped as f64 / IMAGE_MIN_ZOOM_PERCENT as f64).ln() / zoom_ratio.ln();
    let range = (IMAGE_ZOOM_SLIDER_MAX_POSITION - IMAGE_ZOOM_SLIDER_MIN_POSITION) as f64;
    let position = IMAGE_ZOOM_SLIDER_MIN_POSITION as f64 + logarithmic * range;
    (position.round() as i32).clamp(
        IMAGE_ZOOM_SLIDER_MIN_POSITION,
        IMAGE_ZOOM_SLIDER_MAX_POSITION,
    )
}

/// 将对数滑块位置映射回整数缩放百分比。
///
/// Map a logarithmic slider position back to an integer zoom percentage.
///
/// 低倍率端一个滑块步进不足 0.5 个百分点（5% → 约 5.27%），直接四舍
/// 五入会返回原值导致方向性移动被吞掉；因此当位置确实发生方向性变化
/// 而四舍五入没有体现该方向时补偿 1 个百分点。 / one slider step at the
/// low end is smaller than 0.5 percentage points (5% → about 5.27%), so
/// plain rounding returns the original value and directional movement gets
/// swallowed; compensate by one percentage point only when the position
/// really moved in a direction the rounded result failed to represent.
///
/// Params：
/// - `position`（`i32`）：滑块位置域内的位置 / position inside the slider
///   position domain
/// - `current_zoom_percent`（`i32`）：当前百分比（方向补偿基准）/ current
///   percentage (the baseline for directional compensation)
///
/// 返回 / Returns：限制在缩放范围内并四舍五入后的百分比 / rounded
/// percentage clamped to the zoom range
pub fn zoom_percent_for_slider_position(position: i32, current_zoom_percent: i32) -> i32 {
    let clamped_position = position.clamp(
        IMAGE_ZOOM_SLIDER_MIN_POSITION,
        IMAGE_ZOOM_SLIDER_MAX_POSITION,
    );
    let range = (IMAGE_ZOOM_SLIDER_MAX_POSITION - IMAGE_ZOOM_SLIDER_MIN_POSITION) as f64;
    let normalized = (clamped_position - IMAGE_ZOOM_SLIDER_MIN_POSITION) as f64 / range;
    let zoom_ratio = IMAGE_MAX_ZOOM_PERCENT as f64 / IMAGE_MIN_ZOOM_PERCENT as f64;
    let percent = IMAGE_MIN_ZOOM_PERCENT as f64 * zoom_ratio.powf(normalized);
    let rounded = (percent.round() as i32).clamp(IMAGE_MIN_ZOOM_PERCENT, IMAGE_MAX_ZOOM_PERCENT);

    let current = current_zoom_percent.clamp(IMAGE_MIN_ZOOM_PERCENT, IMAGE_MAX_ZOOM_PERCENT);
    let current_position = zoom_slider_position_for(current);
    if clamped_position > current_position && rounded <= current {
        return (current + 1).min(IMAGE_MAX_ZOOM_PERCENT);
    }
    if clamped_position < current_position && rounded >= current {
        return (current - 1).max(IMAGE_MIN_ZOOM_PERCENT);
    }
    rounded
}

/// 解析用户在缩放倍率输入框中输入的百分比。
///
/// Parse a percentage typed into the zoom-percentage input.
///
/// 允许整数、小数以及末尾可选的 `%`；结果四舍五入为整数并限制在查看
/// 器支持范围内。越界输入按边界收敛而不是拒绝，避免输入 0 或极大数
/// 字后产生不可恢复的变换状态。 / integers, decimals and an optional
/// trailing `%` are accepted; the result is rounded to an integer and
/// clamped to the viewer's supported range. Out-of-range input is clamped
/// instead of rejected so typing 0 or a very large number cannot create an
/// unrecoverable transform state.
///
/// Params：
/// - `input`（`&str`）：用户原始输入 / raw user input
///
/// 返回 / Returns：解析并限制范围后的整数百分比；非数字输入为 `None`
/// / parsed clamped integer percentage, or `None` when the input is not
/// numeric
pub fn parse_zoom_percent_input(input: &str) -> Option<i32> {
    let trimmed = input.trim().trim_end_matches('%').trim();
    if trimmed.is_empty() {
        return None;
    }
    // 手写形状检查代替正则：可选小数点两侧至少一位数字，拒绝符号与
    // 指数记法——缩放倍率没有负数与科学计数语义。 / a hand-rolled shape
    // check replaces a regex: at least one digit on either side of an
    // optional decimal point, with signs and exponent notation rejected —
    // zoom percentages have no negative or scientific-notation semantics.
    let mut parts = trimmed.splitn(2, '.');
    let int_part = parts.next().unwrap_or("");
    let frac_part = parts.next();
    let int_valid = int_part.is_empty() || int_part.bytes().all(|b| b.is_ascii_digit());
    let frac_valid =
        frac_part.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()));
    let has_digit = trimmed.bytes().any(|b| b.is_ascii_digit());
    if !int_valid || !frac_valid || !has_digit {
        return None;
    }
    let value: f64 = trimmed.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some((value.round() as i32).clamp(IMAGE_MIN_ZOOM_PERCENT, IMAGE_MAX_ZOOM_PERCENT))
}
