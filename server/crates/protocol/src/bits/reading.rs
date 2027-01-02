//! Reading a stream.

use super::{BitError, LONG_LIST, NEAR, all_ones};
use crate::bytes::take;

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
        Ok(take(&mut self.rest)?)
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
    ///
    /// Neither the limit of `length` nor the order is checked here: the number
    /// can be 2^`length` or more, and it can repeat `last` or be below it. The
    /// caller checks both.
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
mod tests;
