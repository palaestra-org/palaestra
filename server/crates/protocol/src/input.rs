//! The body of a client message once in the clear: the commands of the player
//! and what they do with their controls.
//!
//! The values of an input are hidden with a key that the client and the server
//! can both work out ([`key`]). Each input starts from the one before it, and
//! the first of a block from a resting one that looks where the player state
//! says.

use std::fmt;

use crate::bits::BitError;

#[cfg(test)]
mod fixtures;
mod reading;
mod writing;

pub use reading::read;
pub use writing::write;

/// The most blocks a body can hold, the end aside, so that a small message
/// cannot fill the memory. Assumption: no client sends that many; the real
/// limit is not known.
pub const MAX_BLOCKS: usize = 256;

/// The most inputs a block can hold.
pub const MAX_INPUTS: usize = 32;

/// What the controls of a player hold at one time.
///
/// Its `Debug` shows the time only, since no log may hold what a player does.
/// The unit tests of this crate print every value, to make a failure readable.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Input {
    /// In milliseconds.
    pub time: u32,
    pub pitch: u16,
    pub yaw: u16,
    pub roll: u16,
    /// From -127 to 127: -128 is read as -127, and is not written.
    pub forward: i8,
    /// As `forward`.
    pub right: i8,
    /// Buttons 0 to 63, one bit each.
    pub buttons: u64,
    pub weapon: u32,
    pub second_weapon: u32,
    pub third_weapon: u32,
    pub unknown_bytes: [u8; 2],
    pub unknown_shorts: [u16; 3],
    /// Sent only while button 15 is on. Assumption: it keeps its value while
    /// the button is off.
    pub unknown_with_button_15: [u8; 3],
    pub unknown_10_bits: u16,
    pub unknown_8_bits: u8,
    /// Sent only while button 44 is on. Assumption: it keeps its value while
    /// the button is off.
    pub unknown_with_button_44: u16,
}

#[cfg(not(test))]
impl fmt::Debug for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Input")
            .field("time", &self.time)
            .finish_non_exhaustive()
    }
}

/// A block of a client body. Its `Debug` leaves out the text of a command.
#[derive(Clone, PartialEq, Eq)]
pub enum ClientBlock<'a> {
    Command {
        number: u32,
        /// Without the zero that ends it.
        text: &'a [u8],
    },
    Inputs {
        /// Whether the client has an update to start from.
        from_update: bool,
        /// The oldest first. Earlier messages may have held some of them.
        inputs: Vec<Input>,
    },
}

impl fmt::Debug for ClientBlock<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Command { number, text } => {
                write!(f, "Command {{ number: {number}, {} bytes }}", text.len())
            }
            Self::Inputs {
                from_update,
                inputs,
            } => f
                .debug_struct("Inputs")
                .field("from_update", from_update)
                .field("inputs", inputs)
                .finish(),
        }
    }
}

/// Why a body cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputError {
    Stream(BitError),
    /// A kind of block that is not known.
    UnknownBlock(u32),
    /// A block of no input, or of more than [`MAX_INPUTS`].
    InputCount(usize),
    /// More than [`MAX_BLOCKS`] blocks in one body.
    TooManyBlocks,
    /// A value that the layout cannot carry.
    Unwritable,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stream(error) => error.fmt(f),
            Self::UnknownBlock(kind) => write!(f, "unknown block {kind} from a client"),
            Self::InputCount(count) => write!(f, "a block of {count} inputs"),
            Self::TooManyBlocks => f.write_str("too many blocks in a client body"),
            Self::Unwritable => f.write_str("a value that a client body cannot carry"),
        }
    }
}

impl std::error::Error for InputError {}

impl From<BitError> for InputError {
    fn from(error: BitError) -> Self {
        Self::Stream(error)
    }
}

/// The kinds of block, on 3 bits.
const INPUTS: u32 = 0;
const INPUTS_WITHOUT_UPDATE: u32 = 1;
const COMMAND: u32 = 2;
const END: u32 = 3;
const KIND_LENGTH: u32 = 3;

/// The values of 4 bytes after the inputs, of unknown meaning: a first group,
/// then two that a bit announces. Assumption: each of those bits follows the
/// group before it, whether that group was there or not.
const AFTER_INPUTS: usize = 4;
const OPTIONAL_AFTER_INPUTS: [usize; 2] = [3, 9];

const BUTTON_15: u64 = 1 << 15;
const BUTTON_31: u64 = 1 << 31;
const BUTTON_44: u64 = 1 << 44;

/// The bits of a weapon.
const WEAPON: u32 = 26;

/// The key of the inputs of one message: from the number of the last server
/// message the client received, the number the server chose in the opening
/// state, and the text of the server command that the client names, if any.
pub fn key(last_server_message: u32, opening_number: u32, command: Option<&[u8]>) -> u32 {
    last_server_message ^ opening_number ^ digest(command.unwrap_or_default())
}

fn digest(text: &[u8]) -> u32 {
    let bytes = text.iter().take(32).take_while(|&&byte| byte != 0);
    let sum = (119_i32..).zip(bytes).fold(0_i32, |sum, (factor, &byte)| {
        sum.wrapping_add(factor * i32::from(byte.cast_signed()))
    });
    // Both shifts keep the sign.
    ((((sum >> 10) ^ sum) >> 10) ^ sum).cast_unsigned()
}

/// What the first input of a block starts from.
fn resting([pitch, yaw, roll]: [u16; 3]) -> Input {
    Input {
        pitch,
        yaw,
        roll,
        ..Input::default()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::fixtures::{VIEW, a_command, resting};
    use super::*;

    #[test]
    fn the_key_mixes_the_two_numbers_and_the_command() {
        // Act
        let numbers = key(5, 9, None);
        // 119 * 97 = 0x2d17, folded twice.
        let letter = key(0, 0, Some(b"a"));
        // The weights rise: 119 * 97 + 120 * 98 = 0x5b07.
        let two_letters = key(0, 0, Some(b"ab"));
        // A byte counts as signed: -119.
        let high_byte = key(0, 0, Some(b"\xff"));

        // Assert
        assert_eq!(numbers, 12);
        assert_eq!(letter, 0x2d1c);
        assert_eq!(two_letters, 0x5b11);
        assert_eq!(high_byte, 0xffff_ff89);
    }

    #[test]
    fn the_key_reads_a_command_up_to_its_zero_or_32_bytes() {
        // Act
        let up_to_a_zero = key(0, 0, Some(b"a\0b"));
        let one_letter = key(0, 0, Some(b"a"));
        let of_40 = key(0, 0, Some(&[1; 40]));
        let of_32 = key(0, 0, Some(&[1; 32]));
        let of_31 = key(0, 0, Some(&[1; 31]));

        // Assert
        assert_eq!(up_to_a_zero, one_letter);
        assert_eq!(of_40, of_32);
        assert_ne!(of_32, of_31);
    }

    #[test]
    fn printing_a_command_shows_no_text() {
        // Arrange
        let (blocks, _) = a_command();

        // Act
        let printed = format!("{blocks:?}");

        // Assert
        assert_eq!(printed, "[Command { number: 12, 6 bytes }]");
    }

    fn input() -> impl Strategy<Value = Input> {
        let moves = -127..=127_i8;
        let angles = (any::<(u32, u16, u16, u16)>(), moves.clone(), moves);
        let buttons = prop_oneof![Just(0_u64), Just(1 << 31), any::<u64>()];
        let weapons = [0..1_u32 << 26, 0..1 << 26, 0..1 << 26];
        let unknown = any::<([u8; 2], [u16; 3], [u8; 3], u16, u8, u16)>();
        (angles, buttons, weapons, unknown).prop_map(
            |(((time, pitch, yaw, roll), forward, right), buttons, weapons, unknown)| Input {
                time,
                pitch,
                yaw,
                roll,
                forward,
                right,
                buttons,
                weapon: weapons[0],
                second_weapon: weapons[1],
                third_weapon: weapons[2],
                unknown_bytes: unknown.0,
                unknown_shorts: unknown.1,
                unknown_with_button_15: unknown.2,
                unknown_10_bits: unknown.3 % (1 << 10),
                unknown_8_bits: unknown.4,
                unknown_with_button_44: unknown.5,
            },
        )
    }

    /// Inputs where a value behind a button changes only while it is on, and
    /// where many values stay the same.
    fn inputs() -> impl Strategy<Value = Vec<Input>> {
        let change = (input(), any::<u16>(), 0..400_u32);
        prop::collection::vec(change, 1..=MAX_INPUTS).prop_map(|changes| {
            let mut previous = resting();
            let step = |(mut next, kept, later): (Input, u16, u32)| {
                let keeps = |value: u16| kept & value != 0;
                next.time = previous.time.wrapping_add(later);
                if keeps(1) {
                    next = Input {
                        time: next.time,
                        ..previous
                    };
                }
                if keeps(2) {
                    next.roll = previous.roll;
                    next.buttons = previous.buttons;
                    next.weapon = previous.weapon;
                    next.second_weapon = previous.second_weapon;
                    next.third_weapon = previous.third_weapon;
                    next.unknown_with_button_15 = previous.unknown_with_button_15;
                    next.unknown_10_bits = previous.unknown_10_bits;
                    next.unknown_8_bits = previous.unknown_8_bits;
                    next.unknown_with_button_44 = previous.unknown_with_button_44;
                }
                if next.buttons & 1 << 15 == 0 {
                    next.unknown_with_button_15 = previous.unknown_with_button_15;
                }
                if next.buttons & 1 << 44 == 0 {
                    next.unknown_with_button_44 = previous.unknown_with_button_44;
                }
                previous = next;
                next
            };
            changes.into_iter().map(step).collect()
        })
    }

    proptest! {
        #[test]
        fn any_block_is_read_back(
            inputs in inputs(),
            number in any::<u32>(),
            text in "[a-z ]{0,40}",
            key in any::<u32>(),
        ) {
            // Arrange
            let blocks = [
                ClientBlock::Command { number, text: text.as_bytes() },
                ClientBlock::Inputs { from_update: false, inputs },
            ];

            // Act
            let bytes = write(&blocks, key, VIEW).unwrap();
            let found = read(&bytes, key, VIEW);

            // Assert
            prop_assert_eq!(found, Ok(blocks.to_vec()));
        }
    }
}
