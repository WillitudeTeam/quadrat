# quadrat

Domain-agnostic 2-axis chart and table models, Dioxus rendering components, theme presets, and composable MCP Apps protocol helpers shared across independent consumer apps.

## Scope

This repository holds ONLY domain-neutral UI building blocks:

- `crates/quadrat-core`: pure data models (`ChartModel`, `Axis`, `Band`, `Mark`, `SpaceModel`, `SpacesView`), space narrowing (`spaces_view`, `select_spaces`), text serialization (`chart_text`, `text_of`), bar scales and quantities (`BarScale`, `LineBar`, `Quantity`, `SignedDirection`), UTC instant/age/period formatting (`clock`), and status models (`VerdictTone`, `DataCompleteness`, `Staleness`, `NoticeModel`).
- `crates/quadrat-ui`: Dioxus 0.7 components (`Chart`, `Spaces`, `Field`, `InstantField`, `HostClock`, `Verdict`, `AppFrame`, `Notice`, `CompletenessBadge`, `Callout`, `CompletenessCallout`, `StaleBanner`, `Turned`), stylesheets, theme presets (`THEME_CSS`, `MONOCHROME_THEME_CSS` + `PRINT_CSS`, `KOREAN_FONT_CSS`), optional `latin-faces` feature (`Michroma`, `Saira`, `Martian Mono`), default `ssr` feature, and optical zoom-projection helpers (`PAGE_CSS`, `ZOOM_LINES_CSS`, `ZOOM_LINES_JS`, `chart_page`).
- `crates/quadrat-mcp`: MCP Apps (`io.modelcontextprotocol/ui`) JSON-RPC 2.0 protocol helpers (`supports_view_protocol`), composable stylesheets/scripts (`VIEW_BASE_CSS`, `FALLBACK_CSS`, `POPOVER_CSS`, `POPOVER_JS`, `MCP_BRIDGE_JS`, `VIEW_SHELL_JS`), and view page shell builder (`render_view_page`).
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
