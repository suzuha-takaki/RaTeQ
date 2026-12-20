# RaTeQ developer guide

RaTeQ is a Rust terminal editor for LaTeX math fragments on macOS and Linux. Ratatui provides the UI, RaTeX renders math, and ratatui-image displays Preview. The 1.0 target uses an English UI and ships under the MIT license. [License](../LICENSE)

Use the [User Guide](../GUIDE.md) for public commands and workflows, and the [message catalog](messages.md) for diagnostic IDs, wording, and triggers.

## Build and test

Run from the repository root with Rust and Cargo installed.

```sh
cargo run --locked -- equation.txt
cargo test --locked --workspace
cargo build --release --locked
```

`cargo test --locked --workspace` includes the Preview smoke test on macOS and Linux. It runs the Cargo-built binary in a pseudo-terminal without graphics and checks the startup warning, Preview status, PNG/SVG export, and clean exit in both window modes. [Smoke test](../tests/preview_smoke.rs)

To run the same check against an extracted release binary from the current source, pass its path through `RATEQ_SMOKE_BINARY`.

```sh
RATEQ_SMOKE_BINARY=/path/to/rateq cargo test --locked --test preview_smoke
```

## Where to make changes

| Area | Entry points |
|---|---|
| CLI flags, startup order, and source loading | [cli.rs](../src/cli.rs), [main.rs](../src/main.rs) |
| Editor actions, dialogs, Help, and render jobs | [ui.rs](../src/ui.rs) |
| Paths, naming, completion, and validation | [files.rs](../src/files.rs), [names.toml](../assets/names.toml) |
| Shared math layout and SVG/PNG rendering | [rateq-core](../crates/rateq-core/README.md), [lib.rs](../crates/rateq-core/src/lib.rs) |
| Terminal preview background and renderer re-exports | [render.rs](../src/render.rs) |
| Terminal graphics detection and 301 | [graphics.rs](../src/graphics.rs) |
| Persistence approval, storage, and resume tests | [setup.rs](../src/setup.rs), [persistence.rs](../src/persistence.rs), [persistence_cli.rs](../tests/persistence_cli.rs) |

## Diagnostic codes

The first digit identifies the outcome. Assign each new code within the matching range and keep existing numbers stable when wording or catalog order changes. Leave `1xx` available for information and `2xx` for successful outcomes. [Active ranges](messages.md#numbering)

Display severity alongside the code, as in `Error 409` or `Warning 509`. When the main operation succeeds, report a failed secondary operation as a warning if the result remains usable.

## Session and file identity

| Value | Role |
|---|---|
| Launch directory | Resolves relative paths throughout the session. |
| Launch file | Fixed baseline for naming warnings, including after Resume and after saving under a new name. |
| Current source path | Updates after a successful source save and drives subsequent save and export suggestions. |

- A nonexistent positional path opens an empty buffer with that path. Saving to the path creates the file. A missing file in resume history produces a startup error. [306](messages.md#code-306) · [307](messages.md#code-307) · [506](messages.md#code-506)
- An unnamed source gets one shared stem for source and export suggestions. Choose one word from each of `first` and `second` and join them with a hyphen. Use `equation` if either list is empty. The word lists are embedded, so rebuild after editing them. [names.toml](../assets/names.toml)

## Rendering and export

- **Keep the last successful result.** Preserve its source snapshot and Preview while a new render is pending or has failed. Editing cancels the in-flight source render and clears its diagnostics. In live mode, the typing delay starts again.
- **Export from the retained source.** Save writes the current editor text. PNG/SVG export renders the retained snapshot with its original layout, including when the terminal cannot display Preview. [303](messages.md#code-303) · [409](messages.md#code-409)
- **Preserve output appearance.** Preview has a white background and uses half the PNG export scale in each dimension. PNG export is transparent. SVG embeds outlines for supported math glyphs. Fallback text may require installed fonts.
- **Keep diagnostics with the render that produced them.** Show renderer diagnostics, including warnings emitted on success, in the LaTeX message bar. A successful result with warnings is `Current` while it matches the source. Numbered application diagnostics follow the [message catalog](messages.md).

## Terminal graphics

| Detection result | Preview behavior |
|---|---|
| Graphics probe fails or returns halfblocks | Show 301 at startup. Preview explains that terminal graphics are unsupported. Rendering and PNG/SVG export remain available. |
| Kitty is selected and the Unicode placeholder probe is inconclusive in WezTerm | Use the iTerm2-compatible protocol. |
| Kitty is selected and the placeholder probe is inconclusive with no known alternative | Show 301 and keep Kitty selected. |

Displaying images requires the graphics protocol and capabilities that ratatui-image selects. The startup report includes the detected and selected protocols and the result of the check. [301](messages.md#code-301)

## Persistence and resume

1. **Ask only on Resume.** Ordinary startup can discover an existing approval. Creating application data requires approval, and standalone help and version bypass persistence. Source saves and exports work with persistence disabled.
2. **Show every location before approval.** Include the data directory, history file, and approval record. If the details overflow, require scrolling through them before accepting approval.
3. **Keep the choice and history separate.** Cancel writes nothing. Continuing without persistence starts an unnamed session with the remaining session flags and stores no preference. Approved locations are used on future launches.
4. **Write history after saving source.** Atomically replace metadata using absolute paths. A failed history update leaves the source save intact. A failed Resume preserves the saved path for diagnosis. [509](messages.md#code-509) · [506](messages.md#code-506) · [505](messages.md#code-505)

| Record | Contents and location |
|---|---|
| `approved-location` | The absolute approved data directory. The record stays in the platform configuration directory even for custom data locations. |
| `last-source` | The absolute path of the last successfully saved source. The record lives in the approved data directory. |

| Platform | Default data directory | Configuration directory |
|---|---|---|
| macOS | `$HOME/Library/Application Support/RaTeQ` | Same directory |
| Linux | `$XDG_DATA_HOME/rateq` or `$HOME/.local/share/rateq` | `$XDG_CONFIG_HOME/rateq` or `$HOME/.config/rateq` |

Use absolute paths from the environment. The Linux fallback applies when the corresponding XDG path is unset or relative.

## Interaction invariants

- **Help returns to its caller.** Restore the interaction, focus, and pending input. Ctrl+F from single-window Preview switches to the Editor and opens Find. Keep this fallback out of public Help and the Navigation bar.
- **Resize preserves the session.** Below 80 columns or 24 rows, keep the current interaction and input intact. At or above the minimum, reserve space for the path, navigation, and diagnostics even when warnings or completion candidates take several lines. [302](messages.md#code-302)
- **Preserve the exit flow.** A failed save keeps File entry open for retry. Canceling returns to the Exit prompt. Saving successfully closes the session in either display mode. [507](messages.md#code-507) · [508](messages.md#code-508) · [308](messages.md#code-308)

## Release procedure

1. Set the version in `Cargo.toml` and use a matching `v` tag. Use prerelease labels such as `-beta.1` and `-rc.1` for validation. Before 1.0, minor releases may include intentional compatibility changes. From 1.0, incompatible changes to public CLI, file interpretation, or documented interactions require a major release. Use minor releases for compatible additions and patches for compatible fixes.
2. Build a `.tar.gz` archive for each macOS or Linux target being released. Include the executable and license notices. Bundle the RaTeX fonts and assets needed for standalone PNG/SVG output.
3. Smoke-test the exact archives for startup, rendering, saving, Resume, PNG/SVG export, and Help. Record the build, OS and CPU architecture, terminal version, graphics protocol, features checked, and observed limitations.

## Product scope

The editor takes LaTeX math fragments. Full LaTeX document compilation is outside scope.

Deferred beyond v1:

- Undo/redo, with Ctrl+Z and Ctrl+Y reserved and undo grouping still open.
- Syntax highlighting, Markdown `$$` block handling, and highlighting Find matches in Preview.
- Shell redirection of interactive sessions.
- Configurable themes and key bindings, plugins, a package manager, in-app settings, and additional UI languages.
- General capability checks for terminal-dependent features beyond Preview graphics. A warning could name the unavailable feature, explain the missing capability, and invite contributions. Contextual Help could explain shortcuts hidden due to unavailable features.
