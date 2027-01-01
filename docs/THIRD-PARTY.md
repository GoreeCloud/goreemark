# Dependency provenance and review

| Document control | Value |
| --- | --- |
| Internal document revision | rev.11 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-28T01:09:46+00:00 |

Cargo.lock pins crates.io registry checksums. Local package manifests inspected:
- pulldown-cmark 0.13.6 and pulldown-cmark-escape 0.11.0 — MIT; https://github.com/raphlinus/pulldown-cmark
- bitflags 2.13.2 — MIT OR Apache-2.0; https://github.com/bitflags/bitflags
- memchr 2.8.4 — Unlicense OR MIT; https://github.com/BurntSushi/memchr
- unicase 2.10.0 — MIT OR Apache-2.0; https://github.com/seanmonstar/unicase

Since dev.49 the Linux programs link the Qt D-Bus module of the same SDK, to ask the desktop for dark or light colors. Since dev.42 the Linux programs also link the Qt SVG module of the same Qt 6.12.0 SDK, to draw the icon. Qt SVG is available under LGPL-3.0, GPL-2.0, GPL-3.0 or a commercial license; nothing from Qt is redistributed here. An installation made with `GOREEMARK_WITH_QT` contains unchanged Qt libraries, and ICU libraries that come with them. It is meant for one's own computers; before it is given to others, the license texts and duties of both must be added.

Only parser HTML feature enabled; no vendored code, no binary distribution. Retain complete upstream notices and license texts in any distributed artifact as applicable. Registry checksum and manifest inspection are not independent upstream source review or vulnerability clearance. Current advisory scan, upstream issue review, full CommonMark/GFM fixture qualification and distribution notice verification remain required before release. No production installation.

Initial offline lock resolution failed because pulldown-cmark-escape was missing from the local cache. Fetched exact locked registry dependencies through Cargo, then all local builds/tests ran offline. No dependency or registry verification bypass.

## dev.5 package dependency review
Direct additions: zip 9.9.0 MIT, https://github.com/zip-rs/zip2, no default features; sha2 0.10.9 MIT OR Apache-2.0, https://github.com/RustCrypto/hashes. Older zip 4.6.1 rejected after review of RustSec RUSTSEC-2026-0367, RUSTSEC-2026-0546 and RUSTSEC-2026-0547; 9.9.0 lies in the reported patched range. The project never calls general ZIP extraction APIs, enables no compression/encryption features, and validates the restricted archive before exposing bytes. Current OSV querybatch returned no matches for all 42 locked registry packages; not a comprehensive vulnerability or supply-chain certification. Cargo.lock pins registry checksums; local package manifests inspected. Licenses below include target-specific packages, not all built on Linux. Full notices and artifact redistribution review remain required.

| Crate | Version | Declared license |
| --- | --- | --- |
| bitflags | 2.13.2 | MIT OR Apache-2.0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| cfg_aliases | 0.2.2 | MIT |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 |
| digest | 0.10.7 | MIT OR Apache-2.0 |
| equivalent | 1.0.3 | Apache-2.0 OR MIT |
| generic-array | 0.14.7 | MIT |
| getrandom | 0.4.4 | MIT OR Apache-2.0 |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 |
| indexmap | 2.15.0 | Apache-2.0 OR MIT |
| js-sys | 0.3.107 | MIT OR Apache-2.0 |
| libc | 0.2.191 | MIT OR Apache-2.0 |
| memchr | 2.8.4 | Unlicense OR MIT |
| nix | 0.32.0 | MIT |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| pulldown-cmark | 0.13.6 | MIT |
| pulldown-cmark-escape | 0.11.0 | MIT |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| rustversion | 1.0.23 | MIT OR Apache-2.0 |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| typed-path | 0.13.0 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| unicase | 2.10.0 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| version_check | 0.9.5 | MIT/Apache-2.0 |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |
| zeroize | 1.9.2 | Apache-2.0 OR MIT |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT |
| zip | 9.9.0 | MIT |

## dev.6 media dependency review
Direct additions: png 0.18.1 and base64 0.22.1, both MIT OR Apache-2.0. PNG is pure Rust decode/encode; no custom codec or base64 algorithm. Registry manifests inspected; OSV querybatch returned no matches for all 51 exact locked registry packages at review time. This is not comprehensive supply-chain or security qualification. No binary redistribution. Newly locked packages (including target/feature-dependent entries):

| Crate | Version | Declared license |
| --- | --- | --- |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| base64 | 0.22.1 | MIT OR Apache-2.0 |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| png | 0.18.1 | MIT OR Apache-2.0 |
| simd-adler32 | 0.3.10 | MIT |
| zlib-rs | 0.6.9 | Zlib |

## dev.9 authentication dependencies
Pinned ssh-key 0.7.0 (Apache-2.0 OR MIT), ed25519-dalek 3.0.0 (BSD-3-Clause), upstream RustCrypto SSH and dalek-cryptography curve25519-dalek; exact versions and checksums in Cargo.lock. Direct default features disabled. OSV querybatch returned zero matches for 99 locked registry packages. This is not comprehensive security or supply-chain certification. External OpenSSH signer tested independently; no binary redistribution. Newly locked versions (including optional/target-specific entries):

| Crate | Version | Declared license |
| --- | --- | --- |
| aead | 0.6.1 | MIT OR Apache-2.0 |
| aes | 0.9.4 | MIT OR Apache-2.0 |
| aes-gcm | 0.11.1 | Apache-2.0 OR MIT |
| autocfg | 1.5.1 | Apache-2.0 OR MIT |
| base64ct | 1.8.3 | Apache-2.0 OR MIT |
| block-buffer | 0.12.2 | MIT OR Apache-2.0 |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 |
| cipher | 0.5.2 | MIT OR Apache-2.0 |
| cmov | 0.5.4 | Apache-2.0 OR MIT |
| const-oid | 0.10.3 | Apache-2.0 OR MIT |
| cpubits | 0.1.1 | MIT OR Apache-2.0 |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| ctr | 0.10.1 | MIT OR Apache-2.0 |
| ctutils | 0.4.9 | Apache-2.0 OR MIT |
| curve25519-dalek | 5.1.0 | BSD-3-Clause |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 |
| der | 0.8.3 | Apache-2.0 OR MIT |
| des | 0.9.0 | MIT OR Apache-2.0 |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| ed25519 | 3.0.0 | Apache-2.0 OR MIT |
| ed25519-dalek | 3.0.0 | BSD-3-Clause |
| fiat-crypto | 0.3.0 | MIT OR Apache-2.0 OR BSD-1-Clause |
| ghash | 0.6.0 | Apache-2.0 OR MIT |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 |
| inout | 0.2.6 | MIT OR Apache-2.0 |
| keccak | 0.2.3 | Apache-2.0 OR MIT |
| ml-dsa | 0.1.3 | Apache-2.0 OR MIT |
| module-lattice | 0.2.7 | Apache-2.0 OR MIT |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| pem-rfc7468 | 1.0.0 | Apache-2.0 OR MIT |
| pkcs8 | 0.11.0 | Apache-2.0 OR MIT |
| poly1305 | 0.9.1 | Apache-2.0 OR MIT |
| polyval | 0.7.3 | Apache-2.0 OR MIT |
| rand_core | 0.10.1 | MIT OR Apache-2.0 |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 |
| semver | 1.0.28 | MIT OR Apache-2.0 |
| sha2 | 0.11.3 | MIT OR Apache-2.0 |
| shake | 0.1.0 | MIT OR Apache-2.0 |
| signature | 3.0.0 | Apache-2.0 OR MIT |
| spki | 0.8.1 | Apache-2.0 OR MIT |
| sponge-cursor | 0.1.0 | MIT OR Apache-2.0 |
| ssh-cipher | 0.4.0 | Apache-2.0 OR MIT |
| ssh-derive | 0.4.1 | Apache-2.0 OR MIT |
| ssh-encoding | 0.4.1 | Apache-2.0 OR MIT |
| ssh-key | 0.7.0 | Apache-2.0 OR MIT |
| subtle | 2.6.1 | BSD-3-Clause |
| universal-hash | 0.6.1 | MIT OR Apache-2.0 |

## dev.10 confidentiality dependencies
Pinned age 0.13.0 (MIT OR Apache-2.0, https://github.com/str4d/rage), legacy feature for classic X25519 compatibility, and zeroize 1.9.2 (MIT OR Apache-2.0, previously transitive). OSV querybatch 194 locked registry packages: one informational advisory RUSTSEC-2026-0374, basic-toml 0.1.10 unmaintained, via i18n-config and localization proc-macros; no reported security vulnerability in advisory and no patched version identified. Track upstream replacement and independent qualification before release. Registry manifests inspected. Newly locked versions (including optional/target-specific entries):

| Crate | Version | Declared license |
| --- | --- | --- |
| age | 0.13.0 | MIT OR Apache-2.0 |
| age-core | 0.13.0 | MIT OR Apache-2.0 |
| arc-swap | 1.9.5 | MIT OR Apache-2.0 |
| base16ct | 1.0.0 | Apache-2.0 OR MIT |
| base64 | 0.23.1 | MIT OR Apache-2.0 |
| basic-toml | 0.1.10 | MIT OR Apache-2.0 |
| bech32 | 0.12.0 | MIT |
| chacha20poly1305 | 0.11.0 | Apache-2.0 OR MIT |
| cookie-factory | 0.3.3 | MIT |
| crypto-bigint | 0.7.12 | Apache-2.0 OR MIT |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 |
| elliptic-curve | 0.14.3 | Apache-2.0 OR MIT |
| ff | 0.14.0 | MIT/Apache-2.0 |
| find-crate | 0.6.3 | Apache-2.0 OR MIT |
| fluent | 0.17.0 | Apache-2.0 OR MIT |
| fluent-bundle | 0.16.0 | Apache-2.0 OR MIT |
| fluent-langneg | 0.13.1 | Apache-2.0 OR MIT |
| fluent-syntax | 0.12.0 | Apache-2.0 OR MIT |
| futures | 0.3.34 | MIT OR Apache-2.0 |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 |
| futures-core | 0.3.34 | MIT OR Apache-2.0 |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 |
| futures-io | 0.3.34 | MIT OR Apache-2.0 |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 |
| futures-task | 0.3.34 | MIT OR Apache-2.0 |
| futures-util | 0.3.34 | MIT OR Apache-2.0 |
| group | 0.14.0 | MIT/Apache-2.0 |
| hkdf | 0.13.0 | MIT OR Apache-2.0 |
| hmac | 0.13.0 | MIT OR Apache-2.0 |
| hpke | 0.15.3 | MIT/Apache-2.0 |
| i18n-config | 0.4.8 | MIT |
| i18n-embed | 0.16.0 | MIT |
| i18n-embed-fl | 0.10.1 | MIT |
| i18n-embed-impl | 0.8.4 | MIT |
| intl-memoizer | 0.5.3 | Apache-2.0 OR MIT |
| intl_pluralrules | 7.0.2 | Apache-2.0/MIT |
| io_tee | 0.1.1 | MIT OR Apache-2.0 |
| kem | 0.3.0 | Apache-2.0 OR MIT |
| lock_api | 0.4.14 | MIT OR Apache-2.0 |
| log | 0.4.35 | MIT OR Apache-2.0 |
| mime | 0.3.18 | MIT OR Apache-2.0 |
| mime_guess | 2.0.5 | MIT |
| ml-kem | 0.3.8 | Apache-2.0 OR MIT |
| nom | 8.0.0 | MIT |
| p256 | 0.14.0 | Apache-2.0 OR MIT |
| p384 | 0.14.0 | Apache-2.0 OR MIT |
| p521 | 0.14.1 | Apache-2.0 OR MIT |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 |
| pbkdf2 | 0.13.0 | MIT OR Apache-2.0 |
| pin-project | 1.2.0 | Apache-2.0 OR MIT |
| pin-project-internal | 1.2.0 | Apache-2.0 OR MIT |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT |
| primefield | 0.14.0 | Apache-2.0 OR MIT |
| primeorder | 0.14.0 | Apache-2.0 OR MIT |
| proc-macro-error-attr3 | 3.1.1 | MIT OR Apache-2.0 |
| proc-macro-error3 | 3.1.1 | MIT OR Apache-2.0 |
| rand | 0.10.5 | MIT OR Apache-2.0 |
| redox_syscall | 0.5.18 | MIT |
| rust-embed | 8.14.0 | MIT |
| rust-embed-impl | 8.14.0 | MIT |
| rust-embed-utils | 8.14.0 | MIT |
| rustc-hash | 2.1.4 | Apache-2.0 OR MIT |
| salsa20 | 0.11.0 | MIT OR Apache-2.0 |
| same-file | 1.0.6 | Unlicense/MIT |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 |
| scrypt | 0.12.0 | MIT OR Apache-2.0 |
| sec1 | 0.8.1 | Apache-2.0 OR MIT |
| secrecy | 0.10.3 | Apache-2.0 OR MIT |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| sha3 | 0.12.0 | MIT OR Apache-2.0 |
| slab | 0.4.12 | MIT |
| smallvec | 1.16.6 | MIT OR Apache-2.0 |
| strsim | 0.11.1 | MIT |
| thiserror | 1.0.69 | MIT OR Apache-2.0 |
| thiserror | 2.0.21 | MIT OR Apache-2.0 |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 |
| tinystr | 0.8.5 | Unicode-3.0 |
| toml | 0.5.11 | MIT/Apache-2.0 |
| turboshake | 0.7.1 | MIT OR Apache-2.0 |
| type-map | 0.5.1 | MIT/Apache-2.0 |
| unic-langid | 0.9.6 | MIT OR Apache-2.0 |
| unic-langid-impl | 0.9.6 | MIT OR Apache-2.0 |
| walkdir | 2.5.1 | Unlicense/MIT |
| winapi-util | 0.1.11 | Unlicense OR MIT |
| wnaf | 0.14.1 | Apache-2.0 OR MIT |
| x-wing | 0.1.1 | Apache-2.0 OR MIT |
| x25519-dalek | 3.0.0 | BSD-3-Clause |
| zerofrom | 0.1.8 | Unicode-3.0 |
| zerovec | 0.11.9 | Unicode-3.0 |

## dev.11 native host dependencies
Pinned serde_json 1.0.157 (MIT OR Apache-2.0, serde-rs/json), itoa 1.0.19 (MIT OR Apache-2.0, dtolnay/itoa), zmij 1.0.23 (MIT, dtolnay/zmij). Cargo.lock pins 197 registry versions; OSV batch one pre-existing informational basic-toml 0.1.10 RUSTSEC-2026-0374, no new matches. Existing Qt Quick/Controls/Test SDK 6.12.0 dynamically linked locally; no redistribution. Full Qt provenance/advisory/license/distribution qualification pending. Selected public GC UI alpha token values from ref 31513cd3f, MIT. No full host integration claim.

## dev.37 direct use of getrandom
getrandom 0.4.4 (MIT OR Apache-2.0, https://github.com/rust-random/getrandom) is now a direct dependency of the command-line program, which uses it only to create random document identities. It was already locked through age and zip, so no package was added. OSV query on 2026-12-22 for all 197 locked registry packages: basic-toml 0.1.10: RUSTSEC-2026-0374.

## dev.46 file step dependency
Direct addition, Linux only: rustix 1.1.7, Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT, https://github.com/bytecodealliance/rustix, default features off, `std`, `fs` and `process` on. It offers `renameat2` with `RENAME_EXCHANGE`, extended attributes and `access` without unsafe code in this repository; the standard library has none of them. It brings linux-raw-sys 0.12.1 (same licenses, https://github.com/sunfishcode/linux-raw-sys) and errno 0.3.15 (MIT OR Apache-2.0, https://github.com/lambda-fairy/rust-errno), and needs libc 0.2.192 instead of 0.2.191. The manifests were read locally. This is not an upstream source review or a vulnerability clearance.

## dev.50 the module for web apps
`goreemark_web.wasm` is a binary that other apps ship. It is built without the features `programs` and `packages`, so signing, encryption, randomness and ZIP are not in it. What is in it was read from the file names in a build with debug information: 18 of the crates above, no new one, all usable under the MIT License. [web/NOTICES.txt](../web/NOTICES.txt) names them and goes with the module. Look again when a dependency changes.
