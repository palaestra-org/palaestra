//! Reading a stream.

use super::{BitError, LONG_LIST, NEAR, all_ones};

/// Reads a stream. Its `Debug` is not derived, since the bytes may hold what a
/// player typed.
pub struct BitReader<'a> {
    rest: &'a [u8],
    /// The bits of the bit byte not read yet, the next lowest.
    held: u8,
    left: u32,
}

impl<'a> BitReader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            rest: bytes,
            held: 0,
            left: 0,
        }
    }

    pub fn bit(&mut self) -> Result<bool, BitError> {
        if self.left == 0 {
            self.held = self.byte()?;
            self.left = 8;
        }
        let bit = self.held & 1 != 0;
        self.held >>= 1;
        self.left -= 1;
        Ok(bit)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], BitError> {
        let (bytes, rest) = self.rest.split_first_chunk().ok_or(BitError::Truncated)?;
        self.rest = rest;
        Ok(*bytes)
    }

    pub fn byte(&mut self) -> Result<u8, BitError> {
        Ok(self.array::<1>()?[0])
    }

    pub fn u16(&mut self) -> Result<u16, BitError> {
        self.array().map(u16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Result<u32, BitError> {
        self.array().map(u32::from_le_bytes)
    }

    /// The bytes up to the next zero, which is read and left out.
    pub fn text(&mut self) -> Result<&'a [u8], BitError> {
        let end = self.rest.iter().position(|&byte| byte == 0);
        let end = end.ok_or(BitError::Truncated)?;
        let text = &self.rest[..end];
        self.rest = &self.rest[end + 1..];
        Ok(text)
    }

    /// `length` bits, lowest first; at most 32.
    pub fn bits(&mut self, length: u32) -> Result<u32, BitError> {
        if length > u32::BITS {
            return Err(BitError::TooLarge);
        }
        let mut value = 0;
        for position in 0..length {
            value |= u32::from(self.bit()?) << position;
        }
        Ok(value)
    }

    /// The `length % 8` lowest bits as bits, then the rest as whole bytes.
    pub fn mixed(&mut self, length: u32) -> Result<u32, BitError> {
        if length > u32::BITS {
            return Err(BitError::TooLarge);
        }
        let mut value = self.bits(length % 8)?;
        for position in (length % 8..length).step_by(8) {
            value |= u32::from(self.byte()?) << position;
        }
        Ok(value)
    }

    /// A number that takes fewer bits the smaller it is.
    pub fn count(&mut self) -> Result<u32, BitError> {
        if self.bit()? {
            return Ok(0);
        }
        let mut value = 0_u64;
        for position in 0..u32::BITS {
            value |= u64::from(self.bit()?) << position;
            if self.bit()? {
                let count = (2 << position) + value - 1;
                return u32::try_from(count).map_err(|_| BitError::TooLarge);
            }
        }
        Err(BitError::TooLarge)
    }

    /// A number as the ones of its quotient by 2^`rest_bits`, a zero, then its
    /// remainder on `rest_bits` bits.
    pub fn split(&mut self, rest_bits: u32) -> Result<u32, BitError> {
        let mut quotient = 0_u64;
        while self.bit()? {
            quotient += 1;
        }
        let rest = u64::from(self.bits(rest_bits)?);
        let value = quotient.checked_shl(rest_bits).map(|high| high + rest);
        value
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(BitError::TooLarge)
    }

    /// The sign of a number read just before: none for zero.
    pub fn signed(&mut self, magnitude: u32) -> Result<i64, BitError> {
        let negative = magnitude != 0 && self.bit()?;
        let magnitude = i64::from(magnitude);
        Ok(if negative { -magnitude } else { magnitude })
    }

    /// The distance to the next changed field, at least 1. With a group of 1
    /// bit, it is the number of bits up to the first 1.
    pub fn step(&mut self, group: u32) -> Result<u32, BitError> {
        if group <= 1 {
            let mut distance = 1_u32;
            while !self.bit()? {
                distance = distance.checked_add(1).ok_or(BitError::TooLarge)?;
            }
            return Ok(distance);
        }
        let mut distance = 1_u32;
        if self.bit()? {
            return Ok(distance);
        }
        // Groups add up while they are all ones.
        loop {
            let part = self.bits(group)?;
            distance = distance.checked_add(part).ok_or(BitError::TooLarge)?;
            if part != all_ones(group) {
                return Ok(distance);
            }
        }
    }

    /// The next number of a rising list; `last` is `None` at its start.
    pub fn number(&mut self, length: u32, last: Option<u32>) -> Result<u32, BitError> {
        let next = last.map_or(Some(0), |last| last.checked_add(1));
        if self.bit()? {
            return next.ok_or(BitError::TooLarge);
        }
        if length == LONG_LIST && !self.bit()? {
            let further = self.bits(NEAR)?;
            // The start of a list counts as -1.
            let value = last.map_or(further.checked_sub(1), |last| last.checked_add(further));
            return value.ok_or(BitError::TooLarge);
        }
        self.bits(length)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_and_whole_bytes_are_read_from_the_same_stream() {
        // Arrange
        let mut reader = BitReader::new(&[0b11, 1, 2, 3, 4]);

        // Act
        let first = reader.bit();
        let number = reader.u32();
        let second = reader.bit();
        let past_the_end = reader.byte();

        // Assert
        assert_eq!(first, Ok(true));
        assert_eq!(number, Ok(0x0403_0201));
        assert_eq!(second, Ok(true));
        assert_eq!(past_the_end, Err(BitError::Truncated));
    }

    #[test]
    fn mixed_reads_the_low_bits_first_then_whole_bytes() {
        // Arrange
        let mut reader = BitReader::new(&[0x03, 0xa9]);

        // Act
        let number = reader.mixed(10);

        // Assert
        assert_eq!(number, Ok(0x2a7));
    }

    #[test]
    fn a_count_is_read_as_worked_out_by_hand() {
        // Arrange
        let mut reader = BitReader::new(&[0b1_1000]);

        // Act
        let number = reader.count();

        // Assert
        assert_eq!(number, Ok(5));
    }

    #[test]
    fn a_split_is_read_as_worked_out_by_hand() {
        // Arrange
        let mut reader = BitReader::new(&[0b0_1101]);

        // Act
        let number = reader.split(3);

        // Assert
        assert_eq!(number, Ok(11));
    }

    #[test]
    fn a_step_is_read_as_worked_out_by_hand() {
        // Arrange
        let mut reader = BitReader::new(&[0b010_1110]);

        // Act
        let number = reader.step(3);

        // Assert
        assert_eq!(number, Ok(10));
    }

    #[test]
    fn a_first_group_of_0_also_means_1() {
        // Arrange
        let mut reader = BitReader::new(&[0]);

        // Act
        let number = reader.step(3);

        // Assert
        assert_eq!(number, Ok(1));
    }

    #[test]
    fn the_number_of_a_rising_list_is_read_from_its_forms() {
        // Arrange
        let mut further = BitReader::new(&[0b01_0100]);
        let mut any = BitReader::new(&[0xfe, 0x0f]);

        // Act
        let five = further.number(10, Some(0));
        let largest = any.number(10, Some(5));

        // Assert
        assert_eq!(five, Ok(5));
        assert_eq!(largest, Ok(1023));
    }

    #[test]
    fn a_number_that_does_not_fit_is_refused() {
        // Arrange
        // A count of more than 32 value bits, and 40 ones on a split of 31.
        let mut count = [0xaa; 11];
        count[0] = 0;
        let split = [0xff, 0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0];

        // Act
        let counted = BitReader::new(&count).count();
        let splitted = BitReader::new(&split).split(31);

        // Assert
        assert_eq!(counted, Err(BitError::TooLarge));
        assert_eq!(splitted, Err(BitError::TooLarge));
    }

    #[test]
    fn a_text_ends_at_its_zero() {
        // Arrange
        let mut reader = BitReader::new(b"say\0x");

        // Act
        let text = reader.text();
        let without_a_zero = reader.text();

        // Assert
        assert_eq!(text, Ok(&b"say"[..]));
        assert_eq!(without_a_zero, Err(BitError::Truncated));
    }

    #[test]
    fn nothing_is_read_from_an_empty_stream() {
        // Arrange
        let mut reader = BitReader::new(&[]);

        // Act
        let bit = reader.bit();
        let byte = reader.byte();
        let text = reader.text();
        let count = reader.count();

        // Assert
        assert_eq!(bit, Err(BitError::Truncated));
        assert_eq!(byte, Err(BitError::Truncated));
        assert_eq!(text, Err(BitError::Truncated));
        assert_eq!(count, Err(BitError::Truncated));
    }

    #[test]
    fn a_value_of_no_bits_takes_nothing() {
        // Arrange
        let mut reader = BitReader::new(&[]);

        // Act
        let bits = reader.bits(0);
        let mixed = reader.mixed(0);
        let sign_of_zero = reader.signed(0);

        // Assert
        assert_eq!(bits, Ok(0));
        assert_eq!(mixed, Ok(0));
        assert_eq!(sign_of_zero, Ok(0));
    }

    #[test]
    fn one_bit_takes_its_whole_byte() {
        // Arrange
        let mut reader = BitReader::new(&[0x01]);

        // Act
        let bit = reader.bit();
        let byte = reader.byte();

        // Assert
        assert_eq!(bit, Ok(true));
        assert_eq!(byte, Err(BitError::Truncated));
    }

    #[test]
    fn a_value_across_two_bytes_is_read_low_bits_first() {
        // Arrange
        let mut reader = BitReader::new(&[0xab, 0x0c]);

        // Act
        let value = reader.bits(12);

        // Assert
        assert_eq!(value, Ok(0xcab));
    }

    #[test]
    fn the_last_bit_of_a_stream_is_read() {
        // Arrange
        let mut reader = BitReader::new(&[0x80]);

        // Act
        let value = reader.bits(8);

        // Assert
        assert_eq!(value, Ok(0x80));
    }

    #[test]
    fn one_bit_past_the_end_is_refused() {
        // Arrange
        let mut reader = BitReader::new(&[0x80]);

        // Act
        let value = reader.bits(9);

        // Assert
        assert_eq!(value, Err(BitError::Truncated));
    }

    #[test]
    fn a_value_of_32_bits_is_read() {
        // Arrange
        let bytes = [0x78, 0x56, 0x34, 0x12];

        // Act
        let bits = BitReader::new(&bytes).bits(32);
        let mixed = BitReader::new(&bytes).mixed(32);

        // Assert
        assert_eq!(bits, Ok(0x1234_5678));
        assert_eq!(mixed, Ok(0x1234_5678));
    }

    #[test]
    fn a_value_of_33_bits_is_refused() {
        // Arrange
        let bytes = [0; 8];

        // Act
        let bits = BitReader::new(&bytes).bits(33);
        let mixed = BitReader::new(&bytes).mixed(33);

        // Assert
        assert_eq!(bits, Err(BitError::TooLarge));
        assert_eq!(mixed, Err(BitError::TooLarge));
    }

    #[test]
    fn a_number_cut_short_is_refused() {
        // Act
        // Each form stops in the middle of its number.
        let count = BitReader::new(&[0x00]).count();
        let split = BitReader::new(&[0xff]).split(3);
        let step = BitReader::new(&[0xfe]).step(3);

        // Assert
        assert_eq!(count, Err(BitError::Truncated));
        assert_eq!(split, Err(BitError::Truncated));
        assert_eq!(step, Err(BitError::Truncated));
    }

    #[test]
    fn the_largest_count_is_read() {
        // Arrange
        let mut reader = BitReader::new(&[0, 0, 0, 0, 0, 0, 0, 0, 0x01]);

        // Act
        let number = reader.count();

        // Assert
        assert_eq!(number, Ok(u32::MAX));
    }

    #[test]
    fn a_count_one_past_the_largest_is_refused() {
        // Arrange
        let mut reader = BitReader::new(&[0x02, 0, 0, 0, 0, 0, 0, 0, 0x01]);

        // Act
        let number = reader.count();

        // Assert
        assert_eq!(number, Err(BitError::TooLarge));
    }

    #[test]
    fn an_empty_text_is_only_its_zero() {
        // Arrange
        let mut reader = BitReader::new(&[0]);

        // Act
        let text = reader.text();

        // Assert
        assert_eq!(text, Ok(&[][..]));
    }

    #[test]
    fn no_number_comes_before_the_start_of_a_list() {
        // Arrange
        // The short form, 0 further than the start.
        let mut reader = BitReader::new(&[0]);

        // Act
        let number = reader.number(10, None);

        // Assert
        assert_eq!(number, Err(BitError::TooLarge));
    }

    #[test]
    fn no_number_follows_the_largest_in_a_list() {
        // Arrange
        let mut reader = BitReader::new(&[0x01]);

        // Act
        let number = reader.number(5, Some(u32::MAX));

        // Assert
        assert_eq!(number, Err(BitError::TooLarge));
    }
}
