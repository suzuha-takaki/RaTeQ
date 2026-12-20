# RaTeQ

RaTeQ is a terminal editor for LaTeX math fragments on macOS/Linux, with a live & manual preview.

Users can export source file as well as rendered output in PNG/SVG formats.
> **Status:** Active development.
> **[v1.2.0](https://github.com/suzuha-takaki/RaTeQ/tree/v1.2.0)** is now available. See [Releases](https://github.com/suzuha-takaki/RaTeQ/releases) for more detail.

### Double-window mode

![Maxwell’s equations in double-window mode with the export chooser open](assets/screenshots/maxwell.png)

### Single-window mode
Press **Tab** to render the formula and open Preview. Press **Tab** again to return to the Editor.

| Editor (`--wrap` enabled) | Preview |
|---|---|
| [![Long LaTeX lines wrap inside the Editor](assets/screenshots/standard_model_lagrangian_editor_wrap.png)](assets/screenshots/standard_model_lagrangian_editor_wrap.png)  | ![The rendered Standard Model Lagrangian fills the single-window Preview](assets/screenshots/standard_model_lagrangian_preview.png) |

## Quick Start

Download the prebuilt archive for the target platform from [Releases](https://github.com/suzuha-takaki/RaTeQ/releases).

- **macOS (Apple Silicon)**
- **Linux (ARM64)**
- **Linux (x86_64)**

Extract the archive and run the binary:

```bash
./rateq
```

Press **Enter** to insert a newline and **Tab** to render. Press **Ctrl+G** for contextual Help and **Ctrl+X** to return.

> RaTeQ has different settings for different workflows.
See the [User Guide](GUIDE.md) for more specifics.

## Environment

### Preview may not display correctly

Displaying images in Preview requires a terminal that supports the graphics protocol and capabilities selected by ratatui-image. RaTeQ checks for these at launch.
If it cannot confirm support and has no known compatible alternative, it shows a warning with a copyable issue-report template. Press **Enter** to continue.

Rendering and PNG/SVG export remain available even when the terminal cannot display Preview. In the current source build, the Preview window explains when image display is unavailable.

## Development

See the [developer guide](docs/README.md) for build and test instructions and [rateq-core](crates/rateq-core/README.md) for the rendering library shared with RaTeQ Web.

## Acknowledgements

I'd like to thank the maintainers and contributors of:

- [RaTeX](https://github.com/erweixin/RaTeX) for math rendering.
- [Ratatui](https://github.com/ratatui/ratatui) for the terminal interface.
- [ratatui-image](https://github.com/ratatui/ratatui-image) for displaying the preview.

Thanks also to the authors and contributors of the other open-source libraries RaTeQ depends on.

## License

RaTeQ is licensed under the [MIT License](LICENSE). Third-party libraries and assets, including bundled fonts, are subject to their own licenses.

## Feedback & Contributing

Bug reports, ideas, and feedback are welcome via GitHub issues and releases.

Build, test, and contribution details are in the [developer guide](docs/README.md).
