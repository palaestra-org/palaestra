//! The compression of message bodies: every byte has its own code of 3 to 11
//! bits, the same for every message.
//!
//! Codes follow one another, the first bit in the lowest bit of the first byte,
//! and zeros fill the last byte. There is no length: a reader stops at the end
//! of the input, so the filling can add one byte, always `06`. The end of a
//! server message is marked inside the body, not here.

use std::fmt;

/// The code of each byte, in the order of the bytes. The bits under the highest
/// set one are the code, the first sent lowest.
const CODES: [u16; 256] = [
    0x009, 0x025, 0x05b, 0x06b, 0x05f, 0x053, 0x020, 0x05c, 0x0f5, 0x0c6, 0x0b0, 0x1a7, 0x143,
    0x14b, 0x1dd, 0x0da, 0x0c4, 0x092, 0x1a6, 0x172, 0x37f, 0x3d7, 0x0c8, 0x1f2, 0x12a, 0x20f,
    0x1f7, 0x170, 0x196, 0x168, 0x106, 0x163, 0x04a, 0x2bb, 0x0f4, 0x27f, 0x3c3, 0x22d, 0x37b,
    0x223, 0x2c7, 0x32c, 0x3ac, 0x2e2, 0x1bc, 0x207, 0x2cb, 0x335, 0x082, 0x08c, 0x1af, 0x12f,
    0x13b, 0x13a, 0x132, 0x1b2, 0x13d, 0x150, 0x337, 0x25d, 0x3cb, 0x28f, 0x136, 0x187, 0x0fa,
    0x10d, 0x1cf, 0x152, 0x098, 0x110, 0x20b, 0x2ef, 0x1d4, 0x373, 0x3c7, 0x27c, 0x255, 0x3ff,
    0x0c2, 0x0ee, 0x138, 0x290, 0x283, 0x390, 0x23e, 0x276, 0x366, 0x3b4, 0x3e7, 0x32e, 0x3b8,
    0x2c3, 0x2ad, 0x288, 0x354, 0x1ba, 0x197, 0x158, 0x347, 0x32d, 0x128, 0x33e, 0x122, 0x35d,
    0x1d0, 0x37c, 0x657, 0x23c, 0x103, 0x2fb, 0x3f3, 0x24f, 0x1ea, 0x3be, 0x2ff, 0x2e7, 0x39d,
    0x43f, 0x28b, 0x35e, 0x1f8, 0x3d6, 0x3fe, 0x34d, 0x2bf, 0x233, 0x162, 0x115, 0x064, 0x195,
    0x1e3, 0x1fd, 0x1d2, 0x234, 0x24d, 0x2bd, 0x117, 0x2ae, 0x334, 0x2de, 0x194, 0x26a, 0x1b7,
    0x2b3, 0x36f, 0x36c, 0x36a, 0x3a2, 0x26d, 0x457, 0x2b8, 0x2f0, 0x31d, 0x376, 0x235, 0x3e6,
    0x38b, 0x3a8, 0x2a8, 0x267, 0x1b6, 0x314, 0x29a, 0x577, 0x3de, 0x677, 0x3f0, 0x447, 0x3aa,
    0x7bd, 0x2f3, 0x63f, 0x2a2, 0x237, 0x2ac, 0x2b4, 0x1ed, 0x383, 0x22c, 0x204, 0x2aa, 0x3ad,
    0x1ec, 0x323, 0x3fb, 0x304, 0x388, 0x2be, 0x2d7, 0x3bf, 0x30f, 0x178, 0x0cc, 0x19e, 0x11e,
    0x357, 0x11a, 0x22e, 0x2d6, 0x36d, 0x1d8, 0x3fc, 0x74f, 0x647, 0x27b, 0x216, 0x39a, 0x21d,
    0x33f, 0x26c, 0x2b5, 0x33c, 0x54f, 0xdbd, 0x386, 0x214, 0x1d5, 0x316, 0x777, 0x266, 0x355,
    0x2e6, 0x38f, 0x108, 0x127, 0x3b5, 0x29d, 0x2fe, 0x37d, 0x477, 0x254, 0x27d, 0x367, 0x25e,
    0x286, 0x2fc, 0x3b3, 0x3e2, 0x307, 0x184, 0x1cd, 0x333, 0x3ae, 0x3bb, 0x3ef, 0x273, 0x30b,
    0x1e8, 0x156, 0x26f, 0x1f6, 0x126, 0x17e, 0x18d, 0x1a3, 0x04e,
];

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

    /// The bytes `00` to `ff` in order, compressed. 2 bits of filling end them.
    const EVERY_BYTE: [u8; 273] = [
        0x29, 0xdb, 0xfa, 0x4d, 0x80, 0xab, 0x1b, 0x61, 0xa7, 0x43, 0x4b, 0xdd, 0x5a, 0xa2, 0xc4,
        0x54, 0xee, 0xef, 0x75, 0xa4, 0xbc, 0xca, 0x83, 0x7b, 0x38, 0x4b, 0x34, 0x83, 0x31, 0x65,
        0x17, 0xfd, 0xcf, 0xf0, 0x16, 0x7b, 0x47, 0x1c, 0x63, 0xc9, 0x5a, 0x1c, 0xef, 0x81, 0x65,
        0x35, 0x05, 0x8c, 0xd7, 0x97, 0x1d, 0x1d, 0x19, 0xd9, 0x1e, 0xa8, 0x9b, 0x5d, 0x96, 0x3f,
        0xb2, 0x39, 0xd4, 0x37, 0x3c, 0x4b, 0x61, 0x20, 0x16, 0xbc, 0xa3, 0x9e, 0x7b, 0x9c, 0x4f,
        0x95, 0xff, 0x42, 0x37, 0x0e, 0xa4, 0x41, 0x90, 0x7d, 0xd8, 0x31, 0x4b, 0xfb, 0xbc, 0x4b,
        0xdc, 0xc3, 0x5a, 0x21, 0xa2, 0xaa, 0x7b, 0x89, 0x75, 0xb4, 0x25, 0x8a, 0x4f, 0x91, 0xae,
        0xd0, 0x7c, 0xaf, 0xe4, 0x31, 0xb0, 0x6f, 0xfe, 0x13, 0x75, 0xdf, 0xff, 0xce, 0x75, 0xfe,
        0x61, 0x91, 0x57, 0x7c, 0xeb, 0xfe, 0x9b, 0xfe, 0x9a, 0x21, 0x56, 0x41, 0x56, 0x8e, 0xf7,
        0x4b, 0xd3, 0x68, 0xd2, 0xeb, 0xc2, 0x15, 0x4d, 0x6f, 0x94, 0x6a, 0x6e, 0x67, 0xbd, 0x65,
        0xab, 0x56, 0x74, 0x9b, 0x2b, 0x70, 0xc1, 0xeb, 0x68, 0xb7, 0x86, 0xf9, 0xc5, 0xa8, 0x51,
        0x9d, 0xb1, 0xa5, 0xa8, 0xe9, 0x2e, 0xef, 0x77, 0xc2, 0x3f, 0x42, 0x75, 0xef, 0xf3, 0x7e,
        0x14, 0x75, 0x83, 0x15, 0xad, 0xf6, 0xc1, 0x2c, 0x08, 0xa8, 0x6a, 0xcd, 0x3e, 0x72, 0x3f,
        0x41, 0xc4, 0xbe, 0xae, 0xfd, 0x7e, 0x88, 0xc7, 0xf4, 0xf4, 0xb8, 0xaa, 0xe1, 0xc2, 0x5a,
        0x5b, 0x6c, 0xfe, 0x4f, 0x1f, 0xb9, 0xc7, 0x82, 0xe6, 0x0e, 0x3f, 0xd9, 0xd4, 0xe2, 0xf9,
        0x54, 0x6f, 0x0d, 0x53, 0xa8, 0xb6, 0x78, 0xb7, 0x99, 0xaa, 0xe6, 0x1e, 0x23, 0x9c, 0xd4,
        0xee, 0xe4, 0xaf, 0xef, 0x1d, 0x54, 0xfa, 0x9c, 0xf5, 0x62, 0x88, 0xdf, 0x6c, 0xf1, 0x07,
        0x09, 0x9b, 0x67, 0xba, 0xde, 0xfd, 0x7e, 0xce, 0x42, 0x74, 0xab, 0x37, 0xf6, 0x26, 0x7e,
        0x8d, 0xa3, 0x0e,
    ];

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
    fn the_bytes_00_to_ff_in_order_give_these_bytes() {
        // Arrange
        let bytes: Vec<u8> = (0..=u8::MAX).collect();

        // Act
        let compressed = compress(&bytes);

        // Assert
        assert_eq!(compressed, EVERY_BYTE);
    }

    #[test]
    fn these_bytes_are_read_as_00_to_ff() {
        // Act
        let read = decompress(&EVERY_BYTE);

        // Assert
        assert_eq!(read, Ok((0..=u8::MAX).collect()));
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
