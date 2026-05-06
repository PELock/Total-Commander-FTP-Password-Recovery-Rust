//! Total Commander FTP password decoder (wcx_ftp.ini stored form).
//!
//! Port of the reverse-engineered algorithm; checksum validation present in
//! Total Commander is not implemented here—invalid or tampered ciphertext may
//! still yield a byte sequence result.

const LCG_MUL: u64 = 0x8088405;

/// Decodes Total Commander FTP password ciphertext from hex (payload + 4-byte trailer).
#[derive(Debug, Default, Clone)]
pub struct TotalCommanderPasswordDecoder {
    random_seed: u32,
}

impl TotalCommanderPasswordDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses hex bytes from `str`. Returns [`None`] on invalid hex, odd length, or empty input.
    pub fn hex_string_to_byte_array(s: &str) -> Option<Vec<u8>> {
        let lowered = s.to_ascii_lowercase();
        let len = lowered.len();
        if len == 0 || (len & 1) != 0 {
            return None;
        }
        let mut out = Vec::with_capacity(len / 2);
        let bytes = lowered.as_bytes();
        for chunk in bytes.chunks_exact(2) {
            let hi = hex_nibble(chunk[0])?;
            let lo = hex_nibble(chunk[1])?;
            out.push((hi << 4) | lo);
        }
        Some(out)
    }

    pub fn seed_prng(&mut self, seed: u32) {
        self.random_seed = seed;
    }

    fn next_rand_max(&mut self, n_max: u32) -> u32 {
        let mut s = u64::from(self.random_seed);
        self.random_seed = ((s.wrapping_mul(LCG_MUL).wrapping_add(1)) & 0xffff_ffff) as u32;
        s = u64::from(self.random_seed);
        let product = s.wrapping_mul(u64::from(n_max));
        ((product >> 32) & 0xffff_ffff) as u32
    }

    #[must_use]
    pub fn rol8(value: u8, counter: u32) -> u8 {
        let c = counter & 7;
        value.rotate_left(c)
    }

    /// Decrypts hex ciphertext. Whitespace between byte pairs is ignored; hex letter case is ignored.
    pub fn decrypt_password(&mut self, password_hex: &str) -> Option<Vec<u8>> {
        let normalized: String = password_hex
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();

        let mut buf = Self::hex_string_to_byte_array(&normalized)?;
        let mut password_length = buf.len();

        if password_length <= 4 {
            return None;
        }

        password_length -= 4;

        self.seed_prng(849_521);

        for b in buf.iter_mut().take(password_length) {
            *b = Self::rol8(*b, self.next_rand_max(8));
        }

        self.seed_prng(12_345);

        for _ in 0..256 {
            let x = self.next_rand_max(password_length as u32) as usize;
            let y = self.next_rand_max(password_length as u32) as usize;
            buf.swap(x, y);
        }

        self.seed_prng(42_340);

        for b in buf.iter_mut().take(password_length) {
            *b ^= self.next_rand_max(256) as u8;
        }

        self.seed_prng(54_321);

        for b in buf.iter_mut().take(password_length) {
            *b = b.wrapping_sub(self.next_rand_max(256) as u8);
        }

        buf.truncate(password_length);
        Some(buf)
    }
}

fn hex_nibble(cc: u8) -> Option<u8> {
    match cc {
        b'0'..=b'9' => Some(cc - b'0'),
        b'a'..=b'f' => Some(cc - b'a' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_to_vec(hex: &str) -> Vec<u8> {
        TotalCommanderPasswordDecoder::hex_string_to_byte_array(hex).unwrap()
    }

    #[test]
    fn decrypt_password_golden_vector() {
        let mut decoder = TotalCommanderPasswordDecoder::new();
        let cipher_hex = "00112233445566778899aabbccddeeff";
        let expected = hex_to_vec("fdf3b350e9b8c5fbe82d478d");
        let got = decoder.decrypt_password(cipher_hex).unwrap();
        assert_eq!(got, expected);
    }

    #[test]
    fn decrypt_password_ignores_whitespace_and_case() {
        let spaced = "00 11 22 33 44 55 66 77 88 99 aa bb cc dd ee ff";
        let expected = hex_to_vec("fdf3b350e9b8c5fbe82d478d");
        let mut decoder = TotalCommanderPasswordDecoder::new();
        let got = decoder.decrypt_password(spaced).unwrap();
        assert_eq!(got, expected);
    }

    #[test]
    fn decrypt_password_rejects_too_short_payload() {
        let mut decoder = TotalCommanderPasswordDecoder::new();
        assert!(decoder.decrypt_password("00112233").is_none());
    }

    #[test]
    fn decrypt_password_rejects_invalid_hex() {
        let mut decoder = TotalCommanderPasswordDecoder::new();
        assert!(decoder
            .decrypt_password("00112233445566778899aabbccddeefg")
            .is_none());
    }

    #[test]
    fn hex_string_to_byte_array() {
        assert_eq!(
            TotalCommanderPasswordDecoder::hex_string_to_byte_array("4142"),
            Some(vec![0x41, 0x42])
        );
        assert!(TotalCommanderPasswordDecoder::hex_string_to_byte_array("414").is_none());
        assert!(TotalCommanderPasswordDecoder::hex_string_to_byte_array("41ag").is_none());
    }

    #[test]
    fn rol8() {
        assert_eq!(TotalCommanderPasswordDecoder::rol8(0xab, 0), 0xab);
        assert_eq!(TotalCommanderPasswordDecoder::rol8(0xab, 1), 0x57);
        assert_eq!(TotalCommanderPasswordDecoder::rol8(0xab, 8), 0xab);
    }
}
