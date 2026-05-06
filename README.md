# Total Commander FTP password recovery (Rust)

[![Crates.io](https://img.shields.io/crates/v/total-commander-ftp-password-recovery)](https://crates.io/crates/total-commander-ftp-password-recovery)
[![docs.rs](https://docs.rs/total-commander-ftp-password-recovery/badge.svg)](https://docs.rs/total-commander-ftp-password-recovery)
[![MSRV](https://img.shields.io/badge/rustc-1.70+-orange?logo=rust)](https://github.com/PELock/Total-Commander-FTP-Password-Recovery-Rust)
[![License](https://img.shields.io/github/license/PELock/Total-Commander-FTP-Password-Recovery-Rust)](https://github.com/PELock/Total-Commander-FTP-Password-Recovery-Rust/blob/main/LICENSE)
[![GitHub](https://img.shields.io/badge/source-GitHub-181717?logo=github)](https://github.com/PELock/Total-Commander-FTP-Password-Recovery-Rust)

[Total Commander](https://www.ghisler.com/) (formerly known as ~~Windows Commander~~) is a classic file manager for Windows, Windows CE, Windows Phone, and now also Android.

Total Commander has a built-in FTP/FXP client and it keeps the FTP logins and encrypted passwords in **wcx_ftp.ini** configuration file.

![Total Commander FTP Password Recovery Tool](https://www.pelock.com/img/en/products/total-commander-ftp-password-recovery/total-commander-ftp-password-recovery.png "Total Commander FTP Password Recovery Tool")

I have [reverse engineered](https://www.pelock.com/services) and recreated the password decoding algorithm years ago.

It was made available by me to another [FlashFXP](https://www.flashfxp.com/) software to import FTP connection profiles from Total Commander.

I give you source codes for both the original assembly decoding algorithm and a Rust implementation of this algorithm.

## Total Commander Online Password Decoder

You can either use one of the provided source codes or use my own online implementation to make things faster:

[https://www.pelock.com/products/total-commander-ftp-password-recovery](https://www.pelock.com/products/total-commander-ftp-password-recovery)

## Requirements

- **Rust** toolchain **1.70+** (stable recommended).
- [Cargo](https://doc.rust-lang.org/cargo/) (included with Rust) to build the crate or install the CLI.

## Installation

Add the library to your project:

```bash
cargo add total-commander-ftp-password-recovery
```

Or clone this repository and build from source.

## Usage (library)

```rust
use total_commander_ftp_password_recovery::TotalCommanderPasswordDecoder;

let cipher_hex = "00112233445566778899aabbccddeeff";

let mut decoder = TotalCommanderPasswordDecoder::new();
let plain = decoder.decrypt_password(cipher_hex).expect(
    "Invalid ciphertext (bad hex, odd length, or too short).",
);

// Decoded bytes as Vec<u8>; display as Latin-1-ish chars or hex:
let latin1: String = plain.iter().map(|&b| char::from(b)).collect();
println!("{latin1}");

print!("hex: ");
for b in &plain {
    print!("{b:02x}");
}
println!();
```

`decrypt_password()` accepts flexible hex input: ASCII case is ignored and whitespace between byte pairs is allowed (useful when pasting from an `.ini` file).

## CLI

The crate ships a small helper binary:

```bash
cargo install total-commander-ftp-password-recovery --locked
tc-ftp-password-decode 00112233445566778899aabbccddeeff
```

From a git checkout (without installing globally), run:

```bash
cargo run --locked --bin tc-ftp-password-decode -- 00112233445566778899aabbccddeeff
```

## Examples

- `examples/basic_usage.rs` — minimal decrypt example (`cargo run --example basic_usage`).

## Tests

```bash
cargo test
```

## References

- [Total Commander FTP Password Recovery (article / online tool)](https://www.pelock.com/products/total-commander-ftp-password-recovery)
- [Source code recovery / reverse engineering services](https://www.pelock.com/services)

## Author

Bartosz Wójcik

- Visit my site at — [https://www.pelock.com](https://www.pelock.com)
- X — [https://x.com/PELock](https://x.com/PELock)
- GitHub — [https://github.com/PELock](https://github.com/PELock)

