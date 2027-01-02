//! A decimal that has no range.

use crate::bits::{BitError, BitReader, BitWriter};

/// A whole number is sent on 13 bits, shifted by this.
const WHOLE_SHIFT: i64 = 4096;

/// What a whole number is mixed with: the old value cut to a whole number.
fn old_whole(old: u32) -> i64 {
    (f32::from_bits(old) as i64).saturating_add(WHOLE_SHIFT)
}

pub(super) fn read_decimal(reader: &mut BitReader<'_>, old: u32) -> Result<u32, BitError> {
    if !reader.bit()? {
        let negative = reader.bit()?;
        return Ok(if negative { (-0.0_f32).to_bits() } else { 0 });
    }
    if reader.bit()? {
        return Ok(reader.u32()? ^ old);
    }
    let low = reader.bits(5)?;
    let sent = i64::from(low) | i64::from(reader.byte()?) << 5;
    let whole = (sent ^ old_whole(old)).saturating_sub(WHOLE_SHIFT);
    Ok((whole as f32).to_bits())
}

pub(super) fn write_decimal(writer: &mut BitWriter, old: u32, new: u32) {
    let zero = new == 0 || new == (-0.0_f32).to_bits();
    writer.bit(!zero);
    if zero {
        writer.bit(new != 0);
        return;
    }
    let value = f32::from_bits(new);
    let whole = value.fract() == 0.0 && (-4096.0..=4095.0).contains(&value);
    let sent = (value as i64).saturating_add(WHOLE_SHIFT) ^ old_whole(old);
    let short = whole && (0..2 * WHOLE_SHIFT).contains(&sent);
    writer.bit(!short);
    if short {
        writer.bits(5, sent as u32);
        writer.bytes(&[(sent >> 5) as u8]);
    } else {
        writer.bytes(&(new ^ old).to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bits::written;
    use crate::fields::Encoding::*;
    use crate::fields::tests::{Case, TIME, case};
    use crate::fields::word;

    fn decimals() -> Vec<Case> {
        let decimal = f32::to_bits;
        vec![
            case(word(Decimal), decimal(1.5), 0, |w| w.bits(2, 0b00)),
            case(word(Decimal), 0, decimal(-0.0), |w| w.bits(2, 0b10)),
            // A whole number: 4096 + 800, against 4096 + 3.
            case(word(Decimal), decimal(3.5), decimal(800.0), |w| {
                w.bits(2, 0b01);
                let sent = (800 + 4096) ^ (3 + 4096);
                w.bits(5, sent % 32);
                w.bytes(&[(sent / 32) as u8]);
            }),
            // A negative whole number, and the ends of the whole numbers.
            case(word(Decimal), decimal(3.5), decimal(-800.0), |w| {
                w.bits(2, 0b01);
                let sent = (4096 - 800) ^ (3 + 4096);
                w.bits(5, sent % 32);
                w.bytes(&[(sent / 32) as u8]);
            }),
            case(word(Decimal), 0, decimal(4095.0), |w| {
                w.bits(2, 0b01);
                // (4095 + 4096) against 4096 is 4095: 31, then 127.
                w.bits(5, 31);
                w.bytes(&[127]);
            }),
            case(word(Decimal), 0, decimal(4096.0), |w| {
                w.bits(2, 0b11);
                w.bytes(&decimal(4096.0).to_le_bytes());
            }),
            case(word(Decimal), 0, decimal(-4097.0), |w| {
                w.bits(2, 0b11);
                w.bytes(&decimal(-4097.0).to_le_bytes());
            }),
            case(word(Decimal), decimal(1.0), decimal(1.9), |w| {
                w.bits(2, 0b11);
                w.bytes(&(decimal(1.9) ^ decimal(1.0)).to_le_bytes());
            }),
        ]
    }

    #[test]
    fn a_decimal_is_written_in_one_of_four_forms() {
        for (field, old, new, bytes) in decimals() {
            // Act
            let found = written(|w| field.write(w, old, new, TIME).unwrap());

            // Assert
            assert_eq!(found, bytes, "{field:?} from {old}");
        }
    }

    #[test]
    fn a_decimal_is_read_from_its_four_forms() {
        for (field, old, new, bytes) in decimals() {
            // Act
            let read = field.read(&mut BitReader::new(&bytes), old, TIME);

            // Assert
            assert_eq!(read, Ok(new), "{field:?} from {old}");
        }
    }
}
