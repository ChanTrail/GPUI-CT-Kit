# GPUI-CT-Kit

[简体中文](README.md) | [English](README.en.md)

[![CI](https://github.com/ChanTrail/GPUI-CT-Kit/actions/workflows/ci.yml/badge.svg)](https://github.com/ChanTrail/GPUI-CT-Kit/actions/workflows/ci.yml)

ChanTrail's GPUI component library: **a layered component library on top of
[GPUI-CT](https://github.com/ChanTrail/GPUI-CT)**, architected after
[longbridge/gpui-kit](https://github.com/longbridge/gpui-kit)'s principle —
*behavior belongs to the foundation, style belongs to the components*.

## What this is

A shadcn-style self-drawn component collection running on GPUI-CT (a downstream
modification of zed-industries/gpui). It is not a gpui-kit replica but an
independent implementation organized by the same layering principle: the
component API shapes (`Entity` state + `RenderOnce` presentation, the universal
`Size` scale, the global `Theme`) match gpui-kit, while the behavior kernels
(text-editing engine, popover geometry, animation) all sink into the unstyled
base layer.

## Layered architecture

```
┌─────────────────────────────────────────────┐
│ story    component gallery (cargo run)       │
├─────────────────────────────────────────────┤
│ kit      umbrella facade: the only dep apps  │
│          need                                │
├─────────────────────────────────────────────┤
│ component  styled layer: every visual        │
│            decision lives here               │
├─────────────────────────────────────────────┤
│ base     unstyled behavior: state machines   │
│          and the input engine                │
├─────────────────────────────────────────────┤
│ assets   lucide icon set and AssetSource     │
└─────────────────────────────────────────────┘
```

The dependency direction is strictly downward; upward references are forbidden.

| crate | responsibility |
|---|---|
| `gpui-ct-kit-assets` | build.rs scans `icons/` to generate the typed `IconName` registry; `KitAssets` implements `AssetSource` with compile-time embedded icon bytes |
| `gpui-ct-kit-base` | text-editing engine (caret/selection/IME/undo), popover placement geometry, spring/fade animation, tree/split/viewer state machines, click/drag primitives |
| `gpui-ct-kit-component` | the theme system (tokens/light-dark/global object) and every styled component |
| `gpui-ct-kit` | facade: layered re-exports + flat exports of common types + one-call `init` |
| `gpui-ct-kit-story` | the component gallery binary — one story page per component |

## Component inventory

- Basics: `Button` `Checkbox` `Separator` `Progress`/`ProgressBar` `EmptyState` `Panel` `Input`
- Numeric & selection: `NumberField` `Spinbox` `Stepper` `TimePicker` `Select`
- Navigation & layout: `MenuBar` `Titlebar` `TreeList` `Split` + fade helpers

## Usage

### Dependency layout

Cargo fetches GPUI-CT from GitHub; no separate clone is needed. If this repository
is checked out next to your app as `gpui-ct-kit`, use the same Git URL and revision
as Kit in your application's `Cargo.toml` (the platform features below are for
desktop applications; see the next section for WebAssembly):

```toml
[dependencies]
gpui = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "a0b3bfa0b2e72fa2ef9aee586e86d5354cb96823" }
gpui_platform = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "a0b3bfa0b2e72fa2ef9aee586e86d5354cb96823", features = ["font-kit", "wayland", "x11"] }
gpui-ct-kit = { path = "../gpui-ct-kit/crates/kit" }
```

### WebAssembly consumption boundary

The component library itself does not depend on `gpui_platform` and builds for
`wasm32-unknown-unknown` on stable Rust; CI verifies real umbrella codegen,
cdylib linking, wasm-bindgen glue and Node instantiation. If an application
uses `gpui_platform` for a single-threaded browser or CEF target, it must
disable the default `multithreaded` feature:

```toml
[dependencies]
gpui_platform = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "<same revision as gpui>", default-features = false }
```

Add `features = ["image"]` explicitly when bitmap decoding is needed. Do not
enable `multithreaded` for a single-threaded target; the upstream
atomic/shared-memory browser path still requires nightly, `build-std`, atomic
rustflags and a COOP/COEP cross-origin-isolated page, and that full gallery
smoke belongs to the GPUI-CT repository.

### Windows process manifest

GPUI's Windows dialog implementation statically imports `TaskDialogIndirect`,
an entry point provided only by Common Controls v6. Without a process manifest,
Windows loads v5 instead, and the process can exit before entering `main` with
`0xc0000139` (`STATUS_ENTRYPOINT_NOT_FOUND`). Windows applications that do not
embed their own manifest should explicitly enable GPUI's embedded manifest at
the same GPUI-CT revision:

```toml
[target.'cfg(target_os = "windows")'.dependencies]
gpui_platform_windows = { git = "https://github.com/ChanTrail/GPUI-CT.git", rev = "a0b3bfa0b2e72fa2ef9aee586e86d5354cb96823", default-features = false, features = ["windows-manifest"] }
```

The story gallery in this repository uses that arrangement. Applications that
already embed their own manifest (which must include Common Controls v6 and
usually declares PerMonitorV2 DPI awareness) should not enable
`windows-manifest` as well, because multiple manifests can conflict at link
time.

### Startup sequence

```rust,ignore
use gpui::App;

fn main() {
    gpui_platform::application()
        // The asset source must be installed while the Application is
        // constructed — before any App exists.
        .with_assets(gpui_ct_kit::KitAssets)
        .run(|cx: &mut App| {
            // Theme initializes before any component, then the aggregated init.
            gpui_ct_kit::Theme::init(cx);
            gpui_ct_kit::init(cx);
            // …open your window
        });
}
```

### Component shapes

```rust,ignore
// Stateless element: RenderOnce, constructed in place
Button::new("save").label("Save").primary().on_click(...);

// Stateful component: Entity state + RenderOnce presentation
let input = cx.new(|cx| InputState::new(window, cx).placeholder("host"));
cx.subscribe(&input, |this, state, event, cx| {
    if let InputEvent::Change = event {
        this.host = state.read(cx).value(cx);
    }
}).detach();
// at the render site:
Input::new(&input).w_64()
```

## Component gallery

```sh
cargo run -p gpui-ct-kit-story
```

Component index on the left, story pages on the right (variant × size × state
matrices plus event echo).

## Continuous integration

GitHub Actions `CI` uses Rust 1.101.0 to run locked compilation, release-mode Clippy and tests on five native desktop runners (Windows x86_64/ARM64, Linux x86_64/ARM64 and macOS ARM64). The Ubuntu quality gate runs rustfmt, verifies the `GPL-3.0-only` license metadata and builds API documentation with warnings fatal. The WebAssembly job performs a real codegen build of the umbrella facade for `wasm32-unknown-unknown` and builds the `test/wasm-smoke` cdylib: it generates glue with a wasm-bindgen CLI exactly matching the library version, then instantiates and calls the exports in Node, covering the component library's Wasm link, embedded-asset and browser-compatible monotonic-clock consumption contract (click runs, fades and input history). The story/gpui_platform browser-multithreading gallery is not part of this component library's minimum promise; stable/nightly compilation and Chromium smoke coverage of the Web platform itself belong to the GPUI-CT repository. The repository-root `rust-toolchain.toml` pins the same version as CI; the aggregate `CI pass` job can be the single required branch-protection check.

## Design conventions

- **Behavior belongs to the foundation**: every interactive state machine in the
  component layer (tree-expansion generations, split-ratio constraints, zoom-anchor
  math) has a pure-logic counterpart in base, unit-testable without the GPUI element tree
- **Single color access point**: `cx.theme()` (the `ActiveTheme` trait) — components
  never hardcode colors
- **Icons as types**: `IconName` members double as paths (`IconName::Check.path()`)
  with bytes directly available (`.svg()`); adding an icon means dropping a lucide
  SVG into `crates/assets/icons/`
- **Components fade in and out**: tree-subtree collapsing and popover open/close all
  have retention periods plus transitions

## License

GPL-3.0-only. GPUI-CT-Kit is an independent component library, not a modification of zed-industries/gpui or GPUI-CT; its license is set independently rather than inherited from upstream Apache-2.0. See [LICENSE](LICENSE).
