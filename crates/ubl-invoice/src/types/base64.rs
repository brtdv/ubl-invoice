//! Base64, the encoding of embedded binary content in XML.
//!
//! The crate needs exactly two operations on a fixed alphabet, which is too
//! little to justify a dependency in a library that otherwise has four.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const PADDING: u8 = b'=';

/// Encodes bytes with the standard alphabet and padding.
pub(crate) fn encode(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |group, (index, byte)| {
                group | (u32::from(*byte) << (16 - 8 * index))
            });
        // A chunk of n bytes fills n + 1 characters; the rest is padding.
        for position in 0..4 {
            if position <= chunk.len() {
                let index = (group >> (18 - 6 * position)) & 0x3F;
                encoded.push(char::from(ALPHABET[index as usize]));
            } else {
                encoded.push(char::from(PADDING));
            }
        }
    }
    encoded
}

/// Decodes Base64 text, or returns `None` when it holds a character outside
/// the alphabet or stops in the middle of a byte.
///
/// Whitespace is skipped: `xsd:base64Binary` allows it, and documents in the
/// wild wrap long attachments over many lines.
pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
    let mut decoded = Vec::with_capacity(text.len() / 4 * 3);
    let mut buffer = 0_u32;
    let mut bits = 0_u32;

    for byte in text.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        if byte == PADDING {
            break;
        }
        let value = ALPHABET.iter().position(|symbol| *symbol == byte)?;
        buffer = (buffer << 6) | u32::try_from(value).ok()?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            decoded.push(u8::try_from((buffer >> bits) & 0xFF).ok()?);
        }
    }

    // Six leftover bits mean a lone character, which cannot encode a byte.
    (bits < 6).then_some(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_pads_a_single_byte_with_two_characters() {
        assert_eq!(encode(b"M"), "TQ==");
    }

    #[test]
    fn encode_pads_two_bytes_with_one_character() {
        assert_eq!(encode(b"Ma"), "TWE=");
    }

    #[test]
    fn encode_needs_no_padding_for_three_bytes() {
        assert_eq!(encode(b"Man"), "TWFu");
    }

    #[test]
    fn encode_returns_an_empty_string_for_no_bytes() {
        assert_eq!(encode(b""), "");
    }

    #[test]
    fn decode_reverses_encode() {
        let bytes: Vec<u8> = (0..=255).collect();

        assert_eq!(decode(&encode(&bytes)), Some(bytes));
    }

    #[test]
    fn decode_skips_line_breaks() {
        assert_eq!(decode("TW\n  Fu"), Some(b"Man".to_vec()));
    }

    #[test]
    fn decode_returns_none_for_a_character_outside_the_alphabet() {
        assert_eq!(decode("TW!u"), None);
    }

    #[test]
    fn decode_returns_none_when_the_text_stops_inside_a_byte() {
        assert_eq!(decode("TWFuT"), None);
    }
}
