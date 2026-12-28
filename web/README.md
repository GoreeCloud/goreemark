# GoreeMark for web apps

The page model of the engine as a WebAssembly module. A web app reads documents with the
same engine as every other GoreeMark program, not with a parser of its own.

- **It imports nothing.** Bytes go in, JSON comes out. The module cannot reach the page,
  a network, a clock or files. `web/check.mjs` fails if that ever changes.
- **It decides nothing.** Links are data. Addresses that are not `http`, `https`,
  `mailto` or relative are left out. The app decides what a link may do.
- **Its content is data, never markup.** An app creates elements and sets their text. It
  must not put anything from a page into HTML.

## Use

| Export | What it does |
| --- | --- |
| `room(length)` | Makes room for the input and says where. Write the bytes there at once |
| `read(extended)` | Reads the input. Gives the length of the answer. `1` reads Markdown with tables and tick boxes |
| `form(split, number)` | The input is the document, and from `split` on a JSON list of `[name, value]`. Gives the length of the state of that form |
| `answer()` | Where the answer begins. It stays until the next call |

The answer is a page, or `{"error", "line"}`. Every part of a page has `at`: where it
begins and ends in the bytes of the source, so an app can change exactly that part.
`src/page.rs` holds the model and its limits.

If a call ends with a trap, throw the instance away and make a new one.

## Build

    rustup target add --toolchain 1.99.1 wasm32-unknown-unknown
    sh web/build.sh
    node web/check.mjs target/wasm32-unknown-unknown/web/goreemark_web.wasm

An app that ships the module must ship the licenses of what is in it, see
[docs/THIRD-PARTY.md](../docs/THIRD-PARTY.md).
