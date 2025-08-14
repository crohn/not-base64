//! A simple, dependency-free Base64 encoding library.
//!
//! `not_base64` is an educational, simple, dependency-free implementation of
//! Base64 encoding, written as a learning exercise. It is **not recommended for
//! production use**. For a battle-tested library, please use the
//! [base64](https://crates.io/crates/base64) crate instead.
//!
//! ## Quick Start
//!
//! The easiest way to use the library is with the `encode` function, which
//! takes a byte slice and returns an owned `String`.
//!
//! ```
//! let input = "Hello world! ☀️";
//! let encoded = not_base64::encode(input.as_bytes());
//! assert_eq!(encoded, "SGVsbG8gd29ybGQhIOKYgO+4jw==");
//! ```

const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";

const BASE64_INPUT_WORDS: usize = 3;

// The following masks are applied to each of the three input bytes twice, the
// first time as is and the second time inverted.
//
// ```txt
//           first   second
//          ------- --------
// byte 0     0xfc    0x03
// byte 1     0xf0    0x0f
// byte 2     0xc0    0x3f
// ```
//
const INPUT_0: u8 = 0xfc; // 0b1111_1100
const INPUT_1: u8 = 0xf0; // 0b1111_0000
const INPUT_2: u8 = 0xc0; // 0b1100_0000

/// Calculates the exact capacity needed to store an encoded Base64 string for
/// provided input.
///
/// The used formula is:
///
/// ```txt
///   (input len + 2) / 3 * 4
/// ```
///
/// By adding `2` to `len` we get an easy way to handle the trailing padding.
///
/// # Example
///
/// Please note that 1-byte input always maps to 2-bytes output.
///
/// ```txt
/// (1 + 2) / 3 * 4 -> 3 / 3 * 4 -> 1 * 4 -> AA==
/// (2 + 2) / 3 * 4 -> 4 / 3 * 4 -> 1 * 4 -> AAA=
/// (3 + 2) / 3 * 4 -> 5 / 3 * 4 -> 1 * 4 -> AAAA
/// (4 + 2) / 3 * 4 -> 6 / 3 * 4 -> 2 * 8 -> AAAAAA==
/// ```
pub fn calc_out_capacity(input: &[u8]) -> usize {
    (input.len() + 2) / 3 * 4
}

/// Encodes a byte slice into a pre-allocated output buffer.
///
/// This function processes the input in 3-bytes chunks and writes the
/// corresponding 4-bytes Base64 characters into `output` slice. This is a more
/// performant approach than re-allocating the output buffer on the fly.
///
/// # Panics
///
/// This function will panic if the `output` slice does not have enough
/// capacity. The required capacity must be at least
/// `(input.len() + 2) / 3 * 4` bytes, you can use [calc_out_capacity] for convenience.
///
/// # Example
///
/// ```
/// let input = b"f";
///
/// let capacity = not_base64::calc_out_capacity(input);
/// let mut output = vec![0u8; capacity];
///
/// not_base64::encode_bytes(input, &mut output);
///
/// assert_eq!(output, b"Zg==");
/// ```
pub fn encode_bytes(input: &[u8], output: &mut [u8]) {
    let mut i: usize = 0;
    let mut chunks = input.chunks_exact(BASE64_INPUT_WORDS);

    for chunk in &mut chunks {
        // re-pack input (3x 8-bit bytes) into output (4x 6-bit indices).
        output[i] = ALPHABET[((chunk[0] & INPUT_0) >> 2) as usize];
        output[i + 1] =
            ALPHABET[(((chunk[0] & !INPUT_0) << 4) | ((chunk[1] & INPUT_1) >> 4)) as usize];
        output[i + 2] =
            ALPHABET[(((chunk[1] & !INPUT_1) << 2) | ((chunk[2] & INPUT_2) >> 6)) as usize];
        output[i + 3] = ALPHABET[(chunk[2] & !INPUT_2) as usize];
        i += 4;
    }

    let padding = ALPHABET[ALPHABET.len() - 1];
    match chunks.remainder() {
        [b0, b1] => {
            output[i] = ALPHABET[((b0 & INPUT_0) >> 2) as usize];
            output[i + 1] = ALPHABET[(((b0 & !INPUT_0) << 4) | ((b1 & INPUT_1) >> 4)) as usize];
            output[i + 2] = ALPHABET[((b1 & !INPUT_1) << 2) as usize];
            output[i + 3] = padding;
        }
        [b0] => {
            output[i] = ALPHABET[((b0 & INPUT_0) >> 2) as usize];
            output[i + 1] = ALPHABET[((b0 & !INPUT_0) << 4) as usize];
            output[i + 2] = padding;
            output[i + 3] = padding;
        }
        [] => {}
        _ => unreachable!("base64 chunks are visited in groups of 3 bytes"),
    }
}

/// Encodes the provided byte slice into a [String].
///
/// # Example
///
/// ```
/// let input = b"f";
///
/// let encoded = not_base64::encode(input);
///
/// assert_eq!(encoded, "Zg==");
/// ```
pub fn encode(input: &[u8]) -> String {
    let output_len = calc_out_capacity(input);
    let mut buf = vec![0u8; output_len];
    encode_bytes(input, &mut buf);
    String::from_utf8(buf).expect("base64 charset is UTF-8 safe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_should_cover_rfc_tests() {
        let cases = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];

        for (input, expected) in cases {
            assert_eq!(encode(input.as_bytes()), expected);
        }
    }

    #[test]
    fn encode_bytes_mutates_output_buffer() {
        let input = "foobar".as_bytes();
        let capacity = calc_out_capacity(input);
        let mut output = vec![0u8; capacity];
        encode_bytes(input, &mut output);
        assert_eq!(output, b"Zm9vYmFy");
    }

    #[test]
    #[should_panic]
    fn encode_bytes_should_panic_on_small_buffer() {
        let input = b"foobar";
        let mut small_buf = vec![0u8; 4];
        encode_bytes(input, &mut small_buf);
    }

    #[test]
    fn calc_out_capacity_computes_exact_output_buffer_capacity() {
        assert_eq!(calc_out_capacity(b"f"), 4);
        assert_eq!(calc_out_capacity(b"fo"), 4);
        assert_eq!(calc_out_capacity(b"foo"), 4);
        assert_eq!(calc_out_capacity(b"foob"), 8);
    }
}
