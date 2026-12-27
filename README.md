# GPUI-CT-Kit

[简体中文](README.md) | [English](README.en.md)

[![CI](https://github.com/ChanTrail/GPUI-CT-Kit/actions/workflows/ci.yml/badge.svg)](https://github.com/ChanTrail/GPUI-CT-Kit/actions/workflows/ci.yml)

ChanTrail 的 GPUI 组件库：**[GPUI-CT](https://github.com/ChanTrail/GPUI-CT) 之上的分层组件库**，
架构对齐 [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit) 的「行为归基础层、样式归组件层」分层。

## 这是什么

一套 shadcn 风格的自绘组件集合，运行在 GPUI-CT（zed-industries/gpui 的下游修改版）之上。
它不是 gpui-kit 的复刻，而是按相同分层原则组织的独立实现：组件 API 形态（`Entity` 状态 + `RenderOnce` 呈现、
统一 `Size` 刻度、全局 `Theme`）与 gpui-kit 一致，行为内核（文本编辑引擎、弹层几何、动画）全部下沉到无样式基础层。

## 分层架构

```
┌─────────────────────────────────────────────┐
│ story    组件画廊（开发门户，cargo run）       │
├─────────────────────────────────────────────┤
│ kit      umbrella 门面：应用唯一需要的依赖     │
├─────────────────────────────────────────────┤
│ component  styled 组件层：全部视觉决策在此     │
├─────────────────────────────────────────────┤
│ base     无样式行为层：状态机与输入引擎        │
├─────────────────────────────────────────────┤
│ assets   lucide 图标集与 AssetSource          │
└─────────────────────────────────────────────┘
```

依赖方向严格向下，反向禁止。

| crate | 职责 |
|---|---|
| `gpui-ct-kit-assets` | build.rs 扫描 `icons/` 生成类型化 `IconName` 名录；`KitAssets` 实现 `AssetSource`，图标字节编译期内嵌 |
| `gpui-ct-kit-base` | 文本编辑引擎（光标/选区/IME/撤销）、弹层落位几何、spring/fade 动画、树/分割/查看器状态机、点击/拖拽原语 |
| `gpui-ct-kit-component` | 主题体系（令牌/明暗/全局对象）与全部 styled 组件 |
| `gpui-ct-kit` | 门面：分层 re-export + 常用类型扁平导出 + 一键 `init` |
| `gpui-ct-kit-story` | 组件画廊二进制，每个组件一个 story 页 |

## 组件清单

- 基础：`Button` `Checkbox` `Separator` `Progress`/`ProgressBar` `EmptyState` `Panel` `Input`
- 数值与选择：`NumberField` `Spinbox` `Stepper` `TimePicker` `Select`
- 导航与布局：`MenuBar` `Titlebar` `TreeList` `Split` + 淡入淡出助手

## 使用方式

### 依赖布局

Cargo 从 GitHub 拉取 GPUI-CT，无需另行克隆。若本仓库位于应用的同级目录 `gpui-ct-kit`，在应用 `Cargo.toml` 中使用与 Kit 相同的 Git 地址和提交（下面按桌面应用启用平台特性；WebAssembly 见下一节）：

```toml
[dependencies]
gpui = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "a0b3bfa0b2e72fa2ef9aee586e86d5354cb96823" }
gpui_platform = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "a0b3bfa0b2e72fa2ef9aee586e86d5354cb96823", features = ["font-kit", "wayland", "x11"] }
gpui-ct-kit = { path = "../gpui-ct-kit/crates/kit" }
```

### WebAssembly 消费边界

组件库本身不依赖 `gpui_platform`，`wasm32-unknown-unknown` 上可用 stable Rust 构建；CI 已验证 umbrella 的真实代码生成、cdylib 链接、wasm-bindgen 胶水与 Node 实例化。若应用把 `gpui_platform` 用于单线程浏览器或 CEF，必须关闭默认的 `multithreaded`：

```toml
[dependencies]
gpui_platform = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "<与 gpui 相同的提交>", default-features = false }
```

需要位图解码时可显式追加 `features = ["image"]`。单线程目标不要再启用 `multithreaded`；上游 atomic/shared-memory 浏览器路径仍需 nightly、`build-std`、原子 rustflags 与 COOP/COEP 跨源隔离页面，该完整画廊冒烟由 GPUI-CT 仓库承担。

### Windows 进程清单

GPUI 的 Windows 对话框实现静态导入 `TaskDialogIndirect`；该入口只由 Common Controls v6 提供。应用没有进程清单时，Windows 会加载 v5，进程甚至会在进入 `main` 前以 `0xc0000139`（`STATUS_ENTRYPOINT_NOT_FOUND`）退出。未嵌入自有清单的 Windows 应用应在同一 GPUI-CT 提交上显式启用 GPUI 的内嵌清单：

```toml
[target.'cfg(target_os = "windows")'.dependencies]
gpui_platform_windows = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "a0b3bfa0b2e72fa2ef9aee586e86d5354cb96823", default-features = false, features = ["windows-manifest"] }
```

本仓库的 story 画廊采用这种方式。已经嵌入自有清单（其中必须包含 Common Controls v6；通常也会声明 PerMonitorV2 DPI 感知）的应用不要重复启用 `windows-manifest`，避免多份清单在链接期冲突。

### 启动序列

```rust,ignore
use gpui::App;

fn main() {
    gpui_platform::application()
        // 资产源必须在 Application 构造期安装，早于任何 App 存在
        .with_assets(gpui_ct_kit::KitAssets)
        .run(|cx: &mut App| {
            // 主题先于一切组件初始化，然后聚合 init
            gpui_ct_kit::Theme::init(cx);
            gpui_ct_kit::init(cx);
            // …打开你的窗口
        });
}
```

### 组件形态

```rust,ignore
// 无状态元素：RenderOnce，直接构造
Button::new("save").label("保存").primary().on_click(...);

// 有状态组件：Entity 状态 + RenderOnce 呈现
let input = cx.new(|cx| InputState::new(window, cx).placeholder("主机"));
cx.subscribe(&input, |this, state, event, cx| {
    if let InputEvent::Change = event {
        this.host = state.read(cx).value(cx);
    }
}).detach();
// 渲染处：
Input::new(&input).w_64()
```

## 组件画廊

```sh
cargo run -p gpui-ct-kit-story
```

左侧组件名录，右侧 story 页（变体 × 尺寸 × 状态矩阵 + 事件回显）。

## 持续集成

GitHub Actions `CI` 使用 Rust 1.101.0 在五类本家桌面 runner（Windows x86_64/ARM64、Linux x86_64/ARM64、macOS ARM64）执行锁定编译、release 模式 Clippy 与测试；Ubuntu 质量门统一执行 rustfmt、`GPL-3.0-only` 许可元数据核验与警告即错误的 API 文档构建。WebAssembly job 在 `wasm32-unknown-unknown` 上对 umbrella 门面执行真实代码生成构建，并构建 `test/wasm-smoke` cdylib：使用与库精确同版本的 wasm-bindgen CLI 生成胶水，再在 Node 中实例化并调用导出，覆盖组件库的 Wasm 链接、内嵌资产与浏览器兼容单调时钟（连击、淡入淡出、输入历史）消费契约；story/gpui_platform 的浏览器多线程画廊不属于本组件库的最小承诺，Web 平台本身的 stable/nightly 编译与 Chromium 冒烟由 GPUI-CT 仓库负责。仓库根部 `rust-toolchain.toml` 与 CI 使用同一版本；`CI pass` 聚合 job 可作为分支保护的唯一必填检查。

## 设计约定

- **行为归基础层**：组件层的每个交互状态机（树展开代际、分割比例约束、缩放锚点数学）
  在 base 层都有纯逻辑对应物，单元测试不依赖 GPUI 元素树
- **主题取色唯一入口**：`cx.theme()`（`ActiveTheme` trait），组件不写死任何颜色
- **图标即类型**：`IconName` 成员即路径（`IconName::Check.path()`），字节可直取（`.svg()`），
  新增图标只需把 lucide SVG 放入 `crates/assets/icons/`
- **组件出现消失均淡入淡出**：树子树折叠、弹层开合都有保留期 + 过渡

## 许可证

GPL-3.0-only。GPUI-CT-Kit 是独立组件库，并非 zed-industries/gpui 或 GPUI-CT 的修改版；其许可独立设置，不沿用上游 Apache-2.0。见 [LICENSE](LICENSE)。
