# quadrat

Domain-agnostic 2-axis chart and table models, Dioxus 0.7 UI components, theme presets, and composable MCP Apps view plumbing.

- **License:** Dual-licensed under `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`). Optional bundled Latin fonts under `crates/quadrat-ui/fonts/` are distributed under the SIL Open Font License 1.1.
- **MSRV:** Rust `1.97` (`edition = "2024"`).

## Crates

- `quadrat-core`: pure 2-axis dimensional data models (`ChartModel`, `Axis`, `AxisKind::{Time, Space, Concept}`, `Band`, `RealAxis`, `RealDomain`, `Place`, `Mark`, `Output`, `Shape`, `Tone`, `TextKind`, `TextBlock`, `Line`, `Naming`, `Said`, `figures`, `figures_with_kinds`, `named`, `product`, `product_of`, `said`), universal hierarchical axis folding, space narrowing, unfolded child charts/blocks & continuous real/time slicing (`SpaceModel`, `SpaceView`, `SpacesView`, `FixedModel`, `Nothing`, `UnfoldedHead`, `UnfoldedBlock`, `RealSlice`, `AxisSlice`, `spaces_view`, `spaces_view_with_slices`, `select_spaces`), deterministic text outlines (`chart_text`, `text_of`), bar scales and exact formatted quantities (`BarScale`, `LineBar`, `Quantity`, `SignedDirection`), and UTC temporal formatting (`RecordedInstant`, `TimeSpec`, `SECS_PER_DAY`, `format_age`, `format_duration_ms`, `format_epoch_ms_iso8601`, `format_epoch_ms_tick`, `format_iso8601_utc`, `format_nanos_utc`, `parse_iso8601_utc_secs`).
- `quadrat-ui`: Dioxus 0.7 components and hooks (`Chart`, `Spaces`, `Turned`, `InteractivePeek`, `drawn_together`, `Readings`, `Touch`, `Touches`, `use_changed`, `use_readings`, `use_under_way`, `use_touches`), triadic geometric axis glyphs (`Time`, `Space`, `Concept`), parameterized primitive cell outputs, floating translucent frosted-glass unfold popovers (`.w-zoom-popover`, single `1px` source reticle, `@media print` static non-blurred fallback), stylesheets (`CHART_CSS`, `MOTION_CSS`, `quadrat_rules_css`, `quadrat_rules_css_for`), theme presets (`ThemePreset`, `ThemePreference`, `THEME_CSS`, `MONOCHROME_THEME_CSS`, `PRINT_CSS`, `KOREAN_FONT_CSS`, `DARK_TOKENS`, `LIGHT_TOKENS`, `MONOCHROME_DARK_TOKENS`, `MONOCHROME_LIGHT_TOKENS`), optional `latin-faces` feature (`faces_css`, `quadrat_css`), and optical zoom-projection / SSR page helpers (`PAGE_CSS`, `ZOOM_LINES_CSS`, `ZOOM_LINES_JS`, plus `chart_page` and `chart_page_with_css` gated by default feature `ssr`).
- `quadrat-mcp`: MCP Apps (`io.modelcontextprotocol/ui`, `text/html;profile=mcp-app`) JSON-RPC 2.0 protocol/capability helpers (`VIEW_MIME`, `VIEWS_EXTENSION`, `PROTOCOL_VERSIONS`, `APP_PROTOCOL_VERSION`, `APP_PROTOCOL_VERSIONS`, `INVALID_PARAMS`, `METHOD_NOT_FOUND`, `NO_VIEW`, `Refusal`, `supports_view_protocol`, `draws_views`, `negotiate_protocol_version`, `initialized_result`, `ok_response`, `error_response`, `tool_result`, `view_resource`, `view_read_result`, `asked_for`, `opt_str`, `opt_bool`, `string_list`), composable CSS/JS building blocks (`VIEW_BASE_CSS`, `FALLBACK_CSS`, `POPOVER_CSS`, `POPOVER_JS`, `MCP_BRIDGE_JS`, `VIEW_SHELL_JS`, `view_styles_css`, `escape_html`, `escape_inline_json`, `escape_style_content`), and view shell builder (`ViewShellConfig`, `render_view_page`).

## Examples

- `examples/quant-board`: dark precision quant monitoring board with a pure title-only root, triadic `Space × Time × Concept` axis glyphs, calendar & region/venue axis folding, canonical cell fold outputs unfolding child charts (`Gate × Check`) and multiline prose/code blocks (`Execution Review`, `Fill Snapshot [json]`) into floating frosted-glass `.w-zoom-popover` cards with optical zoom-projection rays, continuous UTC time-axis slicing (`RealDomain` + `RealSlice`), signed PnL meters, and observation state/temporal/badge outputs plus MCP shell.
- `examples/accounting-ledger`: Korean + English monochrome print-ready accounting ledger with a pure title-only root, triadic axis glyphs, calendar & building/taxonomy axis folding, exact `KRW`/`m²` scalar quantities, floating monochrome frosted-glass prose/code unfold popovers (`갱신 검토 메모`, `Beancount 분개`), monthly cashflow meters, and source diagnostics plus MCP shell.

## Targets & Features

- **SSR (default):** `ssr` feature enables `dioxus-ssr`, `chart_page`, and `chart_page_with_css`.
- **Web / WASM:** disable default `ssr` feature (`default-features = false` on `quadrat-ui`); verified via `cargo check -p quadrat-core -p quadrat-ui -p quadrat-mcp --target wasm32-unknown-unknown --no-default-features`.
- **Bundled Latin fonts (optional):** enable `features = ["latin-faces"]` on `quadrat-ui` (`faces_css`, `quadrat_css`).

## Pinning from Consumers

Pin all three crates to the exact same 40-character commit SHA in `Cargo.toml` (adding `default-features = false` on `quadrat-ui` for WASM/web builds without `dioxus-ssr`):

```toml
quadrat-core = { git = "https://github.com/willitude/quadrat.git", rev = "<40-char SHA>" }
quadrat-ui   = { git = "https://github.com/willitude/quadrat.git", rev = "<40-char SHA>" }
quadrat-mcp  = { git = "https://github.com/willitude/quadrat.git", rev = "<40-char SHA>" }
```
