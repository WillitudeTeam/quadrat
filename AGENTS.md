# quadrat

Domain-agnostic 2-axis chart and table models, Dioxus rendering components, theme presets, and composable MCP Apps protocol helpers shared across independent consumer apps.

## Scope

This repository holds ONLY domain-neutral UI building blocks:

- `crates/quadrat-core`: pure 2-axis dimensional data models (`ChartModel`, `Axis`, `AxisKind::{Time, Space, Concept}`, `Band`, `RealAxis`, `RealDomain`, `Place`, `Mark`, `Output`, `Shape`, `Tone`, `TextKind`, `TextBlock`, `Line`, `Naming`, `Said`, `figures`, `figures_with_kinds`, `named`, `product`, `product_of`, `said`), universal hierarchical axis folding, space narrowing, unfolded child charts/blocks & continuous real/time slicing (`SpaceModel`, `SpaceView`, `SpacesView`, `FixedModel`, `Nothing`, `UnfoldedHead`, `UnfoldedBlock`, `RealSlice`, `AxisSlice`, `spaces_view`, `spaces_view_with_slices`, `select_spaces`), deterministic text serialization (`chart_text`, `text_of`), bar scales and quantities (`BarScale`, `LineBar`, `Quantity`, `SignedDirection`), and UTC instant/duration/age formatting (`RecordedInstant`, `TimeSpec`, `SECS_PER_DAY`, `clock` formatters).
- `crates/quadrat-ui`: Dioxus 0.7 components and hooks (`Chart`, `Spaces`, `Turned`, `InteractivePeek`, `drawn_together`, `Readings`, `Touch`, `Touches`, `use_changed`, `use_readings`, `use_under_way`, `use_touches`), triadic geometric axis glyphs (`Time`, `Space`, `Concept`), parameterized primitive cell outputs, floating translucent frosted-glass unfold popovers (`.w-zoom-popover`, single `1px` source reticle, `@media print` static non-blurred fallback), stylesheets (`CHART_CSS`, `MOTION_CSS`, `quadrat_rules_css`, `quadrat_rules_css_for`), theme presets (`ThemePreset`, `ThemePreference`, `THEME_CSS`, `MONOCHROME_THEME_CSS` + `PRINT_CSS`, `KOREAN_FONT_CSS`, `DARK_TOKENS`, `LIGHT_TOKENS`, `MONOCHROME_DARK_TOKENS`, `MONOCHROME_LIGHT_TOKENS`), optional `latin-faces` feature (`faces_css`, `quadrat_css` with `Michroma`, `Saira`, `Martian Mono`), default `ssr` feature (`chart_page`, `chart_page_with_css`), and optical zoom-projection helpers (`PAGE_CSS`, `ZOOM_LINES_CSS`, `ZOOM_LINES_JS`).
- `crates/quadrat-mcp`: MCP Apps (`io.modelcontextprotocol/ui`, `text/html;profile=mcp-app`) JSON-RPC 2.0 protocol/capability helpers (`VIEW_MIME`, `VIEWS_EXTENSION`, `PROTOCOL_VERSIONS`, `APP_PROTOCOL_VERSION`, `APP_PROTOCOL_VERSIONS`, `INVALID_PARAMS`, `METHOD_NOT_FOUND`, `NO_VIEW`, `Refusal`, `supports_view_protocol`, `draws_views`, `negotiate_protocol_version`, `initialized_result`, `ok_response`, `error_response`, `tool_result`, `view_resource`, `view_read_result`, `asked_for`, `opt_str`, `opt_bool`, `string_list`), composable stylesheets/scripts (`VIEW_BASE_CSS`, `FALLBACK_CSS`, `POPOVER_CSS`, `POPOVER_JS`, `MCP_BRIDGE_JS`, `VIEW_SHELL_JS`, `view_styles_css`, `escape_html`, `escape_inline_json`, `escape_style_content`), and view page shell builder (`ViewShellConfig`, `render_view_page`).
- `examples/quant-board` and `examples/accounting-ledger`: CI-verified domain examples proving multi-domain generality without domain crate dependencies.

## Boundaries

- Zero domain crate dependencies (`willitude*`, `desk*`, `willy*`, `rustledger*`) and zero domain vocabulary in `crates/` public APIs or CSS selectors (enforced by `scripts/check-neutrality.py`, `ast-grep`, and unit tests).
- Consumers pin this repository by a full 40-character commit SHA in `Cargo.toml`. Changes here must preserve existing `--w-*` theme token parity and stylesheet invariants across both palettes.
- `quadrat-core` stays strictly pure: no filesystem/network/environment I/O, no wall-clock calls, no non-deterministic `HashMap`/`HashSet`.

## Before a commit

```bash
ast-grep test -c sgconfig.yml
ast-grep scan --error -c sgconfig.yml crates
python3 scripts/check-neutrality.py
cargo machete .
cargo deny check bans licenses sources advisories
cargo fmt --all -- --check
cargo check -p quadrat-core -p quadrat-ui -p quadrat-mcp --target wasm32-unknown-unknown --no-default-features
cargo clippy --workspace --no-default-features --all-targets -- -D warnings
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo test --workspace --no-default-features
cargo test --workspace
cargo test --workspace --all-features
cargo run -p quant-board
cargo run -p accounting-ledger
```
