//! Writing a stream.

use super::{LONG_LIST, NEAR, all_ones};

/// Writes a stream, each number in its shortest form. It takes what a reader
/// gives back: a value that does not fit its length loses its high bits.
#[derive(Default)]
pub struct BitWriter {
    bytes: Vec<u8>,
    /// Where the bit byte is, and how many of its bits are used.
    open: Option<(usize, u32)>,
}

impl BitWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub fn bit(&mut self, bit: bool) {
        let (place, used) = match self.open {
            Some((place, used)) if used < 8 => (place, used),
            _ => {
                self.bytes.push(0);
                (self.bytes.len() - 1, 0)
            }
        };
        self.bytes[place] |= u8::from(bit) << used;
        self.open = Some((place, used + 1));
    }

    pub fn bytes(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// `length` bits, lowest first; a length above 32 is taken as 32.
    pub fn bits(&mut self, length: u32, value: u32) {
        for position in 0..length.min(u32::BITS) {
            self.bit(value >> position & 1 != 0);
        }
    }

    pub fn mixed(&mut self, length: u32, value: u32) {
        let length = length.min(u32::BITS);
        self.bits(length % 8, value);
        for position in (length % 8..length).step_by(8) {
            self.bytes(&[(value >> position) as u8]);
        }
    }

    pub fn count(&mut self, value: u32) {
        self.bit(value == 0);
        if value == 0 {
            return;
        }
        let shifted = u64::from(value) + 1;
        let length = shifted.ilog2();
        for position in 0..length {
            self.bit(shifted >> position & 1 != 0);
            self.bit(position + 1 == length);
        }
    }

    pub fn split(&mut self, rest_bits: u32, value: u32) {
        for _ in 0..value.checked_shr(rest_bits).unwrap_or(0) {
            self.bit(true);
        }
        self.bit(false);
        self.bits(rest_bits, value);
    }

    /// The sign of a number written just before: none for zero.
    pub fn signed(&mut self, value: i64) {
        if value != 0 {
            self.bit(value < 0);
        }
    }

    /// `distance` is at least 1.
    pub fn step(&mut self, group: u32, distance: u32) {
        let mut rest = distance.saturating_sub(1);
        if group <= 1 {
            for _ in 0..rest {
                self.bit(false);
            }
            self.bit(true);
            return;
        }
        self.bit(rest == 0);
        if rest == 0 {
            return;
        }
        while rest >= all_ones(group) {
            self.bits(group, all_ones(group));
            rest -= all_ones(group);
        }
        self.bits(group, rest);
    }

    pub fn number(&mut self, length: u32, last: Option<u32>, value: u32) {
        let next = last.map_or(Some(0), |last| last.checked_add(1));
        if next == Some(value) {
            self.bit(true);
            return;
        }
        self.bit(false);
        if length == LONG_LIST {
            let further = match last {
                Some(last) => value.checked_sub(last),
                None => value.checked_add(1),
            };
            let near = further.filter(|&further| further <= all_ones(NEAR));
            self.bit(near.is_none());
            if let Some(further) = near {
                self.bits(NEAR, further);
                return;
            }
        }
        self.bits(length, value);
    }
}

#[cfg(test)]
mod tests {
    use crate::bits::written;

    #[test]
    fn a_negative_number_is_written_with_a_sign_bit_of_1() {
        // Act
        let bytes = written(|w| {
            w.signed(5);
            w.signed(-5);
        });

        // Assert
        assert_eq!(bytes, [0b10]);
    }

    #[test]
    fn nothing_written_gives_no_byte() {
        // Act
        // A value of no bits, and the sign of zero.
        let bytes = written(|w| {
            w.bits(0, 1);
            w.mixed(0, 1);
            w.signed(0);
        });

        // Assert
        assert!(bytes.is_empty());
    }

    #[test]
    fn one_bit_takes_a_whole_byte() {
        // Act
        let bytes = written(|w| w.bit(true));

        // Assert
        assert_eq!(bytes, [0x01]);
    }

    #[test]
    fn a_value_across_two_bytes_is_written_low_bits_first() {
        // Act
        let bytes = written(|w| w.bits(12, 0xcab));

        // Assert
        assert_eq!(bytes, [0xab, 0x0c]);
    }

    #[test]
    fn a_value_of_32_bits_is_written() {
        // Act
        let bits = written(|w| w.bits(32, 0x1234_5678));
        let mixed = written(|w| w.mixed(32, 0x1234_5678));

        // Assert
        assert_eq!(bits, [0x78, 0x56, 0x34, 0x12]);
        assert_eq!(mixed, [0x78, 0x56, 0x34, 0x12]);
    }

    #[test]
    fn a_length_past_32_is_written_as_32() {
        // Act
        let bits = written(|w| w.bits(33, u32::MAX));
        let mixed = written(|w| w.mixed(40, 0x1234_5678));

        // Assert
        assert_eq!(bits, [0xff; 4]);
        assert_eq!(mixed, [0x78, 0x56, 0x34, 0x12]);
    }

    #[test]
    fn the_largest_count_is_written() {
        // Act
        let bytes = written(|w| w.count(u32::MAX));

        // Assert
        assert_eq!(bytes, [0, 0, 0, 0, 0, 0, 0, 0, 0x01]);
    }

    #[test]
    fn a_full_group_of_a_step_is_followed_by_an_empty_one() {
        // Act
        // 0, then 7 and 0. A bit after them shows where they end.
        let bytes = written(|w| {
            w.step(3, 8);
            w.bit(true);
        });

        // Assert
        assert_eq!(bytes, [0b1000_1110]);
    }

    #[test]
    fn the_short_form_of_a_list_goes_up_to_15_further() {
        // Act
        let fifteen = written(|w| w.number(10, Some(0), 15));
        let sixteen = written(|w| w.number(10, Some(0), 16));

        // Assert
        assert_eq!(fifteen, [0b11_1100]);
        assert_eq!(sixteen, [0x42, 0x00]);
    }

    #[test]
    fn whole_bytes_leave_the_bit_byte_open() {
        // Act
        let bytes = written(|w| {
            w.bit(true);
            w.bytes(&0x0403_0201_u32.to_le_bytes());
            w.bit(true);
        });

        // Assert
        assert_eq!(bytes, [0b11, 1, 2, 3, 4]);
    }

    #[test]
    fn a_full_bit_byte_is_followed_by_one_at_the_end() {
        // Act
        let bytes = written(|w| {
            w.bits(8, 0xff);
            w.bytes(&[0xaa]);
            w.bit(true);
        });

        // Assert
        assert_eq!(bytes, [0xff, 0xaa, 0x01]);
    }

    #[test]
    fn mixed_writes_the_low_bits_first_then_whole_bytes() {
        // Act
        // 10 bits of 0x2a7: 2 bits of value 3, then the byte 0xa9.
        let bytes = written(|w| w.mixed(10, 0x2a7));

        // Assert
        assert_eq!(bytes, [0x03, 0xa9]);
    }

    #[test]
    fn a_count_is_written_as_worked_out_by_hand() {
        // Act
        // 1, then 0 followed by (value bit, stop bit) pairs.
        let zero = written(|w| w.count(0));
        let one = written(|w| w.count(1));
        let five = written(|w| w.count(5));

        // Assert
        assert_eq!(zero, [0b1]);
        assert_eq!(one, [0b100]);
        assert_eq!(five, [0b1_1000]);
    }

    #[test]
    fn a_split_is_written_as_worked_out_by_hand() {
        // Act
        // split(3) of 11: one 1, a 0, then 3.
        let bytes = written(|w| w.split(3, 11));

        // Assert
        assert_eq!(bytes, [0b0_1101]);
    }

    #[test]
    fn a_step_is_written_as_worked_out_by_hand() {
        // Act
        // step(1) is its own length; step(3) of 10 is 0, then 7 and 2.
        let one_by_one = written(|w| w.step(1, 3));
        let one_by_three = written(|w| w.step(3, 1));
        let ten_by_three = written(|w| w.step(3, 10));

        // Assert
        assert_eq!(one_by_one, [0b100]);
        assert_eq!(one_by_three, [0b1]);
        assert_eq!(ten_by_three, [0b010_1110]);
    }

    #[test]
    fn the_number_of_a_rising_list_is_written_in_three_forms() {
        // Act
        // The next one; up to 15 further, on lists of 10 bits; any number.
        let next = written(|w| w.number(10, None, 0));
        let further = written(|w| w.number(10, Some(0), 5));
        let any = written(|w| w.number(10, Some(5), 1023));
        let on_5_bits = written(|w| w.number(5, Some(0), 5));

        // Assert
        assert_eq!(next, [0b1]);
        assert_eq!(further, [0b01_0100]);
        assert_eq!(any, [0xfe, 0x0f]);
        assert_eq!(on_5_bits, [0b00_1010]);
    }
}
