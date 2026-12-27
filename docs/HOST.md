# Native form host and versioned host interface — dev.11

The experimental Linux form host uses Qt Quick **6.12.0** (exact CMake version), Qt Quick Controls Basic, and the existing Rust core. It is a native executable, not an embedded web browser. It displays a single explicitly selected gmd:form in a trusted local .gmd file; it is not yet a complete graphical document viewer/editor. It does not open signed/encrypted packages or establish signer trust. No file chooser, persistence, account, submission, telemetry, or cross-form state. Existing HTML output remains inert. No changes to the source bytes or document format.

## Build and run (development only)

```sh
cargo +1.99.1 build --locked --release
cmake -S native -B /absolute/private/build -DCMAKE_PREFIX_PATH=/absolute/Qt/6.12.0/gcc_64 -DCMAKE_BUILD_TYPE=Release
cmake --build /absolute/private/build --parallel 4
/absolute/private/build/goreemark-form-host /absolute/path/to/goreemark /absolute/path/to/document.gmd 1
```

The engine and document paths must be explicit, absolute and trusted. One-based form index in source order. Native app uses a dedicated QProcess with separate stdout/stderr, reduced environment and no shell; only compiled QML is loaded. The process is terminated on app destruction or failure. No credential or document state is passed through command arguments other than the source path and form index. Use synthetic or approved local files. Trusted-directory and OS sandbox limitations of the CLI remain; no hostile executable or path-race protection. No production installation or redistribution.

## Host protocol v1

`goreemark form-host FILE FORM` opens and parses the source once; stdin/stdout is newline-delimited UTF-8 JSON, one complete response per request, plus an initial response. Initial response includes version=1, ok, error (null or reason), schema (title and fields), values map and outputs list. Fields expose name, label and constraints with kind, numeric bounds/step, text byte limit or option strings as applicable. Values and output records contain type (integer, boolean, text) and value (string), preserving exact i64 values through JavaScript/Qt. Each later response includes version, ok, error, current values and outputs. No schema change during a session. The consumer owns presentation and must display text as literal data.

Requests are JSON objects with exactly these fields:
- {"op":"set","name":"quantity","value":"6"} — validated typed input and atomic recomputation.
- {"op":"show"} — current snapshot.
- {"op":"reset"} — restore defaults.
- {"op":"quit"} — close without a response.

Request line including LF max 4096 bytes; response including LF max 128 KiB. Oversized or incomplete request terminates the CLI. Invalid JSON, unexpected request shapes or failed updates return an error and previous snapshot; EOF terminates. No network or filesystem operations after the initial document read, arbitrary scripts, host callbacks, or persistence. JSON object duplicate keys follow serde_json Value parser behavior (last value wins), not canonical signed JSON. No concurrency or request IDs; one request in flight. The Qt controller checks response version and basic shape, times out after five seconds, disables input during pending updates, clears UI state on fatal engine error, and discards engine stderr. The executable is a trusted host dependency, not a sandbox for malicious programs.

The native view exposes SpinBox, Slider, CheckBox, ComboBox and TextField, updates on user commit (slider release or keyboard movement, text editing finish), and displays results, status and reset. Labels, titles, selection options and results are plain text; native controls have Accessible.name. It uses selected GC UI foundation values, light and dark canvas and a lagoon accent, the light values from pinned public GC UI token ref 31513cd3f. This is a development-level partial design alignment, not a complete GC UI component/visual/accessibility qualification. Full viewer navigation, file import, print, rich content, zoom/RTL, screen-reader/manual device and OS acceptance are outstanding.

## Verification

```sh
python3 tools/check_host.py target/release/goreemark
GMD_ENGINE=/absolute/path/to/goreemark GMD_DOCUMENT=/absolute/path/to/examples/reactive-budget.gmd QT_QUICK_BACKEND=software xvfb-run -a /absolute/private/build/goreemark-form-host-tests -input native/tests/tst_form.qml -o -,txt
```

The local Qt test uses the exact compiled engine, simulates keyboard/mouse on all five controls, checks rollback/reset, native accessible names and 320px widths. Optional GMD_EVIDENCE points to an existing private directory for screenshot captures. Verified 320x1000 and 760x1000 synthetic captures, inspected visually; no screen-reader certification. Core hosted CI runs independent JSON protocol check, not native Qt tests. Existing local Qt 6.12.0 SDK was used without installing or redistributing it; optional QtTaskTree private QML asset-downloader CMake warning did not prevent build/runtime. Full Qt SDK provenance, license notices, advisories and distribution qualification remain open. Qt Quick and Controls are external Qt components; comply with the applicable Qt license before distribution. No custom crypto. serde_json 1.0.157 pinned (MIT OR Apache-2.0); new lock entries itoa 1.0.19 (MIT OR Apache-2.0) and zmij 1.0.23 (MIT). Exact OSV query 197 registry versions: existing one informational unmaintained basic-toml advisory remains, no new matches.

## Native structured viewer (dev.12)
Bounded source-order typed presentation, plain source and verified GMDX with explicit signed mode, normalized embedded PNG, native visual components and independent form navigation. See VIEWER.md for scope, trust, protocol and test limitations. Rich inline rendering, encrypted graphical opening and full viewer/editor qualification remain open.

## Native viewer fidelity and encrypted opening (dev.13)
Typed inline runs support bold, italic, strike-through and inline code, with escaped fixed native markup. Explicit encrypted and signed-encrypted native opening reuse bounded age and SSHSIG admission; no plaintext file created by the viewer, no unsigned fallback in authenticated mode. See docs/VIEWER.md. Full editor, broader fidelity, platform key lifecycle, MIPS and release qualification remain open.

## Icon and start screen (dev.42)

The viewer and the editor show the approved GoreeMark icon, Living Page. The file is `integration/freedesktop/com.goreecloud.goreemark.svg`, the same bytes as `products/goreemark/app-icon.svg` in the public brand-assets repository. `tools/check_native_start.py` holds its SHA-256. Do not redraw or recolor it here; a change needs the founder's approval in brand-assets.

Started without arguments, each program shows a start screen with an Open button (Enter, Space or Ctrl+O). Started with one document, it opens that document:

```sh
goreemark-form-host [DOCUMENT]
goreemark-editor [DOCUMENT]
```

- The engine must be the file named `goreemark` in the same directory as the program. PATH is never searched. A missing engine is reported on the start screen.
- The editor also starts a new document here. See [EDITOR.md](EDITOR.md#new-documents-dev43).
- The viewer opens `.gmd` and `.gmdx`, without checking who made them. The editor opens `.gmd`. Encrypted and signed files still need the explicit commands in [VIEWER.md](VIEWER.md).
- A link, folder, remote address, other file type or refused document gives a message with the file name. Another file can then be chosen.
- One window holds one document. To open another, start the program again.

Install into a chosen directory after building. The engine must be named, or the install stops:

```sh
cmake -S native -B BUILD -DCMAKE_PREFIX_PATH=/absolute/Qt/6.12.0/gcc_64 -DCMAKE_BUILD_TYPE=Release -DGOREEMARK_ENGINE=/absolute/target/release/goreemark
cmake --build BUILD
cmake --install BUILD --prefix /absolute/private/prefix
```

The installed programs do not include Qt; the Qt 6.12.0 libraries must be found another way, so this is not a package for other computers. The menu entries name no file types, because taking over file types is a separate gate in [FORMAT-DISCOVERY.md](FORMAT-DISCOVERY.md). Both programs follow a dark desktop.

Check it with:

```sh
python3 tools/check_native_start.py ENGINE BUILD
```

### With its own Qt (dev.48)

Add `-DGOREEMARK_WITH_QT=ON` when configuring, and the installation also carries the parts of Qt that both programs need, about 120 MB. They then start without a Qt SDK, on X11 and on Wayland. Debugging, network, embedded-screen and test parts of Qt are left out.

This is a folder for one's own computers, for trying the programs on a real desktop. It is not yet a package for others: it has no signature and no updates, it needs the usual libraries of a current desktop, and giving Qt to others brings duties that are not settled. See [THIRD-PARTY.md](THIRD-PARTY.md).

```sh
cmake -S native -B BUILD -DCMAKE_PREFIX_PATH=/absolute/Qt/6.12.0/gcc_64 -DCMAKE_BUILD_TYPE=Release -DGOREEMARK_ENGINE=/absolute/target/release/goreemark -DGOREEMARK_WITH_QT=ON
cmake --build BUILD
cmake --install BUILD --prefix /absolute/private/prefix
python3 tools/check_native_folder.py /absolute/private/prefix
```

The check starts both programs from the folder without a Qt SDK in their environment. It reads which files they have loaded and fails if any part of Qt comes from somewhere else, if an unwanted part is there, or if others could change a file.

The check installs into a private temporary directory, validates the menu entries and starts the installed programs under Xvfb. It does not cover a real desktop session, Wayland, a real file chooser or a screen reader.

## Hosted native checks

The `native` job in .github/workflows/verify.yml installs Qt 6.12.0, builds the viewer and editor with warnings as errors, and runs every native suite on each pull request and each push to main. It runs beside the `verify` job.

aqtinstall and its dependencies are locked by version and hash in tools/ci-qt-requirements.txt. aqtinstall checks each Qt archive against the checksum published by the Qt project; the repository does not hold separate Qt archive hashes. Tests use Xvfb, software rendering and disposable synthetic fixtures. They do not cover assistive technology, real file choosers, GPU rendering or physical devices.

Run the form and all five viewer modes locally with:

```sh
python3 tools/check_native_viewer.py ENGINE QT_FORM_HOST_TEST_BINARY AGE_KEYGEN
```
