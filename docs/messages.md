# Messages

Look up messages by the action or screen that triggered them.

[Launching](#launching) · [Resuming or setting up persistence](#resuming-or-setting-up-persistence) · [Terminal graphics and resizing](#terminal-graphics-and-resizing) · [Rendering LaTeX](#rendering-latex) · [Opening Export](#opening-export) · [Entering a save or export path](#entering-a-save-or-export-path) · [Submitting a save or export](#submitting-a-save-or-export) · [Exiting](#exiting)

Errors that stop startup print in the terminal. During a session, numbered messages appear in the RaTeQ message bar unless a row gives another location. Earlier codes are listed in the [beta ID lookup](#beta-id-lookup).

## Numbering

| Severity | Range | Meaning |
|---|---|---|
| Warning | `3xx` | Confirm or take action to continue |
| Error | `4xx` | Correct the input or meet a prerequisite |
| Error or Warning | `5xx` | An operation failed |

## Launching

These errors stop startup before the editor opens.

| Severity | Code | Message | What triggers it |
|---|---|---|---|
| Error | <a id="code-401"></a><a id="e-cli-01"></a>401 | `Run help or version on its own.` followed by a standalone command suggestion | Help or version is repeated, combined, or supplied with any other flag or argument. The hint suggests `rateq -h`, `rateq -v`, or both as separate commands. |
| Error | <a id="code-402"></a><a id="e-cli-02"></a>402 | `Unknown option: {option}` | An unrecognized option appears before the `--` separator. This includes an unknown short flag in a group. |
| Error | <a id="code-403"></a><a id="e-cli-03"></a>403 | `Only one source filename is allowed.` | The command includes a second positional filename. Arguments after `--` count as filenames, even if they begin with a dash. |
| Error | <a id="code-404"></a><a id="e-cli-04"></a>404 | `Live rendering requires double-window mode. Remove --live (-l) or --single (-s).` | Live rendering and single-window mode are requested together, including in a short-option group such as `-ls`. |
| Error | <a id="code-405"></a><a id="e-cli-05"></a>405 | `Use --resume (-r) or specify a source filename.` | The command includes both Resume and a filename. Use Resume to open the last saved source or pass a specific path. |
| Error | <a id="code-501"></a><a id="e-source-01"></a>501 | `Could not open {path}: {reason}` | A source path passed on the command line cannot be read, for example because it is a directory or access is denied. A nonexistent file opens as an empty buffer. |
| Error | <a id="code-406"></a><a id="e-source-02"></a>406 | `Source file contains a NUL byte. Use a UTF-8 text file.` or `Source file contains invalid UTF-8.` | The supplied or resumed file contains a NUL byte or fails UTF-8 decoding, respectively. UTF-8 text without NUL bytes is accepted with or without a BOM, regardless of extension. |

Help and version are checked first. Otherwise RaTeQ parses options and filenames, checks for conflicting display modes (404), then checks for Resume with a filename (405).

## Resuming or setting up persistence

| Severity | Code | Message | When it appears and what happens |
|---|---|---|---|
| Warning | <a id="code-502"></a><a id="w-persist-01"></a>502 | `Persistence is unavailable for this session: {reason}` | On an ordinary launch, RaTeQ cannot read or interpret the approved-location record. Editing, saving, and exporting remain available with persistence disabled. |
| Error | <a id="code-503"></a><a id="e-persist-02"></a>503 | `Could not locate persistence configuration: {reason}` or `Could not read persistence configuration: {reason}` | On a Resume launch, RaTeQ cannot locate, read, or interpret the approved-location record. Resume stops before looking up the last saved file. |
| Error | <a id="code-407"></a><a id="e-persist-03"></a>407 | `Enter an application-data directory.` | During setup, Enter is pressed with the custom directory field empty. Enter a directory to review the proposed locations. |
| Error | <a id="code-504"></a><a id="e-persist-04"></a>504 | `Could not set up persistence: {reason}` | During setup, RaTeQ cannot resolve the custom path, create an approved directory, or write the approval record. Setup stays open for retry. |
| Error | <a id="code-505"></a><a id="e-persist-05"></a>505 | `Could not read resume history: {reason}` | RaTeQ finds the approved location, but the data directory is missing, inaccessible, or invalid, or the history record cannot be read or interpreted. Resume stops. |
| Error | <a id="code-408"></a><a id="e-persist-06"></a>408 | `No saved source to resume.`<br>`Save a source in a regular session to establish resume history.` | The approved data directory is available but has no saved source path. This can happen right after persistence is enabled. Resume stops. |
| Error | <a id="code-506"></a><a id="e-persist-07"></a>506 | `Could not reopen {path}: {reason}` | RaTeQ finds the saved source path, but the file is missing or unreadable. Resume stops and preserves the recorded path. A readable file containing a NUL byte or invalid UTF-8 triggers 406. |

Resume opens setup when the approval record is absent. On an ordinary launch, absence simply means persistence is disabled.

## Terminal graphics and resizing

| Severity | Code | Message | When it appears and what happens |
|---|---|---|---|
| Warning | <a id="code-301"></a><a id="w-term-01"></a>301 | `Preview graphics support is unconfirmed.` followed by the reason and an issue-report template | On a startup screen before editing, graphics detection fails, returns halfblocks, or cannot confirm Kitty placeholder support and has no known alternative. Press Enter to continue. Rendering and export remain available. |
| Warning | <a id="code-302"></a><a id="w-term-02"></a>302 | `Terminal too small. Resize to continue.` | At startup or during an interaction, the terminal is below 80 columns or 24 rows. The resize screen shows the current and required sizes. Keyboard and paste input pause until both minimums are met, then the current interaction and input are restored. |

### 301 report and Preview behavior

If detection fails or returns halfblocks, Preview explains that terminal graphics are unsupported. If Kitty placeholder support is unconfirmed, RaTeQ keeps Kitty when it has no known alternative. In WezTerm, RaTeQ switches to the iTerm2-compatible protocol in that case.

Use Up/Down to scroll the startup report. The copyable template lists the RaTeQ version, OS and terminal details, detected and selected protocols, check result, and the values of `TERM`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, and `COLORTERM`. Missing details are marked unavailable. Reports can be submitted manually.

## Rendering LaTeX

When Enter starts a render or live rendering runs after a pause in editing, diagnostics appear in the bar labeled `LaTeX:`. RaTeQ shows the renderer's text there without a RaTeQ diagnostic ID. For example, an unrecognized command can produce `ParseError at position 0: Undefined control sequence: \notarealcommand`. A failed render leaves the last successful result available. Any warnings the renderer emits on success appear in the same bar.

If RaTeX reports an error while generating PNG or SVG, its text appears in the RaTeQ message bar after the export path is submitted. File entry stays open. For syntax and supported commands, consult [RaTeX's documentation](https://github.com/erweixin/RaTeX#what-it-renders).

## Opening Export

Press Ctrl+E to open the format chooser. If export can proceed, choose P for PNG or S for SVG to open the path prompt.

| Severity | Code | Message | When it appears and what happens |
|---|---|---|---|
| Error | <a id="code-409"></a><a id="e-export-01"></a>409 | `Render the source before exporting.` | Export opens before any render has succeeded, including while the first render is pending or after a failed first attempt. Format selection stays blocked until a render succeeds. |
| Warning | <a id="code-303"></a><a id="w-export-02"></a>303 | `Source changed. Export uses the last successful render.` or `Latest render failed. Export uses the last successful render.` | Export opens with a successful result from different source text, or with an earlier result while the render status is Failed. If both apply, RaTeQ reports the failed render. The warning also appears in the export path prompt when the path is valid. Submitting exports the retained result. |

Both checks apply regardless of whether the terminal can display Preview. A successful render is enough to export.

## Entering a save or export path

RaTeQ checks the path when File entry opens, even if the filename was suggested. The messages update as the path changes. A validation error hides `ENTER Complete` and blocks submission. With a valid path, Enter acknowledges the displayed warnings and submits it.

| Severity | Code | Message | What triggers it in File entry |
|---|---|---|---|
| Error | <a id="code-410"></a><a id="e-file-01"></a>410 | `Enter a filename.` | The field is empty or names a directory without a filename, including a path that ends in `/`. |
| Error | <a id="code-411"></a><a id="e-file-02"></a>411 | `Use a filename extension that matches the export format.` | The export filename lacks the exact lowercase extension for the selected format, `.png` or `.svg`. Source saves accept any extension or none. |
| Error | <a id="code-412"></a><a id="e-file-03"></a>412 | `Destination directory unavailable. Choose an existing directory.` | The parent directory is missing, is a file, or cannot be resolved. Choose an existing directory RaTeQ can resolve. |
| Warning | <a id="code-304"></a><a id="w-file-04"></a>304 | `Destination exists. Submitting will overwrite it.` | The destination already exists. Submitting attempts to overwrite it. This warning can recur on every save or export to the destination. |
| Warning | <a id="code-305"></a><a id="w-file-05"></a>305 | `Path contains a space.` | The displayed path contains a literal space. RaTeQ accepts it as part of the path and can warn each time. |
| Warning | <a id="code-306"></a><a id="w-file-06"></a>306 | `Output name or directory differs from the launch file.` | The full source save path differs from the launch file, or the export directory or filename stem differs from that file. A resumed file counts as the launch file. |
| Warning | <a id="code-307"></a><a id="w-file-07"></a>307 | `Export name or directory differs from the current source.` | The export directory or filename stem differs from the current named source and 306 does not apply. An initially unnamed source can trigger this after its first successful save. |

### When naming warnings repeat

306 compares against the file opened at launch. An unnamed session has no launch file. 307 compares against the current source, which can change after a save. Relative paths resolve from the launch directory, and the comparisons account for `.`, `..`, and directory aliases.

RaTeQ remembers the last successfully submitted destination separately for source, PNG, and SVG during the session. Repeating that destination suppresses the naming warning for its file type. A successful source save to a different path clears both export records and remembers the new source destination. Failed and canceled attempts leave the records untouched.

## Submitting a save or export

| Severity | Code | Message | When it appears and what happens |
|---|---|---|---|
| Error | <a id="code-507"></a><a id="e-file-08"></a>507 | `Could not write file: {reason}` | Writing fails after submission of a valid path, for example because of permissions or disk space. File entry stays open for retry. |
| Error | <a id="code-508"></a><a id="e-file-09"></a>508 | `File written, but the session could not record its path: {reason}` | The write succeeds, but RaTeQ cannot resolve and record the output path for the current session. File entry stays open for retry. |
| Warning | <a id="code-509"></a><a id="w-persist-08"></a>509 | `Source saved, but resume history could not be updated: {reason}` | The save succeeds with persistence enabled, but RaTeQ cannot record the path for Resume. The warning appears back in the editor. If the save was part of exiting, it prints in the terminal after the UI closes. |

## Exiting

| Severity | Code | Message | When it appears and what happens |
|---|---|---|---|
| Warning | <a id="code-308"></a><a id="w-session-01"></a>308 | `Exiting without saving will discard unsaved changes.` | An exit request arrives while the source has unsaved changes. At the Exit prompt, N discards the changes and exits, Y opens File entry and exits after a successful save, and Ctrl+X cancels exit. |
