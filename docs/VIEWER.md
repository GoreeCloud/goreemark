# Native structured document viewer — experimental dev.12

The existing Qt Quick 6.12.0 executable supports three explicit viewer modes. Each uses one immutable admitted document snapshot, a typed data-only presentation model and independently retained in-memory form sessions. No authored QML, browser, external URL resolution, persistent form state or document writes.

## Run with a trusted absolute engine and document path

```sh
goreemark-form-host /absolute/engine viewer-host /absolute/document.gmd
goreemark-form-host /absolute/engine viewer-package-host /absolute/document.gmdx
goreemark-form-host /absolute/engine viewer-auth-host /absolute/document.gmdx /absolute/signature /absolute/trusted-key.pub
```

The first two modes do not authenticate the sender. Signed mode requires exact SSHSIG admission and independently trusted public key before any presentation. No fallback to unsigned mode. Trusted paths and executable, existing path substitution and process isolation limitations apply. No encrypted native opening or identity handling.

## Model and interaction

Source-order headings, text, code, lists and basic Markdown table rows are flattened to literal text; emphasis, nested formatting, semantic list hierarchy and full inline fidelity are not implemented. Declarative table rows are displayed as labeled values, bar charts/progress use native progress bars, quiz disclosure is local, layouts use responsive GridLayout, package images use only the normalized PNG data produced by the core, standalone images use alt/caption fallback. Callouts/details and calculations are literal display, not full rich formatting. No author URL is emitted for navigation or image source. Four-track layout is currently capped at three native columns. Rich native editor, print, complete responsive/accessibility qualification and persistent quiz state remain open.

New viewer-host, viewer-package-host and viewer-auth-host commands extend host protocol v1 with initial document model and trust label. Each block has kind and typed fields; document includes profile, blocks and form_count. Model limit 2048 blocks, 4 MiB response including JSON line terminator (model serialized limit 4 MiB), 2 MiB aggregate normalized base64 image data. Existing parser, package and PNG limits apply. Commands select with one-based index (zero returns to document), set/show/reset apply only to selected form, quit closes. Sessions are independent, same snapshot, preserved across navigation; errors preserve previous state. No form available is a valid document state. Existing form-host protocol unchanged.

## Verification

Use native/tests/tst_form.qml for the single-form suite; native/tests/tst_viewer.qml for a viewer suite. Build per HOST.md. GMD_VIEWER_MODE selects viewer mode, GMD_DOCUMENT gives fixture path, GMD_SIGNATURE and GMD_PUBLIC_KEY specify disposable signer fixtures for authenticated mode. GMD_ENGINE points at the exact engine. Local Qt 6.12.0 Xvfb tests exercised form navigation, keyboard button/quiz interaction, session retention and actual PNG Image.Ready, package and signed package. Actual executable startup and private screenshot visually inspected. Independent tools/check_viewer.py tests model, trust, denied tampering/missing images, state preservation. Hosted CI tests protocol and previous regressions; not native Qt UI. No complete screen-reader, physical-device, dark-mode, zoom/RTL, independent VFS, hostile executable or resource sandbox qualification. No new dependencies; earlier Qt and basic-toml release gates remain.
