use std::env;
use std::io::{self, Write};

use total_commander_ftp_password_recovery::TotalCommanderPasswordDecoder;

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let hex_arg = args.next();

    match hex_arg.as_deref() {
        None | Some("-h") | Some("--help") => {
            eprintln!(
                "Usage: tc-ftp-password-decode <hex-ciphertext>\n\
                 Decodes a Total Commander wcx_ftp.ini FTP password from hex (payload + 4-byte trailer)."
            );
            std::process::exit(if hex_arg.is_none() { 2 } else { 0 });
        }
        Some(hex) => {
            let mut decoder = TotalCommanderPasswordDecoder::new();
            let plain = match decoder.decrypt_password(hex) {
                Some(p) => p,
                None => {
                    eprintln!(
                        "Invalid ciphertext (expected even-length hex with > 4 bytes total)."
                    );
                    std::process::exit(3);
                }
            };

            let stdout = io::stdout();
            let mut stdout = stdout.lock();
            for &b in &plain {
                stdout.write_all(&[b])?;
            }
        }
    }

    Ok(())
}
