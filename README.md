# quadrat

Domain-agnostic 2-axis chart and table models, Dioxus 0.7 UI components, theme presets, and composable MCP Apps view plumbing.

- **License:** Dual-licensed under `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`). Optional bundled Latin fonts under `crates/quadrat-ui/fonts/` are distributed under the SIL Open Font License 1.1.
- **MSRV:** Rust `1.97` (`edition = "2024"`).

## Crates

- `quadrat-core`: pure 2-axis data models (`ChartModel`, `Axis`, `AxisKind::{Time, Space, Concept}`, `Band`, `Mark`, `Output`, `Shape`, `Tone`, `SpaceModel`, `SpacesView`, `figures`), universal hierarchical axis folding & space narrowing (`spaces_view`, `select_spaces`), text outlines (`chart_text`, `text_of`), bar scales and exact formatted quantities (`BarScale`, `LineBar`, `Quantity`, `SignedDirection`), and temporal formatting (`RecordedInstant`, `TimeSpec`, `clock`).
- `quadrat-ui`: Dioxus 0.7 components (`Chart`, `Spaces`, `Turned`), triadic geometric axis glyphs (`Time`, `Space`, `Concept`), parameterized primitive cell outputs, theme presets (`THEME_CSS`, `MONOCHROME_THEME_CSS`, `PRINT_CSS`, `KOREAN_FONT_CSS`), optional `latin-faces` feature (`faces_css()`), and optical zoom-projection / SSR page helpers (`ZOOM_LINES_CSS`, `ZOOM_LINES_JS`, `PAGE_CSS`, `chart_page`, `chart_page_with_css` gated by default feature `ssr`).
- `quadrat-mcp`: MCP Apps (`io.modelcontextprotocol/ui`, `text/html;profile=mcp-app`) JSON-RPC 2.0 protocol/capability helpers (`supports_view_protocol`), composable CSS/JS building blocks (`VIEW_BASE_CSS`, `FALLBACK_CSS`, `POPOVER_CSS`, `POPOVER_JS`, `MCP_BRIDGE_JS`, `VIEW_SHELL_JS`, `view_styles_css()`), and view shell builder (`render_view_page`).

## Examples

- `examples/quant-board`: dark precision quant monitoring board with a pure title-only root, triadic `Space × Time × Concept` axis glyphs, calendar & region/venue axis folding, nested fold, signed PnL meters, and observation state/temporal/badge outputs plus MCP shell.
- `examples/accounting-ledger`: Korean + English monochrome print-ready accounting ledger with a pure title-only root, triadic axis glyphs, calendar & building/taxonomy axis folding, exact `KRW`/`m²` scalar quantities, monthly cashflow meters, and source diagnostics plus MCP shell.

## Targets & Features

- **SSR (default):** `ssr` feature enables `dioxus-ssr` and `chart_page*`.
- **Web / WASM:** `cargo check -p quadrat-core -p quadrat-ui -p quadrat-mcp --target wasm32-unknown-unknown --no-default-features`.
- **Bundled Latin fonts (optional):** enable `features = ["latin-faces"]` on `quadrat-ui`.

## Pinning from Consumers

Pin all three crates to the exact same 40-character commit SHA in `Cargo.toml`:

```toml
quadrat-core = { git = "https://github.com/willitude/quadrat.git", rev = "<40-char SHA>" }
quadrat-ui   = { git = "https://github.com/willitude/quadrat.git", rev = "<40-char SHA>" }
quadrat-mcp  = { git = "https://github.com/willitude/quadrat.git", rev = "<40-char SHA>" }
```
