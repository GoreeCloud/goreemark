# Native structured document viewer — experimental dev.12

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.3 |
| External document version | 0.1.0 (draft) |
| Last edited | 2027-01-02T02:39:25+00:00 |

The existing Qt Quick 6.12.0 executable supports five explicit viewer modes. Each uses one immutable admitted document snapshot, a typed data-only presentation model and independently retained in-memory form sessions. No authored QML, browser, external URL resolution, persistent form state or document writes.

## Run with a trusted absolute engine and document path

```sh
goreemark-form-host /absolute/engine viewer-host /absolute/document.gmd
goreemark-form-host /absolute/engine viewer-package-host /absolute/document.gmdx
goreemark-form-host /absolute/engine viewer-auth-host /absolute/document.gmdx /absolute/signature /absolute/trusted-key.pub
```

The first two modes do not authenticate the sender. Signed mode requires exact SSHSIG admission and independently trusted public key before any presentation. No fallback to unsigned mode. Trusted paths and executable, existing path substitution and process isolation limitations apply. Encrypted modes use the existing bounded classic age compatibility profile and explicit identity-file paths; no identity enrollment or secret values in arguments.

## Model and interaction

Source-order headings, text, code and lists are flattened to literal text; Markdown tables are typed tables since dev.40; bold, italic, strike-through and inline code now use typed runs, including nested emphasis; semantic list hierarchy and full inline fidelity remain incomplete. Declarative table rows are displayed as labeled values, bar charts/progress use native progress bars, quiz disclosure is local, layouts use responsive GridLayout, package images use only the normalized PNG data produced by the core, standalone images use alt/caption fallback. Callouts/details and calculations are literal display, not full rich formatting. No author URL is emitted for navigation or image source. Four-track layout is currently capped at three native columns. Rich native editor, print, complete responsive/accessibility qualification and persistent quiz state remain open.

The five viewer-host, viewer-package-host, viewer-auth-host, viewer-decrypt-host and viewer-decrypt-auth-host commands extend host protocol v1 with initial document model and trust label. Each block has kind and typed fields; document includes profile, blocks and form_count. Model limit 2048 blocks, 4 MiB response including JSON line terminator (model serialized limit 4 MiB), 2 MiB aggregate normalized base64 image data. Existing parser, package and PNG limits apply. Commands select with one-based index (zero returns to document), set/show/reset apply only to selected form, quit closes. Sessions are independent, same snapshot, preserved across navigation; errors preserve previous state. No form available is a valid document state. Existing form-host protocol unchanged.

## Verification

Use native/tests/tst_form.qml for the single-form suite; native/tests/tst_viewer.qml for a viewer suite. Build per HOST.md. GMD_VIEWER_MODE selects viewer mode, GMD_DOCUMENT gives fixture path, GMD_SIGNATURE and GMD_PUBLIC_KEY specify disposable signer fixtures for authenticated mode. GMD_ENGINE points at the exact engine. Local Qt 6.12.0 Xvfb tests exercised form navigation, keyboard button/quiz interaction, session retention and actual PNG Image.Ready, package and signed package. Actual executable startup and private screenshot visually inspected. Independent tools/check_viewer.py tests model, trust, denied tampering/missing images, state preservation. Hosted CI tests protocol and previous regressions; not native Qt UI. No complete screen-reader, physical-device, dark-mode, zoom/RTL, independent VFS, hostile executable or resource sandbox qualification. No new dependencies; earlier Qt and basic-toml release gates remain.

## dev.13: inline styles and confidential viewing

Each textual block retains its plain text and bounded typed runs: text, bold, italic, strike and code flags. At most 8192 runs per model; existing block, model and media limits remain. QML constructs only fixed b/i/s/tt tags and line breaks from escaped runs, with no author attributes, URLs, image sources or styles. Literal author markup remains data. Accessibility name uses the plain text. Code blocks stay plain monospace. Rich whitespace and nested block semantics are not fully equivalent to HTML/CommonMark.

```sh
goreemark-form-host /absolute/engine viewer-decrypt-host /absolute/document.gmdx.age /absolute/identity.txt
goreemark-form-host /absolute/engine viewer-decrypt-auth-host /absolute/document.gmdx.age /absolute/identity.txt /absolute/document.gmdx.sig /absolute/trusted-key.pub
```

Encrypted viewer modes reuse the CLI private regular-file check and bounded age decryption, fully authenticate ciphertext and validate canonical GMDX before emitting any model. Signed encrypted mode additionally verifies the exact decrypted archive with the independently trusted signer and never falls back. The trust header distinguishes sender-unverified decryption from signer authentication. No plaintext file is created by the viewer; decrypted data exists in process and UI memory. Zeroizing input buffers do not guarantee erasure of other copies, swap, crash dumps or screenshot content. Identity paths must be trusted absolute regular paths; Unix permissions exclude group/other access, existing TOCTOU and non-Unix ACL limitations remain. No production keys or documents used. Classic X25519, not post-quantum; key lifecycle and platform privacy/security integration remain open.

Local Qt 6.12.0 viewer suite passed against encrypted and signed-encrypted synthetic fixtures (3+3 including setup/cleanup), form suite 5 passed, actual signed-encrypted executable startup passed and screenshot inspected. Independent encrypted viewer check covers exact model equality and session changes, wrong identity, missing signature, changed/truncated/appended ciphertext, permissive identity and signed replacement denial before stdout. No native error-screen denial test, hosted Qt, full accessibility, editing or production qualification. See tools/check_encrypted_viewer.py.

## dev.40: Markdown tables

A Markdown table becomes one block with the same fields as a declared `gmd:table`, so existing readers of `table` blocks can show it:

| Field | Content |
| --- | --- |
| `kind` | `table` |
| `title` | Empty string. Markdown tables have no title |
| `headers` | One plain-text string per column. A header can be empty |
| `rows` | Body rows, each with exactly one string per column. Can be empty |
| `align` | Per column: `none`, `left`, `center` or `right` |
| `header_runs`, `row_runs` | The same cells as typed runs, in the form that text blocks use |

`align`, `header_runs` and `row_runs` are absent on declared tables, so readers must treat them as optional. The runs of a cell always join to its plain text. Short rows are padded with empty cells and extra cells are dropped, following GitHub tables. A model holds at most 8192 Markdown table cells, because padding could otherwise turn a small file into a very large table. The 8192 run limit still covers the whole document. Links stay plain labels and images stay their description.

The native viewer shows both kinds of table as a grid when each column has at least 110 pixels, and otherwise as values labeled with their header. The accessible name of a value includes its header in both layouts. Row and column navigation for screen readers is not implemented.

## dev.41: labels and dark colors

The native viewer shows `note`, `tip`, `warning` and `details` blocks with their written name above the text and a colored rule beside it. The name carries the meaning, so nothing depends on color. The accessible name of the text starts with the same word. Text inside these blocks stays plain, as in the source. Code has a flat tint that shows where it starts and ends.

`DocumentView` and `FormView` have a `dark` property that follows the desktop color scheme. A host with a fixed appearance can set it; the editor sets it to match its own screen. The tests measure contrast in both palettes: at least 7:1 for text, table headers and code, and at least 4.5:1 for labels, results and the trust statement.

The trust statement is one line at the top of every document and stays visible while a document or form is open.

## dev.51: larger text

`DocumentView` and `FormView` have a `textSize` property. 1 is the usual size and changes nothing; the viewer and the editor pass on what the desktop asks for, up to 2. Columns of a table need more room then, and turn into labeled values earlier. See [EDITOR.md](EDITOR.md#larger-text-dev51).

Not covered: high-contrast themes and a screen reader session.
