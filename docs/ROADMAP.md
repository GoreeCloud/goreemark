# GoreeMark — Roadmap

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.2 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-12T17:27:01+00:00 |


Planning milestones, not release dates:

1. Formalize versioned grammar, metadata, compatibility profile, extension and security contracts. Resolve syntax conflicts and file extension/MIME collisions.
2. Build bounded Rust parser/semantic model and lossless concrete syntax tree, CLI and HTML renderer. Test deterministic and byte-preserving round trips.
3. Develop layouts, tables, math, charts, diagrams, themes and media with accessible static fallbacks.
4. Implement restricted expressions, interactive components and local state; prove no arbitrary execution or network access by default.
5. Define and verify portable packages, attachment integrity and safe extraction. Implement converters with explicit fidelity reports.
6. Deliver reusable native/WASM SDKs and compatible application/editor integrations. Qualify accessibility, performance, security, recovery and applicable platform contracts.

Milestones 1–2 have a limited experimental core candidate; full grammar, conformance, editable CST and interoperability gates remain open. No official release. Exact-revision evidence, independent review, documented licenses and tests are required before release.
