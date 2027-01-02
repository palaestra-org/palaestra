//! The compression of message bodies: every byte has its own code of 3 to 11
//! bits, the same for every message.
//!
//! Codes follow one another, the first bit in the lowest bit of the first byte,
//! and zeros fill the last byte. There is no length: a reader stops at the end
//! of the input, so the filling can add one byte, always `06`. The end of a
//! server message is marked inside the body, not here.

use std::fmt;

mod codes;

use codes::CODES;

/// The length of the longest code.
const LONGEST: u32 = 11;

/// For each value of the next 11 bits, the byte whose code they start with and
/// the length of that code; a length of 0 where they start with no code.
static LOOKUP: [(u8, u8); 1 << LONGEST] = lookup();

const fn lookup() -> [(u8, u8); 1 << LONGEST] {
    let mut table = [(0, 0); 1 << LONGEST];
    let mut byte = 0;
    while byte < CODES.len() {
        let length = CODES[byte].ilog2();
        let mut value = (CODES[byte] ^ (1 << length)) as usize;
        while value < table.len() {
            table[value] = (byte as u8, length as u8);
            value += 1 << length;
        }
        byte += 1;
    }
    table
}

/// The input holds bits that are the code of no byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownCode;

impl fmt::Display for UnknownCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("compressed data holds the code of no byte")
    }
}

impl std::error::Error for UnknownCode {}

/// The bytes compressed, the last byte filled with zeros.
pub fn compress(bytes: &[u8]) -> Vec<u8> {
    let mut compressed = Vec::with_capacity(bytes.len());
    // Bits waiting to fill a byte, the next to be sent lowest.
    let (mut bits, mut count) = (0_u32, 0);
    for &byte in bytes {
        let code = u32::from(CODES[usize::from(byte)]);
        let length = code.ilog2();
        bits |= (code ^ (1 << length)) << count;
        count += length;
        while count >= 8 {
            compressed.push(bits as u8);
            bits >>= 8;
            count -= 8;
        }
    }
    if count > 0 {
        compressed.push(bits as u8);
    }
    compressed
}

/// The bytes that the input holds. The filling of the last byte can add one,
/// always `06`, at the end. A code takes at least 3 bits, so the result is at
/// most 8/3 as long as the input.
pub fn decompress(compressed: &[u8]) -> Result<Vec<u8>, UnknownCode> {
    let mut bytes = Vec::new();
    let mut input = compressed.iter();
    // Bits read and not yet decoded, the next to decode lowest.
    let (mut bits, mut count) = (0_u32, 0);
    loop {
        while count < LONGEST {
            let Some(&next) = input.next() else { break };
            bits |= u32::from(next) << count;
            count += 8;
        }
        let (byte, length) = LOOKUP[bits as usize % LOOKUP.len()];
        let length = u32::from(length);
        if length == 0 && count >= LONGEST {
            return Err(UnknownCode);
        }
        // What the end of the input cut short is filling.
        if length == 0 || length > count {
            return Ok(bytes);
        }
        bytes.push(byte);
        bits >>= length;
        count -= length;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn codes_follow_one_another_low_bit_first() {
        // Act
        // 00 is 100 and 01 is 10100, in the order they are sent.
        let compressed = compress(&[0x00, 0x01]);

        // Assert
        assert_eq!(compressed, [0x29]);
    }

    #[test]
    fn codes_are_read_back_low_bit_first() {
        // Act
        let read = decompress(&[0x29]);

        // Assert
        assert_eq!(read, Ok(vec![0x00, 0x01]));
    }

    #[test]
    fn nothing_is_compressed_to_nothing() {
        // Act
        let compressed = compress(&[]);

        // Assert
        assert!(compressed.is_empty());
    }

    #[test]
    fn nothing_is_read_from_an_empty_input() {
        // Act
        let read = decompress(&[]);

        // Assert
        assert_eq!(read, Ok(Vec::new()));
    }

    #[test]
    fn filling_shorter_than_the_code_of_06_adds_nothing() {
        // Act
        // 00 twice, then 2 bits of filling.
        let read = decompress(&[0x09]);

        // Assert
        assert_eq!(read, Ok(vec![0x00, 0x00]));
    }

    #[test]
    fn the_shortest_code_gives_8_bytes_from_3() {
        // Act
        // 100 eight times: no input gives more for its length.
        let read = decompress(&[0x49, 0x92, 0x24]);

        // Assert
        assert_eq!(read, Ok(vec![0x00; 8]));
    }

    #[test]
    fn the_code_of_d5_is_11_bits_long() {
        // Act
        // 10111101101, then 5 bits of filling.
        let compressed = compress(&[0xd5]);

        // Assert
        assert_eq!(compressed, [0xbd, 0x05]);
    }

    #[test]
    fn the_filling_after_d5_is_read_as_06() {
        // Act
        let read = decompress(&[0xbd, 0x05]);

        // Assert
        assert_eq!(read, Ok(vec![0xd5, 0x06]));
    }

    #[test]
    fn the_bits_of_no_byte_are_refused() {
        // Act
        // 10111101100: d5 with its last bit changed.
        let result = decompress(&[0xbd, 0x01]);

        // Assert
        assert_eq!(result, Err(UnknownCode));
    }

    #[test]
    fn a_code_cut_short_by_the_end_of_the_input_is_left_out() {
        // Act
        let read = decompress(&[0x29, 0xbd]);

        // Assert
        assert_eq!(read, Ok(vec![0x00, 0x01]));
    }

    #[test]
    fn a_code_cut_where_it_looks_like_no_code_is_left_out() {
        // Act
        // 00 twice, then the first 10 bits of d5. With a zero after them,
        // they would be the bits of no byte.
        let read = decompress(&[0x49, 0x6f]);

        // Assert
        assert_eq!(read, Ok(vec![0x00, 0x00]));
    }

    #[test]
    fn one_value_of_11_bits_starts_with_no_code() {
        // Act
        // A code of a wrong length, or one that hides another, changes this.
        let unused = LOOKUP.iter().filter(|(_, length)| *length == 0).count();

        // Assert
        assert_eq!(unused, 1);
    }

    #[test]
    fn every_byte_is_read_back() {
        for byte in 0..=u8::MAX {
            // Act
            let read = decompress(&compress(&[byte])).unwrap();

            // Assert
            assert_eq!(read.first(), Some(&byte));
        }
    }

    proptest! {
        #[test]
        fn what_is_compressed_is_read_back(bytes in prop::collection::vec(any::<u8>(), 0..4000)) {
            // Act
            let read = decompress(&compress(&bytes)).unwrap();

            // Assert
            prop_assert!(read.starts_with(&bytes));
            // At most 7 bits of filling: one 06, whose code is five zeros.
            prop_assert!(matches!(read[bytes.len()..], [] | [0x06]));
        }

        #[test]
        fn no_input_panics_or_grows_past_its_bound(bytes in prop::collection::vec(any::<u8>(), 0..2000)) {
            // Act
            let result = decompress(&bytes);

            // Assert
            if let Ok(read) = result {
                prop_assert!(read.len() <= bytes.len() * 8 / 3);
            }
        }
    }
}
