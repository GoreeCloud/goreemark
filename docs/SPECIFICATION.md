# GoreeMark 0.1 — experimental core profile

| Document control | Value |
| --- | --- |
| Status | Development candidate, not a stable specification |
| Internal document revision | rev.2 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-13T09:39:31+00:00 |

## Encoding and selection
UTF-8, maximum 256 KiB; reject invalid UTF-8 and C0/C1 control characters except TAB, CR and LF. Preserve original bytes, including CRLF, without normalization. A first line exactly equal to `<!-- goreemark:0.1 -->` (LF/CRLF or EOF) opts into profile 0.1; any other first line beginning `<!-- goreemark:` is rejected. Otherwise interpret as CommonMark (no extensions). The marker is not rendered. Source is partitioned into ordered UTF-8 byte spans; a parent-linked semantic event index complements those spans. This is not yet a full typed, editable concrete syntax tree.

## Structured metadata
Only the opt-in profile recognizes an optional exact opening line `<!-- gmd:meta` immediately after the profile marker. No blank line may intervene. Close with an exact `-->` line. LF and CRLF are accepted. At least one field, each on its own line as `key: value`. Allowed keys: title, description, language, author, tags. Values are plain nonempty UTF-8 text, at most 1,024 bytes, no surrounding whitespace, controls or double hyphens. Language is ASCII alphanumeric subtags of 1–8 characters separated by hyphens (syntactic subset only, not complete BCP 47 validation). Tags is opaque text, not an array. Duplicate or unknown keys, malformed or unterminated metadata, or metadata over 8 KiB are rejected. The metadata header is excluded from rendering and ordinary CLI inspection; values are accessible through the local library API. This is a new experimental reserved opener, not a general YAML parser or authorization mechanism.

## Source structure and editing
Nodes have a typed event kind, optional parent index and byte span. Parent index precedes child; spans describe parser-reported ranges and may overlap or be empty. They are not disjoint tokens. The separate source partition is contiguous, ordered and covers every original byte, including unparsed trivia, metadata and reference definitions. No-op reconstruction concatenates original slices. The library edited API accepts up to 1,024 sorted, nonoverlapping body replacements with original byte offsets and exact expected text; duplicate start offsets, stale content, split UTF-8 and header modifications fail. It produces a new validated string, never writes the source; profile and header must remain unchanged. Intermediate and final output lengths must remain bounded. Caller owns file revision checks, persistence and conflict resolution. No concurrent-file editing or complete visual editor.

## Syntax
Baseline is the CommonMark parser with the extension profile enabling GFM-style tables, strikethrough and task markers. Double underscores remain bold. No claim of full CommonMark/GFM conformance until corpus tests. Extension components intentionally use fenced code blocks, not ambiguous nested triple-colon blocks. Without opt-in they remain ordinary code blocks. Parser-defined fence rules apply, including EOF termination and nesting inside Markdown containers. A longer ordinary fence protects examples.

Exact recognized info strings:
- gmd:callout note
- gmd:callout tip
- gmd:callout warning
- gmd:details

Component payload is literal text (not parsed as Markdown or expressions), escaped in a pre element. Details renders native HTML details/summary, with fixed title. All other gmd: info strings in the active profile are rejected, not interpreted. Other fences retain ordinary Markdown semantics. Span offsets use UTF-8 bytes in the original source. Unknown future versions fail closed; preserving unsupported components for visual editing is future work.

## Rendering contract
Standalone inert HTML; raw HTML escaped; links rendered as label only, images as alt text; no href/src from document input, no network calls, forms, scripts, or plugin execution. CSP default-src none, base-uri none, form-action none; fixed title and charset. Task checkboxes disabled. No full browser security certification. Event budget 100,000; output cap 4 MiB. Output size checked before each append; parser peak memory and adversarial performance require further qualification.

## CLI
validate, inspect, source, render and structure accept a trusted local regular non-symlink file. No writes by the tool; stdout only; failures return nonzero and no rendered output. No guarantee against concurrent path substitution; do not use hostile directories. Redirect output explicitly to a new file; shell redirection itself may overwrite files. No service, network, account or telemetry.

## Deferred
Full typed CST/visual editing, expanded metadata schemas, variables and calculations, nested structured components, packages, URI capability policy, signatures, conversion, native/web SDKs, integration and conformance corpus. No .gmdx support. No Stable/Anchor claim.

## CommonMark corpus evidence
Use tools/check_commonmark.py with the external 0.31.2 spec.json (John MacFarlane and contributors, CC BY-SA 4.0; https://spec.commonmark.org/0.31.2/spec.json). Corpus is not vendored. SHA-256 d431b29d97b6f73e69d547109cf5081578fac931e72afe95639ebe766c1b2a20. The local candidate processed 652 examples: 428 exact HTML, 21 equivalent HTML token streams, 203 policy-sensitive differences, zero unexpected under the harness classification, 652 exact source readbacks. Policy-sensitive examples are not counted as conformance passes; they may contain deliberate inert-rendering differences and other discrepancies. No full CommonMark conformance claim.
