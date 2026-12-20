# rateq-core

RaTeQ and RaTeQ Web share this Rust library for rendering LaTeX math fragments. It uses RaTeX to parse the source, validate the layout and build a display list. The caller chooses the output format and handles preview, file access and error display.

## Render a fragment

Each function accepts a fragment as `&str` and returns `Result<Vec<u8>, String>`. The bytes contain the encoded image. A parsing or layout error returns a diagnostic string.

```rust
let svg = rateq_core::export_svg(r"\frac{1}{2}").expect("valid math");
assert!(std::str::from_utf8(&svg).unwrap().contains("<svg"));
```

| Function | Cargo feature | Output |
|---|---|---|
| `export_svg` | Available by default | UTF-8 SVG with glyph embedding enabled |
| `png` | `png` | Transparent PNG at 1× for Preview |
| `export_png` | `png` | Transparent PNG at 2× for export |

All three use a 32 px font size, 8 px padding and black as the default foreground. The 2× scale doubles the pixel dimensions of the layout, including padding.

## Integration

- **Terminal.** The root package enables `png`. The terminal adapter in [src/render.rs](../../src/render.rs) re-exports the three functions and composites the preview onto white. The editor retains the last successful source for export.
- **Web.** The WebAssembly bridge uses the default SVG renderer. The browser can display that SVG directly and rasterize it to PNG using Canvas. This keeps the native PNG renderer out of the browser build.

The bundled math fonts supply outlines for common mathematical glyphs. Some characters can fall back to SVG `<text>` and depend on fonts installed on the viewing device. For example, the browser tests observed this with `\text{日本語}`. Check for fallback text when verifying that an asset is portable.

## Development

Edit [src/lib.rs](src/lib.rs) for rendering behavior shared by both editions. The [crate manifest](Cargo.toml) pins RaTeX versions and defines the optional PNG dependency.

Run these checks from the RaTeQ repository root. The first exercises the SVG-only configuration. The second includes the terminal editor and its PNG and SVG export tests.

```sh
cargo test --locked -p rateq-core
cargo test --locked --workspace
```

With the WebAssembly target installed, check the core independently of the browser bridge.

```sh
cargo check --locked -p rateq-core --target wasm32-unknown-unknown
```
