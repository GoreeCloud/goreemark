# GoreeMark — Objectives

| Document control | Value |
| --- | --- |
| Status | Planning; design candidates provisional |
| Internal document revision | rev.1 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-12T17:17:49+00:00 |


Create an independent open format that preserves simple human-readable writing while enabling richer and safer documents. Keep ordinary documents plain text, portable and offline; make advanced components declarative, accessible and interoperable.

- Define an unambiguous grammar and compatibility profile; avoid silent reinterpretation of CommonMark.
- Preserve source/comments/unknown nodes in no-op round trips and emit conversion loss reports.
- Restrict expression evaluation, resource use, file access and external requests. Validate hostile archives and imports.
- Use shared semantic rendering for web/native/print; provide fallback when interactivity is unavailable.
- Benchmark and test before claiming advantages. Research CommonMark, GFM, AsciiDoc, MyST, Typst, MDX, LaTeX, Jupyter and established document formats; audit upstream source, licenses and actual issues before reuse.
- Preserve independent adoption, accessibility, privacy and transparent licensing; no mandatory account, telemetry or paid tiers.

The implementation and specification remain planning-stage. No verified comparative benchmark, dependency audit or production readiness claim.
