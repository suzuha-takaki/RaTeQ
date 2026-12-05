# User Guide

When saving or exporting, Enter acknowledges warnings and submits a valid path. Validation errors must be corrected before submission. Look up individual IDs in the [message catalog](docs/messages.md).

## Options

| Short | Long | |
|---|---|---|
|  | `path/to/file` | Open specified file |
| `-r` | `--resume` | Reopen the last saved source file |
| `-l` | `--live` | Live Rendering mode |
| `-s` | `--single` | Single Window (Editor/Preview) |
| `-b` | `--break` | Wrap long equations in Preview before top-level `+` signs. Equations with explicit top-level line breaks keep their layout, and remaining overflow can be scrolled. |
| `-h` | `--help` | Print CLI usage |
| `-v` | `--version` | Print RaTeQ version|

> Compatible session flags can be combined in any order. Help and version each run on their own.

## UI

RaTeQ requires a terminal of at least 80 columns by 24 rows.

| Rendering | Display | Access |
|---|---|---|
| Manual | Double window | Default |
| Live | Double window | `-l` |
| Manual | Single window | `-s` |
| Live | Single window | Unavailable |

> In Live Rendering Mode, the Preview window will render 300 ms after the last source edit.

> Press Enter to render immediately in double-window mode, including during live rendering.

> In single-window mode, Enter renders and opens Preview from the Editor. In Preview, Enter returns to the Editor.

## Open source file

### Supported Text Encodings

- UTF-8 with/without a BOM
- US-ASCII (valid UTF-8)

> RaTeQ reads raw LaTeX math fragments from UTF-8 text files without NUL bytes, regardless of the file extension.

### File Status and Behavior

| Status|  | Direct Access |
|---|---|---|
| New | Source without a path | Default |
| Specified | Source with a specified path. A missing file opens as an empty buffer and is created on save. | `path/to/file` |
| Resume | Last saved source | `-r` (Persistence Setup is required) |

> Relative save/export paths resolve from the working directory from which RaTeQ was called.

## Persistence Setup
Persistence lets Resume reopen the last source file saved through RaTeQ. An ordinary launch works without it.

A Resume request without prior approval offers default locations, a custom data directory, or the option to continue without persistence. Review the displayed locations before approving. Continuing without persistence opens an empty unnamed source for that session. After first enabling persistence, save a source during a regular session to establish resume history.

## Edit / Preview

### Keyboard

| Key || Action |
|---|---|---|
| ↑ ↓ ← → || Move cursor in the Editor window |
| Ctrl+N || Newline |
| Enter | in double window |  Render preview |
| Enter | in single window| Switch to/from Editor/Preview |
| Ctrl+F | in Editor | Open Find. Enter moves to the next literal, case-sensitive match and wraps at the end. |
| Ctrl+S | in Editor or double-window mode | Save source |
| Ctrl+E | in Preview or double-window mode | Open export. Choose P for PNG or S for SVG. |
| Ctrl+X || Exit editor |
| Ctrl+G || Open Help |

In the Editor, Tab inserts a space and pasting can insert multiple lines.

### Render Status

The render status is always displayed on the status indicator in the corner of the Preview window. 

Whenever the source changes, the status is recalculated based on the current source and retained results.

| Status | Case |
|---|---|
| Rendering | A render is in progress, with or without a retained result |
| Failed | The current source's latest render failed, with or without a retained result |
| Current | The retained result matches the current source |
| Outdated | A retained result exists and differs from the current source, which has no current render failure |
| Awaiting render | No retained result exists and the current source has no current render failure |

> RaTeQ preserves the current render until a replacement is ready. Anything displayed or exported always reflects the last successful render.


## Save source file / Export PNG/SVG

Save writes the current source. Export requires a successful render. If the source has changed since that render or the latest render failed, RaTeQ warns that export will use the retained result. Export remains available even when the terminal cannot display Preview.

### Default filename path
RaTeQ suggests default filenames based on whether the source is named.

| Source identity | Source filename | PNG filename | SVG filename |
|---|---|---|---|
| New | `{generated-stem}.txt` | `{generated-stem}.png` | `{generated-stem}.svg` |
| Specified/Resumed | Existing source basename and extension | Source stem with `.png` | Source stem with `.svg` |

> Unnamed sources default to the launch directory. Named sources use the current source directory for both save and export suggestions.

### Editing filename path
Users can edit the path at any time.
- Accept relative paths from the launch directory and absolute paths.
- Paths ending in `/` represent directories.
- Tab completes a unique matching filename or directory name.
- With several matches, Tab extends the input to their longest common prefix.
- Press Tab again without changing the input to display matching names below the field.
- Use Up/Down to scroll the matches and Ctrl+U to clear the path.
- Press Enter to acknowledge any warnings and submit the path, or Ctrl+X to cancel.

> RaTeQ tracks the last successfully saved, acknowledged destination separately for source, PNG, and SVG in each session. Repeating that destination suppresses its naming warning until a source save changes the current source path.

## Exit

Ctrl+X exits immediately when the source has no unsaved changes. If prompted, choose Y to save and exit, N to discard changes and exit, or Ctrl+X to return. Canceling a save started from the Exit prompt returns to that prompt.
