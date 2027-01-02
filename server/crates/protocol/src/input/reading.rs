//! Reads the body of a client message.

use super::{
    AFTER_INPUTS, BUTTON_15, BUTTON_31, BUTTON_44, COMMAND, ClientBlock, END, INPUTS,
    INPUTS_WITHOUT_UPDATE, Input, InputError, KIND_LENGTH, MAX_BLOCKS, MAX_INPUTS,
    OPTIONAL_AFTER_INPUTS, WEAPON, resting,
};
use crate::bits::{BitError, BitReader, all_ones};

/// Reads the blocks of a body, up to its end block: what follows it is
/// ignored. `view` is the view angles of the player state less its view
/// offset: pitch, yaw and roll.
pub fn read(body: &[u8], key: u32, view: [u16; 3]) -> Result<Vec<ClientBlock<'_>>, InputError> {
    let mut reader = BitReader::new(body);
    let mut blocks = Vec::new();
    loop {
        let kind = reader.bits(KIND_LENGTH)?;
        if kind == END {
            return Ok(blocks);
        }
        if blocks.len() == MAX_BLOCKS {
            return Err(InputError::TooManyBlocks);
        }
        blocks.push(match kind {
            COMMAND => ClientBlock::Command {
                number: reader.u32()?,
                text: reader.text()?,
            },
            INPUTS | INPUTS_WITHOUT_UPDATE => ClientBlock::Inputs {
                from_update: kind == INPUTS,
                inputs: read_inputs(&mut reader, key, resting(view))?,
            },
            _ => return Err(InputError::UnknownBlock(kind)),
        });
    }
}

fn read_inputs(
    reader: &mut BitReader<'_>,
    key: u32,
    mut previous: Input,
) -> Result<Vec<Input>, InputError> {
    let count = usize::from(reader.byte()?);
    if !(1..=MAX_INPUTS).contains(&count) {
        return Err(InputError::InputCount(count));
    }
    let mut inputs = Vec::with_capacity(count);
    for _ in 0..count {
        previous = read_input(reader, key, previous)?;
        inputs.push(previous);
    }
    for _ in 0..AFTER_INPUTS {
        reader.u32()?;
    }
    for length in OPTIONAL_AFTER_INPUTS {
        if reader.bit()? {
            for _ in 0..length {
                reader.u32()?;
            }
        }
    }
    Ok(inputs)
}

/// Assumption: the key that the time changes holds for one input only, and the
/// next one starts again from the key of the message.
fn read_input(reader: &mut BitReader<'_>, key: u32, previous: Input) -> Result<Input, InputError> {
    let mut input = previous;
    input.time = if reader.bit()? {
        previous.time.wrapping_add(u32::from(reader.byte()?))
    } else {
        reader.u32()?
    };
    let mut hidden = Hidden { reader, key };
    if hidden.value(1)? == 0 {
        return Ok(input);
    }
    let long = hidden.value(1)? == 1;
    let timed = key ^ input.time;
    if !long {
        hidden.key = timed;
    }
    read_moves(&mut hidden, &mut input)?;
    if long {
        hidden.key = timed;
        read_the_rest(&mut hidden, &mut input)?;
    }
    Ok(input)
}

/// The values that both forms of an input carry.
fn read_moves(hidden: &mut Hidden<'_, '_>, input: &mut Input) -> Result<(), BitError> {
    // Assumption: in the short form, buttons 32 to 63 keep their value too.
    let button_31 = u64::from(hidden.value(1)?) << 31;
    input.buttons = input.buttons & !BUTTON_31 | button_31;
    hidden.short(&mut input.pitch)?;
    hidden.short(&mut input.yaw)?;
    for axis in [&mut input.forward, &mut input.right] {
        let mut byte = axis.cast_unsigned();
        hidden.byte(&mut byte)?;
        // The range stops at -127: -128 counts as -127.
        *axis = byte.cast_signed().max(-127);
    }
    for byte in &mut input.unknown_bytes {
        hidden.byte(byte)?;
    }
    for short in &mut input.unknown_shorts {
        hidden.short(short)?;
    }
    Ok(())
}

/// The values that only the long form carries.
fn read_the_rest(hidden: &mut Hidden<'_, '_>, input: &mut Input) -> Result<(), BitError> {
    hidden.short(&mut input.roll)?;
    let mut low = input.buttons as u32;
    let mut high = (input.buttons >> 32) as u32;
    hidden.optional(32, &mut low)?;
    hidden.optional(32, &mut high)?;
    input.buttons = u64::from(high) << 32 | u64::from(low);
    hidden.optional(WEAPON, &mut input.weapon)?;
    hidden.optional(WEAPON, &mut input.second_weapon)?;
    hidden.optional(WEAPON, &mut input.third_weapon)?;
    if input.buttons & BUTTON_15 != 0 {
        for byte in &mut input.unknown_with_button_15 {
            hidden.byte(byte)?;
        }
    }
    // Assumption: this pair does not depend on button 15.
    if hidden.reader.bit()? {
        let mut ten = u32::from(input.unknown_10_bits);
        let mut eight = u32::from(input.unknown_8_bits);
        hidden.optional(10, &mut ten)?;
        hidden.optional(8, &mut eight)?;
        input.unknown_10_bits = ten as u16;
        input.unknown_8_bits = eight as u8;
    }
    if input.buttons & BUTTON_44 != 0 {
        let mut value = u32::from(input.unknown_with_button_44);
        hidden.optional(16, &mut value)?;
        input.unknown_with_button_44 = value as u16;
    }
    Ok(())
}

/// Reads values hidden with a key. An optional one is a bit, then the value if
/// that bit is 1; otherwise it stays as it was.
struct Hidden<'r, 'a> {
    reader: &'r mut BitReader<'a>,
    key: u32,
}

impl Hidden<'_, '_> {
    fn value(&mut self, length: u32) -> Result<u32, BitError> {
        Ok(self.reader.bits(length)? ^ (self.key & all_ones(length)))
    }

    fn optional(&mut self, length: u32, value: &mut u32) -> Result<(), BitError> {
        if self.reader.bit()? {
            *value = self.value(length)?;
        }
        Ok(())
    }

    fn byte(&mut self, value: &mut u8) -> Result<(), BitError> {
        if self.reader.bit()? {
            *value = self.reader.byte()? ^ self.key as u8;
        }
        Ok(())
    }

    fn short(&mut self, value: &mut u16) -> Result<(), BitError> {
        if self.reader.bit()? {
            *value = self.reader.u16()? ^ self.key as u16;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::bits::written;
    use crate::input::fixtures::{
        KEY, VIEW, a_command, a_long_input, an_input_later, end, one_block, resting,
        two_short_inputs,
    };

    #[test]
    fn a_short_input_is_read_back_with_the_key_and_the_time() {
        // Arrange
        let (blocks, bytes) = two_short_inputs();

        // Act
        let found = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(blocks));
    }

    #[test]
    fn a_long_input_gives_back_every_other_value() {
        // Arrange
        let (blocks, bytes) = a_long_input();

        // Act
        let found = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(blocks));
    }

    #[test]
    fn a_command_is_read_before_the_end() {
        // Arrange
        let (blocks, bytes) = a_command();

        // Act
        let found = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(blocks));
    }

    #[test]
    fn a_time_255_ms_later_is_read_on_1_byte_and_256_on_4() {
        for later in [255, 256] {
            // Arrange
            let (blocks, bytes) = an_input_later(later);

            // Act
            let found = read(&bytes, KEY, VIEW);

            // Assert
            assert_eq!(found, Ok(blocks));
        }
    }

    #[test]
    fn exactly_32_inputs_are_read() {
        // Arrange
        let bytes = written(|w| {
            w.bits(3, 0);
            w.bytes(&[32]);
            for _ in 0..32 {
                // No time later, nothing changed.
                w.bit(true);
                w.bytes(&[0]);
                w.bits(1, KEY);
            }
            end(w);
        });

        // Act
        let found = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(one_block(vec![resting(); 32])));
    }

    /// A body of one input that changes nothing, then the two groups of values
    /// after the inputs, with the number of values that each bit announces.
    fn with_values_after(first: Option<usize>, second: Option<usize>) -> Vec<u8> {
        written(|w| {
            w.bits(3, 0);
            w.bytes(&[1]);
            w.bit(true);
            w.bytes(&[0]);
            w.bits(1, KEY);
            w.bytes(&[0xee; 16]);
            for group in [first, second] {
                w.bit(group.is_some());
                w.bytes(&vec![0xee; 4 * group.unwrap_or(0)]);
            }
            w.bits(3, 3);
        })
    }

    #[test]
    fn the_values_after_the_inputs_are_read_past() {
        // 3 values after the first bit, 9 after the second.
        for (first, second) in [(Some(3), Some(9)), (Some(3), None), (None, Some(9))] {
            // Arrange
            let bytes = with_values_after(first, second);

            // Act
            let found = read(&bytes, KEY, VIEW);

            // Assert
            assert_eq!(found, Ok(one_block(vec![resting()])));
        }
    }

    #[test]
    fn a_move_of_minus_128_is_read_as_minus_127() {
        // Arrange
        let bytes = written(|w| {
            w.bits(3, 0);
            w.bytes(&[1]);
            w.bit(true);
            w.bytes(&[0]);
            w.bits(1, 1 ^ KEY);
            w.bits(1, KEY); // short form
            w.bits(1, KEY); // button 31, off
            w.bit(false); // pitch
            w.bit(false); // yaw
            for _ in ["forward", "right"] {
                w.bit(true);
                w.bytes(&[0x80 ^ KEY as u8]);
            }
            for _ in 0..5 {
                w.bit(false);
            }
            end(w);
        });
        let input = Input {
            forward: -127,
            right: -127,
            ..resting()
        };

        // Act
        let found = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(one_block(vec![input])));
    }

    /// A body of `count` commands of no text.
    fn commands(count: u32) -> Vec<u8> {
        written(|w| {
            for number in 0..count {
                w.bits(3, 2);
                w.bytes(&number.to_le_bytes());
                w.bytes(&[0]);
            }
            w.bits(3, 3);
        })
    }

    #[test]
    fn a_body_of_256_blocks_is_read() {
        // Arrange
        let bytes = commands(256);

        // Act
        let found = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(found.map(|blocks| blocks.len()), Ok(256));
    }

    #[test]
    fn a_body_of_257_blocks_is_refused() {
        // Arrange
        let bytes = commands(257);

        // Act
        let result = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(result, Err(InputError::TooManyBlocks));
    }

    #[test]
    fn what_follows_the_end_block_is_ignored() {
        // Arrange
        let (blocks, mut bytes) = a_command();
        bytes.extend([0xff, 0xff]);

        // Act
        let found = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(found, Ok(blocks));
    }

    #[test]
    fn an_unknown_block_is_refused() {
        // Arrange
        let bytes = written(|w| w.bits(3, 5));

        // Act
        let result = read(&bytes, KEY, VIEW);

        // Assert
        assert_eq!(result, Err(InputError::UnknownBlock(5)));
    }

    #[test]
    fn a_number_of_inputs_out_of_range_is_refused() {
        for count in [0, 33] {
            // Arrange
            let bytes = written(|w| {
                w.bits(3, 0);
                w.bytes(&[count]);
            });

            // Act
            let result = read(&bytes, KEY, VIEW);

            // Assert
            assert_eq!(result, Err(InputError::InputCount(count.into())));
        }
    }

    #[test]
    fn a_body_without_an_end_block_is_refused() {
        // Act
        let result = read(&[], KEY, VIEW);

        // Assert
        assert_eq!(result, Err(InputError::Stream(BitError::Truncated)));
    }

    proptest! {
        #[test]
        fn no_input_panics(bytes in prop::collection::vec(any::<u8>(), 0..600), key in any::<u32>()) {
            // Act
            let _ = read(&bytes, key, VIEW);
        }
    }
}
