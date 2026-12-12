# GoreeMark 0.1 — experimental core profile

| Document control | Value |
| --- | --- |
| Status | Development candidate, not a stable specification |
| Internal document revision | rev.1 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-12T17:25:23+00:00 |

## Encoding and selection
UTF-8, maximum 256 KiB; reject invalid UTF-8 and C0/C1 control characters except TAB, CR and LF. Preserve original bytes, including CRLF, without normalization. A first line exactly equal to `<!-- goreemark:0.1 -->` (LF/CRLF or EOF) opts into profile 0.1; any other first line beginning `<!-- goreemark:` is rejected. Otherwise interpret as CommonMark (no extensions). The marker is not rendered. Source preservation is not yet a full editable CST.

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
validate, inspect, source, render accept a trusted local regular non-symlink file. No writes by the tool; stdout only; failures return nonzero and no rendered output. No guarantee against concurrent path substitution; do not use hostile directories. Redirect output explicitly to a new file; shell redirection itself may overwrite files. No service, network, account or telemetry.

## Deferred
Full CST/editing, metadata schemas, variables and calculations, nested structured components, packages, URI capability policy, signatures, conversion, native/web SDKs, integration and conformance corpus. No .gmdx support. No Stable/Anchor claim.
