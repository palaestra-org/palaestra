//! An angle, in 65536ths of a circle.

use crate::bits::{BitReader, BitWriter, all_ones};
use crate::update::UpdateError;

/// The turns that have a short form of their own, in 65536ths of a circle.
const TURNS: [u16; 7] = [364, 546, 182, 1, 910, 1092, 729];

/// The bits of a turn that is not one of those.
const SMALL_TURN: u32 = 12;

pub(super) fn read_angle(reader: &mut BitReader<'_>, old: u32) -> Result<u32, UpdateError> {
    let (negative, turn) = if reader.bit()? {
        let negative = reader.bit()?;
        let turn = TURNS.get(reader.bits(3)? as usize);
        let turn = turn.ok_or(UpdateError::Malformed("an unlisted turn"))?;
        (negative, *turn)
    } else if reader.bit()? {
        (reader.bit()?, reader.bits(SMALL_TURN)? as u16)
    } else {
        return Ok(u32::from(reader.u16()?));
    };
    let old = old as u16;
    let angle = if negative {
        old.wrapping_sub(turn)
    } else {
        old.wrapping_add(turn)
    };
    Ok(angle.into())
}

pub(super) fn write_angle(writer: &mut BitWriter, old: u32, new: u32) {
    // The short way round the circle.
    let turn = (new as u16).wrapping_sub(old as u16).cast_signed();
    let (negative, size) = (turn < 0, turn.unsigned_abs());
    if let Some(line) = TURNS.iter().position(|&listed| listed == size) {
        writer.bit(true);
        writer.bit(negative);
        writer.bits(3, line as u32);
    } else if u32::from(size) <= all_ones(SMALL_TURN) {
        writer.bit(false);
        writer.bit(true);
        writer.bit(negative);
        writer.bits(SMALL_TURN, size.into());
    } else {
        writer.bits(2, 0);
        writer.bytes(&(new as u16).to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bits::written;
    use crate::fields::Encoding::*;
    use crate::fields::tests::{Case, TIME, case};
    use crate::fields::word;

    fn angles() -> Vec<Case> {
        vec![
            // 182 units less, the third listed turn.
            case(word(Angle), 1000, 818, |w| {
                w.bits(2, 0b11);
                w.bits(3, 2);
            }),
            case(word(Angle), 65_535, 99, |w| {
                w.bits(3, 0b010);
                w.bits(12, 100);
            }),
            case(word(Angle), 0, 20_000, |w| {
                w.bits(2, 0b00);
                w.bytes(&20_000_u16.to_le_bytes());
            }),
            // 182 units more, 100 units less, and the largest small turn.
            case(word(Angle), 1000, 1182, |w| {
                w.bits(2, 0b01);
                w.bits(3, 2);
            }),
            case(word(Angle), 1000, 900, |w| {
                w.bits(3, 0b110);
                w.bits(12, 100);
            }),
            case(word(Angle), 1, 4096, |w| {
                w.bits(3, 0b010);
                w.bits(12, 4095);
            }),
            case(word(Angle), 0, 4096, |w| {
                w.bits(2, 0b00);
                w.bytes(&4096_u16.to_le_bytes());
            }),
            case(word(Short), 7, 20_000, |w| {
                w.bytes(&20_000_u16.to_le_bytes());
            }),
        ]
    }

    /// Each listed turn, upwards from 1000, with its line.
    fn listed() -> Vec<Case> {
        let turns = [364, 546, 182, 1, 910, 1092, 729];
        (0..)
            .zip(turns)
            .map(|(line, turn)| {
                case(word(Angle), 1000, 1000 + turn, |w| {
                    w.bits(2, 0b01);
                    w.bits(3, line);
                })
            })
            .collect()
    }

    #[test]
    fn each_listed_turn_is_written_as_its_line() {
        for (field, old, new, bytes) in listed() {
            // Act
            let found = written(|w| field.write(w, old, new, TIME).unwrap());

            // Assert
            assert_eq!(found, bytes, "to {new}");
        }
    }

    #[test]
    fn each_line_is_read_as_its_turn() {
        for (field, old, new, bytes) in listed() {
            // Act
            let read = field.read(&mut BitReader::new(&bytes), old, TIME);

            // Assert
            assert_eq!(read, Ok(new), "to {new}");
        }
    }

    #[test]
    fn a_turn_that_is_not_listed_is_refused() {
        // Arrange
        // A listed turn, upwards, then line 7 of 7.
        let bytes = written(|w| w.bits(5, 0b1_1101));

        // Act
        let read = word(Angle).read(&mut BitReader::new(&bytes), 0, TIME);

        // Assert
        assert_eq!(read, Err(UpdateError::Malformed("an unlisted turn")));
    }

    #[test]
    fn an_angle_is_written_as_a_listed_turn_a_small_turn_or_itself() {
        for (field, old, new, bytes) in angles() {
            // Act
            let found = written(|w| field.write(w, old, new, TIME).unwrap());

            // Assert
            assert_eq!(found, bytes, "{field:?} from {old}");
        }
    }

    #[test]
    fn an_angle_is_read_from_a_listed_turn_a_small_turn_or_itself() {
        for (field, old, new, bytes) in angles() {
            // Act
            let read = field.read(&mut BitReader::new(&bytes), old, TIME);

            // Assert
            assert_eq!(read, Ok(new), "{field:?} from {old}");
        }
    }
}
