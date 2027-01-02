# GoreeMark — Implemented features

| Document control | Value |
| --- | --- |
| Status | Development candidate; not released |
| Internal document revision | rev.9 |
| External document version | 0.1.0 (draft) |
| Last edited | 2027-01-02T02:39:25+00:00 |

Implemented means present in this repository with automated tests on synthetic files. It does not mean released, installed or independently reviewed. [FEATURES.md](FEATURES.md) has the history by version.

| Capability | Where it runs | Tests | Details |
| --- | --- | --- | --- |
| Parsing, validation, source-preserving structure and inert HTML | Rust library and command line | Rust, CommonMark comparison | [SPECIFICATION.md](SPECIFICATION.md) |
| Calculations, tables, charts, progress, quizzes, layouts and forms | Library, command line, native viewer | Rust, Python, Qt | [SPECIFICATION.md](SPECIFICATION.md) |
| Markdown tables with alignment and styled cells | Library, native viewer | Rust, Python, Qt | [VIEWER.md](VIEWER.md) |
| Labeled notes, tips, warnings and details; light and dark colors | Native viewer | Qt | [VIEWER.md](VIEWER.md) |
| The desktop's larger text, up to twice the usual size | Native viewer and editor | Qt | [EDITOR.md](EDITOR.md#larger-text-dev51) |
| Save in the same file, the last 10 earlier texts, questions when another program changed the file or a save was stopped | Native editor, command line | Rust, Qt | [EDITOR.md](EDITOR.md#save-dev46) |
| Two animations made for GoreeMark: the icon after a save, and the page of a new document. Still when less movement is asked for | Native editor | Qt | [EDITOR.md](EDITOR.md#the-page-of-a-new-document-dev47) |
| Panels beside the text for versions, lists, recovery and document details; which version in a list changed | Native editor, command line | Rust, Qt | [EDITOR.md](EDITOR.md#panels-dev45) |
| Slim toolbar, Write, Both and Read views, command menu, light and dark colors | Native editor | Qt | [EDITOR.md](EDITOR.md#screen-dev44) |
| Approved icon, application menu entries and a start screen | Native viewer, native editor | Python, Qt | [HOST.md](HOST.md#icon-and-start-screen-dev42) |
| `.gmdx` packages with PNG images | Library, command line, native viewer | Rust, Python, Qt | [PACKAGE.md](PACKAGE.md) |
| Signatures with OpenSSH keys | Library, command line, native viewer | Rust, Python, Qt | [AUTHENTICATION.md](AUTHENTICATION.md) |
| Encryption with age | Library, command line, native viewer | Rust, Python, Qt | [CONFIDENTIALITY.md](CONFIDENTIALITY.md) |
| Native editor, new documents, recovery, guarded saving, history, catalogs and document identity | Linux only | Python, Qt | [EDITOR.md](EDITOR.md) |
| Markdown import and export for the compatible subset | Command line | Rust, Python | [ADOPTION.md](ADOPTION.md) |

## Platforms
- **Linux x86_64:** library, command line, viewer and editor, tested locally and in hosted CI with Qt 6.12.0.
- **Android:** this repository has no Android application. GoreeCloud Viewer builds the library for Android; its own repository holds that evidence.
- **Windows, macOS and web:** not tested.

## Known limits
Full CommonMark and GitHub Markdown conformance is not claimed. Lists have no semantic structure in the native viewer. Screen-reader use, power loss, unusual storage and hostile files have not been fully qualified.
