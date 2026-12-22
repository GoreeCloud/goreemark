# Dependency provenance and review

| Document control | Value |
| --- | --- |
| Internal document revision | rev.4 |
| External document version | 0.1.0 (draft) |
| Last edited | 2026-12-13T10:18:01+00:00 |

Cargo.lock pins crates.io registry checksums. Local package manifests inspected:
- pulldown-cmark 0.13.6 and pulldown-cmark-escape 0.11.0 — MIT; https://github.com/raphlinus/pulldown-cmark
- bitflags 2.13.2 — MIT OR Apache-2.0; https://github.com/bitflags/bitflags
- memchr 2.8.4 — Unlicense OR MIT; https://github.com/BurntSushi/memchr
- unicase 2.10.0 — MIT OR Apache-2.0; https://github.com/seanmonstar/unicase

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
