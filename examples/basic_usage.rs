//! Run from the repository root:
//!
//! ```text
//! cargo run --example basic_usage
//! ```

use total_commander_ftp_password_recovery::TotalCommanderPasswordDecoder;

fn main() {
    let cipher_hex = "00112233445566778899aabbccddeeff";

    let mut decoder = TotalCommanderPasswordDecoder::new();
    let plain = decoder.decrypt_password(cipher_hex).unwrap_or_else(|| {
        eprintln!("Decode failed.");
        std::process::exit(1);
    });

    let latin1: String = plain.iter().map(|&b| char::from(b)).collect();
    println!("{latin1}");

    print!("hex: ");
    for b in &plain {
        print!("{b:02x}");
    }
    println!();
}
