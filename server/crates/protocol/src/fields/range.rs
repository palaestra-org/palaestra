//! A decimal that has a range.

/// A decimal from 0 to `high`, held as a number of steps.
pub(super) struct Scale {
    pub(super) high: f32,
    /// The steps from 0 to `high`.
    pub(super) steps: u32,
}

impl Scale {
    /// The steps in 1.
    fn precision(&self) -> f32 {
        self.steps as f32 / self.high
    }

    /// The step nearest to a value, brought into the range.
    pub(super) fn step_of(&self, value: u32) -> u32 {
        (f32::from_bits(value).clamp(0.0, self.high) * self.precision() + 0.5) as u32
    }

    pub(super) fn value(&self, step: u32) -> u32 {
        (step as f32 / self.precision()).to_bits()
    }
}

#[cfg(test)]
mod tests {
    use crate::bits::{BitReader, BitWriter, width, written};
    use crate::fields::Encoding::*;
    use crate::fields::tests::{Case, TIME, case};
    use crate::fields::word;
    use crate::fields::{Encoding, Unfit};

    fn ranges() -> Vec<Case> {
        let decimal = f32::to_bits;
        vec![
            // 0 to 70 by hundredths: 7000 steps on 13 bits.
            case(
                word(Range {
                    high: 70.0,
                    steps: 7000,
                }),
                0,
                decimal(60.0),
                |w| w.bits(13, 6000),
            ),
            // 0 to 255 by hundredths, 0 to 1 by thousandths.
            case(
                word(Range {
                    high: 255.0,
                    steps: 25_500,
                }),
                decimal(1.0),
                decimal(2.0),
                |w| {
                    w.bits(15, 200 ^ 100);
                },
            ),
            case(
                word(Range {
                    high: 1.0,
                    steps: 1000,
                }),
                0,
                decimal(0.5),
                |w| w.bits(10, 500),
            ),
            // The old value counts as its nearest step: 0.296 is 30 hundredths.
            case(
                word(Range {
                    high: 70.0,
                    steps: 7000,
                }),
                decimal(0.296),
                decimal(60.0),
                |w| w.bits(13, 6000 ^ 30),
            ),
            // An old value past the range counts as its high end.
            case(
                word(Range {
                    high: 255.0,
                    steps: 25_500,
                }),
                decimal(300.0),
                decimal(2.0),
                |w| w.bits(15, 200 ^ 25_500),
            ),
        ]
    }

    /// The three ranges, and the value just above each.
    const RANGES: [(Encoding, f32, u32); 3] = [
        (
            Range {
                high: 1.0,
                steps: 1000,
            },
            1.0,
            1000,
        ),
        (
            Range {
                high: 255.0,
                steps: 25_500,
            },
            255.0,
            25_500,
        ),
        (
            Range {
                high: 70.0,
                steps: 7000,
            },
            70.0,
            7000,
        ),
    ];

    #[test]
    fn the_high_end_of_a_range_is_written_as_its_steps() {
        for (encoding, high, steps) in RANGES {
            // Act
            let found = written(|w| word(encoding).write(w, 0, high.to_bits(), TIME).unwrap());

            // Assert
            assert_eq!(found, written(|w| w.bits(width(steps), steps)), "{high}");
        }
    }

    #[test]
    fn a_decimal_outside_its_range_is_not_written() {
        for (encoding, high, _) in RANGES {
            for value in [high.next_up(), -0.5, f32::NAN] {
                // Act
                let result = word(encoding).write(&mut BitWriter::new(), 0, value.to_bits(), TIME);

                // Assert
                assert_eq!(result, Err(Unfit), "{value} up to {high}");
            }
        }
    }

    #[test]
    fn the_value_of_every_step_gives_back_that_step() {
        for (high, steps) in [(1.0, 1000), (255.0, 25_500), (70.0, 7000)] {
            // Arrange
            let range = super::Scale { high, steps };

            // Act
            let lost = (0..=steps).find(|&step| range.step_of(range.value(step)) != step);

            // Assert
            assert_eq!(lost, None, "up to {high}");
        }
    }

    #[test]
    fn a_number_of_steps_past_its_range_is_read_as_it_is() {
        // Arrange
        let bytes = written(|w| w.bits(10, 1001));
        let field = word(Range {
            high: 1.0,
            steps: 1000,
        });

        // Act
        let read = field.read(&mut BitReader::new(&bytes), 0, TIME);

        // Assert
        assert_eq!(read, Ok(1.001_f32.to_bits()));
    }

    #[test]
    fn a_decimal_in_a_range_is_written_as_a_number_of_steps() {
        for (field, old, new, bytes) in ranges() {
            // Act
            let found = written(|w| field.write(w, old, new, TIME).unwrap());

            // Assert
            assert_eq!(found, bytes, "{field:?} from {old}");
        }
    }

    #[test]
    fn a_decimal_in_a_range_is_read_from_a_number_of_steps() {
        for (field, old, new, bytes) in ranges() {
            // Act
            let read = field.read(&mut BitReader::new(&bytes), old, TIME);

            // Assert
            assert_eq!(read, Ok(new), "{field:?} from {old}");
        }
    }
}
