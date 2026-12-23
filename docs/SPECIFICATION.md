# GoreeMark 0.1 — experimental core profile

| Document control | Value |
| --- | --- |
| Status | Development candidate, not a stable specification |
| Internal document revision | rev.19 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-23T07:07:28+00:00 |

## Encoding and selection
UTF-8, maximum 256 KiB; reject invalid UTF-8 and C0/C1 control characters except TAB, CR and LF. Preserve original bytes, including CRLF, without normalization. A first line exactly equal to `<!-- goreemark:0.1 -->` (LF/CRLF or EOF) opts into profile 0.1; any other first line beginning `<!-- goreemark:` is rejected. Otherwise interpret as CommonMark (no extensions). The marker is not rendered. Source is partitioned into ordered UTF-8 byte spans; a parent-linked semantic event index complements those spans. This is not yet a full typed, editable concrete syntax tree.

## Structured metadata
Only the opt-in profile recognizes an optional exact opening line `<!-- gmd:meta` immediately after the profile marker. No blank line may intervene. Close with an exact `-->` line. LF and CRLF are accepted. At least one field, each on its own line as `key: value`. Allowed keys: title, description, language, author, tags, id. Values are plain nonempty UTF-8 text, at most 1,024 bytes, no surrounding whitespace, controls or double hyphens. Language is ASCII alphanumeric subtags of 1–8 characters separated by hyphens (syntactic subset only, not complete BCP 47 validation). Tags is opaque text, not an array. Duplicate or unknown keys, malformed or unterminated metadata, or metadata over 8 KiB are rejected. The metadata header is excluded from rendering and ordinary CLI inspection; values are accessible through the local library API. This is a new experimental reserved opener, not a general YAML parser or authorization mechanism.

### Document identity

`id` is optional and names one document across its revisions and copies. The value is a lowercase version 4 (random) UUID in canonical 36-character form. Other UUID versions are rejected because they can embed a time, a host or a name. Guarded edits already require an unchanged header, so an edit cannot add, change or remove an identity.

An identity is not a secret, a signature, a proof of origin or a permission. Anyone can copy or type one, so matching identities show only that two files claim to be the same document. Because it persists, it also lets anyone holding two copies link them. No identity is added automatically, and it can be removed before sharing. It is not rendered or shown by `inspect`.

Readers earlier than 0.1.0-dev.37 reject a document that contains `id`, because unknown metadata keys are invalid. A document with an identity must have it removed before `export-markdown`.

## Source structure and editing
Nodes have a typed event kind, optional parent index and byte span. Parent index precedes child; spans describe parser-reported ranges and may overlap or be empty. They are not disjoint tokens. The separate source partition is contiguous, ordered and covers every original byte, including unparsed trivia, metadata and reference definitions. No-op reconstruction concatenates original slices. The library edited API accepts up to 1,024 sorted, nonoverlapping body replacements with original byte offsets and exact expected text; duplicate start offsets, stale content, split UTF-8 and header modifications fail. It produces a new validated string, never writes the source; profile and header must remain unchanged. Intermediate and final output lengths must remain bounded. Caller owns file revision checks, persistence and conflict resolution. No concurrent-file editing or complete visual editor.

## Syntax
Baseline is the CommonMark parser with the extension profile enabling GFM-style tables, strikethrough and task markers. Double underscores remain bold. No claim of full CommonMark/GFM conformance until corpus tests. Native viewer models return Markdown tables as typed tables with at most 8192 cells per document; see VIEWER.md. Extension components intentionally use fenced code blocks, not ambiguous nested triple-colon blocks. Without opt-in they remain ordinary code blocks. Parser-defined fence rules apply, including EOF termination and nesting inside Markdown containers. A longer ordinary fence protects examples.

Exact recognized info strings:
- gmd:callout note
- gmd:callout tip
- gmd:callout warning
- gmd:details
- gmd:calc
- gmd:table
- gmd:chart bar
- gmd:progress
- gmd:quiz
- gmd:image
- gmd:columns
- gmd:grid
- gmd:card
- gmd:section
- gmd:form

Callout and details payloads are literal text (not parsed as Markdown or expressions), escaped in a pre element. The calculation and structured presentation components use the restricted grammars below. Details renders native HTML details/summary, with fixed title. All other gmd: info strings in the active profile are rejected, not interpreted. Other fences retain ordinary Markdown semantics. Span offsets use UTF-8 bytes in the original source. Unknown future versions fail closed; preserving unsupported components for visual editing is future work.

## Bounded calculation blocks (experimental dev.3)

The exact fenced info string `gmd:calc` in the opt-in profile declares an independent calculation scope. CommonMark fence semantics apply, including parser-normalized code payload, container nesting and EOF termination. Outside the opt-in profile these blocks are ordinary code. Inline substitution, other fence payloads and metadata never evaluate expressions.

````markdown
```gmd:calc
let unit_cents = 2500
let quantity = 4
let total_cents = unit_cents * quantity
show total_cents
show if(total_cents <= 12000, "Within budget", "Over budget")
```
````

Statements are one per nonblank line; trim ASCII spaces/tabs at the ends. Declaration syntax is `let name = expression` (exact single space separators around the name and equals); output syntax is `show expression`. Identifiers are ASCII letter or underscore followed by ASCII letters, digits or underscores, at most 32 bytes; reserved words are let, show, true, false and if. Bindings are immutable, unique per block, usable only after declaration. At least one show statement is required. Blocks share no variables or state.

Value types: signed 64-bit integer, Boolean true/false, UTF-8 text literal in double quotes. Text supports escaped double quote and backslash only, no control characters. No floating-point, decimal, implicit coercion or string arithmetic. Use integer minor units explicitly for monetary examples; division truncates toward zero, remainder has the dividend sign, and overflow/zero division fail. Integer literal magnitude must fit i64::MAX; the minimum value can be expressed by subtraction. No locale, current time, random number, network, files, environment or host callbacks.

Precedence from lowest to highest: ||, &&, == !=, < <= > >=, + -, * / %, unary - !, parentheses/atoms. Binary operators are left-associative. Arithmetic and ordering require integers; Boolean operators require Booleans; equality/inequality require matching types. The only special expression is `if(condition, yes, no)`, with Boolean condition and matching branch types. All operands and both branches are evaluated eagerly: invalid arithmetic or unresolved names anywhere reject the entire block. This is deterministic selection, not lazy control flow. No user-defined calls, loops, assignments after declaration, property/index access, imports or arbitrary code.

Limits: 8,192 bytes per parser-normalized program, 2,048 bytes per expression, 256 tokens per expression, maximum recursive expression depth 32 (root depth zero), 64 nonblank statements, 1,024 bytes per decoded text literal, 8,192 bytes of output accounting (one separator byte per show), 32 calculation blocks per document. Existing document and HTML limits remain. No general CPU/memory sandbox certification.

Validation evaluates every recognized block; any failure rejects the document and returns a reason category plus the opening fence line (LF count). No partial output. Results are retained in the library's Calculation records with source byte spans and typed values. Rendering uses fixed section/pre markup and escaped text results in show order, separated by LF; formulas and declarations are not rendered. No HTML reparse of results. Inspect/structure report types and offsets only; source command returns original bytes after successful validation. Guarded edits revalidate calculations. No reactive UI, persistence, cross-block dependency graph, decimal arithmetic, or inline expressions.

## Structured presentation components (experimental dev.4)

Exact fenced info strings activate only in the GoreeMark 0.1 profile. Parser-normalized payloads are parsed as data, not Markdown, HTML or formulas. Values are plain nonempty UTF-8 fields with no leading/trailing whitespace or control characters; at most 256 bytes per field. LF/CRLF are supported through the Markdown code payload. Blank or extra lines are invalid except the normal final line terminator. Limits: 8,192 bytes per payload and 32 structured visual blocks total per document (separate from the calculation block limit).

- `gmd:table`: first line `title: text`, second line column names separated by exact ` | `, then 1–64 data rows with exactly the same number of fields (1–12 columns). Headers must be distinct; pipes in individual fields are forbidden. Semantic HTML table, caption, column scope and visible literal values.
- `gmd:chart bar`: first line `title: text`, then 1–32 unique category labels and nonnegative integer values separated by exact ` | `. No pipe in labels. Table with numeric values and native horizontal meter bars; common scale is largest value or 1 when all values are zero. Bars are aria-hidden because the exact numbers are adjacent.
- `gmd:progress`: exactly three lines `label: text`, `value: unsigned_integer`, `max: unsigned_integer`. Max is positive and value cannot exceed max. Label-associated native progress element plus visible value/max text.
- `gmd:quiz`: `question: text`, 2–8 distinct `choice: text` lines, `answer: n` (one-based choice index), optional single `explanation: text`. Ordered list and native details/summary disclose the answer; no form, submission, grading, persisted state or access control over the answer.

Unsigned numeric fields consist solely of ASCII digits and have maximum 1,000,000,000; quiz index is further bounded by choice count. Unknown/duplicate/malformed fields, invalid ranges and excess limits reject the entire document with opening-fence line and reason category. No partial render. Typed VisualBlock values and source spans are accessible through the library; inspect reports kinds/spans only. All author text uses escaped text events; markup is fixed and attributes are numeric only. Guarded edits revalidate schemas. Native browser elements require no scripts/styles or external assets; actual rendering depends on the user agent. No claim of full accessibility or browser interoperability. See examples/learning-dashboard.gmd.

## Package-local static images (experimental dev.6)

The opt-in fenced component gmd:image has exactly resource: NAME.png, alt: nonempty text, and optional caption: text, in that order, one per line. NAME must satisfy GMDX flat lowercase resource-name rules; no paths, URLs, query strings or alternate extensions. Text field limits remain 256 bytes. Maximum eight image references per document (also counted toward 32 visual blocks). Standalone render emits a figure with escaped visible alternative text and optional caption, and never accesses a file or URL. Ordinary Markdown images remain inert, even inside packages.

Only Package::render_html / package-render resolves resources/NAME.png from an already verified GMDX package. Missing or inadmissible referenced images reject the entire render, before stdout. Pack and package-verify check archive integrity and source grammar, not media admission; unused resources remain opaque. The restricted PNG profile admits only signature, first IHDR (13 bytes), one or more IDAT chunks, final empty IEND with no trailing bytes; at most 128 chunks. Noninterlaced 8-bit RGB/RGBA only, positive dimensions at most 512 each, at most 262,144 pixels and 1 MiB decoded pixel buffer. No ancillary chunks, metadata, animation, SVG, JPEG or other formats. PNG library checks decode and CRC; decoder allocation allowance 4 MiB is not a process memory guarantee. Decode then re-encode pixels to a fresh metadata-free PNG with bounded 512 KiB encoder output. Original packaged bytes remain intact. Reference count is bounded and normalized images cached per resource for a render. Fixed img markup uses generated base64 PNG data, numeric dimensions and separately escaped alt attributes. Caption is escaped text. At most 2 MiB combined img markup including repeated references; existing 4 MiB complete HTML cap retained. No arbitrary author data URLs, external resources, scripts or general media decoder qualification.

## Declarative document layouts (experimental dev.7)

In the opt-in profile, four exact fences provide text-only structured layouts. All fields use the existing strict nonempty UTF-8 text rules and 256-byte field limit. The existing 8 KiB payload and 32 visual-block limits apply. No arbitrary CSS, HTML, Markdown evaluation, nesting, custom placement or user-supplied attributes inside these fences.

- gmd:columns: title: text, columns: 2 (or 3 or 4), then exactly that many panels. Each begins panel: text and contains 1–8 text: paragraph lines.
- gmd:grid: same header, 2–12 panels in source order, each with 1–8 text: lines. The track count need not equal the panel count.
- gmd:card and gmd:section: title: text followed by 1–8 text: paragraph lines. No columns or panel lines.

All lines are mandatory in order except additional paragraphs and grid panels within bounds. Unknown fields, empty paragraphs, missing panel content, invalid track counts or excess limits reject the entire document. Layouts have typed mode, track count and panel values within VisualBlock source spans. Source bytes are preserved; guarded edits revalidate.

Renderer emits fixed section/h2 and panel section/h3 markup, with literal escaped paragraphs and allowlisted classes. CSS grid uses equal flexible tracks; three/four tracks reduce to two at 900px or below, all tracks stack at 600px or below. Print media switches multi-panel layouts to block flow, requests avoidance of panel/card splits and heading orphans, and removes card corner rounding. These are print-oriented rules, not a paginated PDF guarantee. Source order is preserved in all modes. The fixed CSS uses selected published GoreeCloud UI foundation spacing, type, radius and breakpoints; it does not certify a full GC UI host integration.

Only when a layout is present, the exact compiled stylesheet is inserted in the head and its SHA-256 base64 digest is added to CSP style-src. No unsafe-inline, stylesheet URL, authored CSS or dynamic style attribute. The image allowance remains separate and conditional. Ordinary Markdown and documents without layout components keep their previous stylesheet-free rendering. Other source and renderer limits remain unchanged.

## Local reactive form sessions (experimental dev.8)

The exact opt-in gmd:form fence declares one independent typed form. The first line is title: text. Then 1–16 input declarations followed by a nonempty calculation program with at least one show statement. Input fields use the exact delimiter space-pipe-space. Declaration names follow the existing calculation identifier and reserved-word rules and must be unique. Titles, labels and choice options are nonempty plain text fields, at most 256 UTF-8 bytes, no surrounding whitespace, pipe or controls.

````markdown
```gmd:form
title: Budget
input integer price | Unit cents | 0 | 100000 | 2500
input slider quantity | Quantity | 1 | 10 | 1 | 4
input checkbox discount | Discount | false
input choice plan | Plan | basic | basic | plus
input text note | Note | 80 | Example
let total = price * quantity
show if(discount, total - 500, total)
show if(plan == "plus", "Plus plan", "Basic plan")
show note
```
````

Integer fields: name, label, min, max, default; signed base-10 integers in [-1,000,000,000, 1,000,000,000], inclusive min/max. Slider fields add step before default; min < max, positive step exactly divides range and default must align from min. Checkbox accepts exactly true/false. Choice includes default followed by 2–8 distinct options; default and updates must equal one option. Text includes positive maximum UTF-8 byte count (1–256) and default literal string, which may be empty and must have no control characters. Defaults cannot include the declaration delimiter. Host-provided text is data, not interpolated program source. No coercion, expression evaluation of input strings, author callbacks or host functions.

The existing bounded eager calculation interpreter runs with typed input bindings preloaded. let variables must not duplicate input names; existing expression, output and statement limits remain (64 nonblank program statements, 2 KiB expression, 256 tokens, depth 32, 8 KiB output). Invalid default evaluation rejects the document. Typed Form records expose schema and defaults; Session holds an independent in-memory snapshot of inputs and computed outputs. A batch of at most 16 distinct updates is validated and evaluated before commit. Any validation or calculation error leaves both old inputs and outputs unchanged. Recalculation evaluates the entire program; no dependency scheduling, lazy branches, hidden/visible rich-content conditions or async callbacks. Conditional text values use the existing eager if expression. Reset restores defaults. No cross-form bindings, storage, submission, telemetry, scripts, network or filesystem effects in the library. At most eight form blocks per document, within 32 visual blocks and 8 KiB per block.

Normal render and package-render emit escaped static default values and results in semantic markup, explicitly labeled static form preview; no HTML input controls, forms or script execution. Guarded edits validate the new schema and defaults. A native host can construct controls from typed schema and drive Session; no native GUI is included in this milestone.

CLI: goreemark react FILE FORM [NAME=VALUE ...] (one-based form index in source order) applies all overrides atomically and prints numbered typed results. goreemark react-session FILE FORM accepts UTF-8 stdin commands set NAME=VALUE, show, reset, quit; outputs current computed results after each successful command, or a reason-only error without state change. Initial defaults are printed first. Each command including terminator must fit 1024 bytes; oversized/invalid UTF-8 commands terminate. EOF ends session. No files written or persistent session state. CLI args, terminal output and shell history are not confidential channels; use synthetic or non-sensitive data. Only .gmd input is supported by these commands; verified package document source can be passed to the library.

## Rendering contract
Standalone inert HTML; raw HTML escaped; links rendered as label only, ordinary images as alt text; no author-supplied href/src, no network calls, forms, scripts, or plugin execution. CSP default-src none, base-uri none, form-action none; img-src data: added only when admitted package-local images are emitted; layout style-src hash added only when a compiled layout stylesheet is emitted; fixed title and charset. Task checkboxes disabled. Native details, meter and progress elements may be emitted by the fixed component renderer. No full browser security certification. Event budget 100,000; output cap 4 MiB. Output size checked before each append; parser peak memory and adversarial performance require further qualification.

## CLI
validate, inspect, source, render and structure accept a trusted local regular non-symlink file. No writes by the tool; stdout only; failures return nonzero and no rendered output. No guarantee against concurrent path substitution; do not use hostile directories. Redirect output explicitly to a new file; shell redirection itself may overwrite files. No service, network, account or telemetry.

## Portable packages

The experimental GMDX v1 profile is a deterministic, restricted ZIP32 stored-only container. See [PACKAGE.md](PACKAGE.md) for the normative candidate layout, integrity and CLI contract. The document inside must be a valid opt-in GoreeMark 0.1 document. Package verification never executes or decodes embedded resources; package rendering separately admits explicit static PNG references. SHA-256 checks establish internal consistency only. The optional detached SSHSIG profile provides explicit-key authentication; see AUTHENTICATION.md. Optional confidential binary age v1 envelopes and explicit authenticated decryption rendering are described in CONFIDENTIALITY.md. Integrated signing/key management and post-quantum qualification are deferred.

## Deferred
Full typed CST/visual editing, expanded metadata schemas, decimal arithmetic, inline and cross-block expressions, graphical reactive controls and cross-block reactive state, nested rich-content layout components, richer package profiles and additional embedded media, URI capability policy, integrated signing/key management, post-quantum encryption qualification, conversion, native/web SDKs, integration and conformance corpus. No Stable/Anchor claim.

## CommonMark corpus evidence
Use tools/check_commonmark.py with the external 0.31.2 spec.json (John MacFarlane and contributors, CC BY-SA 4.0; https://spec.commonmark.org/0.31.2/spec.json). Corpus is not vendored. SHA-256 d431b29d97b6f73e69d547109cf5081578fac931e72afe95639ebe766c1b2a20. The local candidate processed 652 examples: 428 exact HTML, 21 equivalent HTML token streams, 203 policy-sensitive differences, zero unexpected under the harness classification, 652 exact source readbacks. Policy-sensitive examples are not counted as conformance passes; they may contain deliberate inert-rendering differences and other discrepancies. No full CommonMark conformance claim.

## Native local form host (dev.11)
Versioned bounded JSON-lines form-host bridge and a native Qt Quick 6.12.0 Linux development host for five typed controls, calculation results, transactional rollback and reset. See docs/HOST.md for build, protocol, trust boundary and test instructions. Inert HTML export unchanged; full rich document rendering, authenticated/encrypted graphical opening, state persistence, platform qualification and release remain outstanding.

## Native structured viewer (dev.12)
Bounded source-order typed presentation, plain source and verified GMDX with explicit signed mode, normalized embedded PNG, native visual components and independent form navigation. See VIEWER.md for scope, trust, protocol and test limitations. Rich inline rendering, encrypted graphical opening and full viewer/editor qualification remain open.

## Native viewer fidelity and encrypted opening (dev.13)
Typed inline runs support bold, italic, strike-through and inline code, with escaped fixed native markup. Explicit encrypted and signed-encrypted native opening reuse bounded age and SSHSIG admission; no plaintext file created by the viewer, no unsigned fallback in authenticated mode. See docs/VIEWER.md. Full editor, broader fidelity, platform key lifecycle, MIPS and release qualification remain open.

## dev.14 guarded adoption
Byte-oriented static preview SDK with explicit five-mode trust, reversible compatible Markdown subset with parser-event and inert HTML equivalence, revision-guarded editable source candidate. See ADOPTION.md. No graphical editing, atomic save, broader conversion, Android runtime or Candidate cutover.

## dev.15 native source editing
Linux Qt Quick source editor with debounced static preview, undo/redo and explicit new-copy saving through bounded revision checks, staged fsync, exclusive publication and readback. LF-only GUI source, no in-place overwrite, encrypted editing, crash recovery or production adoption. See EDITOR.md.

## dev.16 explicit recovery and unsaved changes
Native dirty close protection and confirmed recovery restoration; bounded integrity-checked plaintext recovery records, exclusive new-copy publication. No automatic journal, crash/power-loss qualification, encrypted recovery or in-place save. See EDITOR.md.

## dev.17 confidential recovery and newline preservation
Explicit age-encrypted recovery CLI, ciphertext-only publication and exact recovery validation; uniform LF/CRLF native source editing with original-byte revision and original newline convention preserved. See EDITOR.md. No graphical encrypted recovery, automatic journal, in-place saving or Candidate adoption.

## dev.20 explicit revision history
Validated plaintext revision snapshots, canonical record and source digests, native snapshot creation, CLI inspection, bounded comparison and exclusive exact-byte restoration. See EDITOR.md. No automatic history catalog, encrypted snapshots, in-place replacement or Candidate promotion.
