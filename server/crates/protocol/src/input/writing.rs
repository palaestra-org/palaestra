//! Writes the body of a client message, as a client does.

use super::{
    AFTER_INPUTS, BUTTON_15, BUTTON_31, BUTTON_44, COMMAND, ClientBlock, END, INPUTS,
    INPUTS_WITHOUT_UPDATE, Input, InputError, KIND_LENGTH, MAX_BLOCKS, MAX_INPUTS,
    OPTIONAL_AFTER_INPUTS, WEAPON, resting,
};
use crate::bits::{BitWriter, all_ones};

/// The body that holds these blocks.
pub fn write(blocks: &[ClientBlock<'_>], key: u32, view: [u16; 3]) -> Result<Vec<u8>, InputError> {
    if blocks.len() > MAX_BLOCKS {
        return Err(InputError::TooManyBlocks);
    }
    let mut writer = BitWriter::new();
    for block in blocks {
        match block {
            ClientBlock::Command { number, text } => {
                if text.contains(&0) {
                    return Err(InputError::Unwritable);
                }
                writer.bits(KIND_LENGTH, COMMAND);
                writer.bytes(&number.to_le_bytes());
                writer.bytes(text);
                writer.bytes(&[0]);
            }
            ClientBlock::Inputs {
                from_update,
                inputs,
            } => {
                let kind = if *from_update {
                    INPUTS
                } else {
                    INPUTS_WITHOUT_UPDATE
                };
                writer.bits(KIND_LENGTH, kind);
                write_inputs(&mut writer, key, resting(view), inputs)?;
            }
        }
    }
    writer.bits(KIND_LENGTH, END);
    Ok(writer.into_bytes())
}

fn write_inputs(
    writer: &mut BitWriter,
    key: u32,
    mut previous: Input,
    inputs: &[Input],
) -> Result<(), InputError> {
    if !(1..=MAX_INPUTS).contains(&inputs.len()) {
        return Err(InputError::InputCount(inputs.len()));
    }
    writer.bytes(&[inputs.len() as u8]);
    for &input in inputs {
        write_input(writer, key, previous, input)?;
        previous = input;
    }
    // Assumption: zeros do for these values, whose meaning is unknown.
    writer.bytes(&[0; 4 * AFTER_INPUTS]);
    for _ in OPTIONAL_AFTER_INPUTS {
        writer.bit(false);
    }
    Ok(())
}

fn write_input(
    writer: &mut BitWriter,
    key: u32,
    previous: Input,
    input: Input,
) -> Result<(), InputError> {
    let weapons = [input.weapon, input.second_weapon, input.third_weapon];
    let unsent_15 = input.buttons & BUTTON_15 == 0
        && input.unknown_with_button_15 != previous.unknown_with_button_15;
    let unsent_44 = input.buttons & BUTTON_44 == 0
        && input.unknown_with_button_44 != previous.unknown_with_button_44;
    if unsent_15
        || unsent_44
        || weapons.iter().any(|weapon| weapon >> WEAPON != 0)
        || input.unknown_10_bits >> 10 != 0
        || input.forward == i8::MIN
        || input.right == i8::MIN
    {
        return Err(InputError::Unwritable);
    }

    match u8::try_from(input.time.wrapping_sub(previous.time)) {
        Ok(later) => {
            writer.bit(true);
            writer.bytes(&[later]);
        }
        Err(_) => {
            writer.bit(false);
            writer.bytes(&input.time.to_le_bytes());
        }
    }
    let mut hidden = Hiding { writer, key };
    let unchanged = Input {
        time: input.time,
        ..previous
    };
    if input == unchanged {
        hidden.value(1, 0);
        return Ok(());
    }
    hidden.value(1, 1);
    // The short form carries these; anything else needs the long one.
    let short = Input {
        pitch: input.pitch,
        yaw: input.yaw,
        forward: input.forward,
        right: input.right,
        buttons: previous.buttons & !BUTTON_31 | input.buttons & BUTTON_31,
        unknown_bytes: input.unknown_bytes,
        unknown_shorts: input.unknown_shorts,
        ..unchanged
    };
    let long = input != short;
    hidden.value(1, u32::from(long));
    let timed = key ^ input.time;
    if !long {
        hidden.key = timed;
    }
    write_moves(&mut hidden, previous, input);
    if long {
        hidden.key = timed;
        // `short` is the input as it stands now, button 31 included.
        write_the_rest(&mut hidden, short, input);
    }
    Ok(())
}

/// The values that both forms of an input carry.
fn write_moves(hidden: &mut Hiding<'_>, previous: Input, input: Input) {
    hidden.value(1, u32::from(input.buttons & BUTTON_31 != 0));
    hidden.short(previous.pitch, input.pitch);
    hidden.short(previous.yaw, input.yaw);
    hidden.byte(
        previous.forward.cast_unsigned(),
        input.forward.cast_unsigned(),
    );
    hidden.byte(previous.right.cast_unsigned(), input.right.cast_unsigned());
    for (old, new) in previous.unknown_bytes.into_iter().zip(input.unknown_bytes) {
        hidden.byte(old, new);
    }
    for (old, new) in previous
        .unknown_shorts
        .into_iter()
        .zip(input.unknown_shorts)
    {
        hidden.short(old, new);
    }
}

/// The values that only the long form carries. `previous` is the input as it
/// stands once the values of both forms are written.
fn write_the_rest(hidden: &mut Hiding<'_>, previous: Input, input: Input) {
    hidden.short(previous.roll, input.roll);
    hidden.optional(32, previous.buttons as u32, input.buttons as u32);
    hidden.optional(
        32,
        (previous.buttons >> 32) as u32,
        (input.buttons >> 32) as u32,
    );
    hidden.optional(WEAPON, previous.weapon, input.weapon);
    hidden.optional(WEAPON, previous.second_weapon, input.second_weapon);
    hidden.optional(WEAPON, previous.third_weapon, input.third_weapon);
    if input.buttons & BUTTON_15 != 0 {
        let pairs = previous.unknown_with_button_15.into_iter();
        for (old, new) in pairs.zip(input.unknown_with_button_15) {
            hidden.byte(old, new);
        }
    }
    let pair = previous.unknown_10_bits != input.unknown_10_bits
        || previous.unknown_8_bits != input.unknown_8_bits;
    hidden.writer.bit(pair);
    if pair {
        let ten = (previous.unknown_10_bits, input.unknown_10_bits);
        let eight = (previous.unknown_8_bits, input.unknown_8_bits);
        hidden.optional(10, ten.0.into(), ten.1.into());
        hidden.optional(8, eight.0.into(), eight.1.into());
    }
    if input.buttons & BUTTON_44 != 0 {
        let old = previous.unknown_with_button_44;
        hidden.optional(16, old.into(), input.unknown_with_button_44.into());
    }
}

/// Writes values hidden with a key: an optional one is sent when it changes.
struct Hiding<'w> {
    writer: &'w mut BitWriter,
    key: u32,
}

impl Hiding<'_> {
    fn value(&mut self, length: u32, value: u32) {
        self.writer
            .bits(length, value ^ (self.key & all_ones(length)));
    }

    fn optional(&mut self, length: u32, old: u32, new: u32) {
        self.writer.bit(old != new);
        if old != new {
            self.value(length, new);
        }
    }

    fn byte(&mut self, old: u8, new: u8) {
        self.writer.bit(old != new);
        if old != new {
            self.writer.bytes(&[new ^ self.key as u8]);
        }
    }

    fn short(&mut self, old: u16, new: u16) {
        self.writer.bit(old != new);
        if old != new {
            self.writer.bytes(&(new ^ self.key as u16).to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::fixtures::{
        KEY, VIEW, a_command, a_long_input, an_input_later, one_block, resting, two_short_inputs,
    };

    #[test]
    fn a_short_input_hides_its_values_with_the_key_and_the_time() {
        // Arrange
        let (blocks, bytes) = two_short_inputs();

        // Act
        let found = write(&blocks, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_long_input_carries_every_other_value() {
        // Arrange
        let (blocks, bytes) = a_long_input();

        // Act
        let found = write(&blocks, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_command_is_written_before_the_end() {
        // Arrange
        let (blocks, bytes) = a_command();

        // Act
        let found = write(&blocks, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_time_255_ms_later_is_written_on_1_byte_and_256_on_4() {
        for later in [255, 256] {
            // Arrange
            let (blocks, bytes) = an_input_later(later);

            // Act
            let found = write(&blocks, KEY, VIEW);

            // Assert
            assert_eq!(found, Ok(bytes));
        }
    }

    #[test]
    fn exactly_32_inputs_are_written() {
        // Arrange
        let blocks = one_block(vec![resting(); 32]);

        // Act
        let result = write(&blocks, KEY, VIEW);

        // Assert
        assert!(result.is_ok());
    }

    #[test]
    fn an_input_that_the_layout_cannot_carry_is_not_written() {
        let cases = [
            Input {
                unknown_with_button_15: [1, 0, 0],
                ..resting()
            },
            Input {
                unknown_with_button_44: 1,
                ..resting()
            },
            Input {
                weapon: 1 << 26,
                ..resting()
            },
            Input {
                second_weapon: 1 << 26,
                ..resting()
            },
            Input {
                third_weapon: 1 << 26,
                ..resting()
            },
            Input {
                unknown_10_bits: 1 << 10,
                ..resting()
            },
            Input {
                forward: -128,
                ..resting()
            },
            Input {
                right: -128,
                ..resting()
            },
        ];
        for input in cases {
            // Arrange
            let blocks = one_block(vec![input]);

            // Act
            let result = write(&blocks, KEY, VIEW);

            // Assert
            assert_eq!(result, Err(InputError::Unwritable));
        }
    }

    #[test]
    fn a_number_of_inputs_out_of_range_is_not_written() {
        for count in [0, 33] {
            // Arrange
            let blocks = one_block(vec![resting(); count]);

            // Act
            let result = write(&blocks, KEY, VIEW);

            // Assert
            assert_eq!(result, Err(InputError::InputCount(count)));
        }
    }

    #[test]
    fn a_body_of_256_blocks_is_written() {
        // Arrange
        let command = ClientBlock::Command {
            number: 0,
            text: b"",
        };

        // Act
        let result = write(&vec![command; 256], KEY, VIEW);

        // Assert
        assert!(result.is_ok());
    }

    #[test]
    fn a_body_of_257_blocks_is_not_written() {
        // Arrange
        let command = ClientBlock::Command {
            number: 0,
            text: b"",
        };

        // Act
        let result = write(&vec![command; 257], KEY, VIEW);

        // Assert
        assert_eq!(result, Err(InputError::TooManyBlocks));
    }

    #[test]
    fn a_command_with_a_zero_is_not_written() {
        // Arrange
        let command = [ClientBlock::Command {
            number: 0,
            text: b"a\0b",
        }];

        // Act
        let result = write(&command, KEY, VIEW);

        // Assert
        assert_eq!(result, Err(InputError::Unwritable));
    }
}
