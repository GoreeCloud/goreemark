# GoreeMark — Competitive objectives

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.1 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-23T07:07:28+00:00 |

These are targets. No comparative benchmark has been run, so this document claims no advantage over any product. General objectives are in [OBJECTIVES.md](OBJECTIVES.md).

| Alternative | What it does well | GoreeMark target | Measured by | Gap today |
| --- | --- | --- | --- | --- |
| CommonMark and GitHub Markdown | Simple writing, wide support | Ordinary text stays readable, and Markdown converts without silent loss | CommonMark comparison in CI; exact round trips | Full conformance not claimed; export covers only the compatible subset |
| AsciiDoc and MyST | Rich technical documents | Common rich blocks without a build step | Share of agreed sample documents that can be expressed | No cross-references, citations or equations |
| MDX and Jupyter | Interactive documents | Interaction without running document code | Tests that no script or network request runs | Forms and calculations are limited by design |
| Typst and LaTeX | Print quality | Good accessible output on screen first | Agreed print samples | No print layout |
| PDF | Fixed, portable, signed files | Portable packages with signatures and encryption | Tamper and wrong-key tests | Few viewers; no fixed page layout |
