//! The blocks of a server message, once its body is in the clear. Server
//! commands come first, then the update if the message holds one, then the
//! end.
//!
//! The content of an update cannot be read or written yet, so nothing after
//! its header can be read.

use std::fmt;

const COMMAND: u8 = 0x0a;
const UPDATE: u8 = 0x0c;
const END: u8 = 0x0e;

/// The ten bytes that start an update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateHeader {
    pub server_time_ms: u32,
    /// A second time, usually 50 or 100 ms before the first. Its role is
    /// not described.
    pub second_time_ms: u32,
    /// Messages back to the baseline; 0 for a full update.
    pub distance: u8,
    /// `10` on a first update and `00` on the next ones. Its meaning is
    /// not described.
    pub flags: u8,
}

/// One block of a server message.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Block<'a> {
    /// A server command: its number and its text, without the final zero.
    Command {
        number: u32,
        text: &'a [u8],
    },
    /// The header of an update, followed by its content.
    Update(UpdateHeader),
    End,
}

/// A text may name a player, so `Debug` prints its length only.
impl fmt::Debug for Block<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Command { number, text } => {
                write!(f, "Command({number}, {} bytes)", text.len())
            }
            Self::Update(header) => header.fmt(f),
            Self::End => f.write_str("End"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockError {
    /// The message stops in the middle of a block, or before its end.
    Truncated,
    Unknown(u8),
    /// A command text that holds a zero, which would cut it.
    ZeroInText,
}

impl fmt::Display for BlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("truncated block"),
            Self::Unknown(byte) => write!(f, "unknown block {byte:02x}"),
            Self::ZeroInText => f.write_str("zero byte in a command text"),
        }
    }
}

impl std::error::Error for BlockError {}

impl<'a> Block<'a> {
    /// Reads the block at the start of `message`, and returns it with what
    /// follows: the next block, or the content after an update header. After
    /// the end, what follows is the filling of the compression.
    pub fn read(mut message: &'a [u8]) -> Result<(Self, &'a [u8]), BlockError> {
        let block = match take(&mut message)? {
            [COMMAND] => {
                let number = u32::from_le_bytes(take(&mut message)?);
                let end = message.iter().position(|&byte| byte == 0);
                let end = end.ok_or(BlockError::Truncated)?;
                let text = &message[..end];
                message = &message[end + 1..];
                Self::Command { number, text }
            }
            [UPDATE] => Self::Update(UpdateHeader {
                server_time_ms: u32::from_le_bytes(take(&mut message)?),
                second_time_ms: u32::from_le_bytes(take(&mut message)?),
                distance: u8::from_le_bytes(take(&mut message)?),
                flags: u8::from_le_bytes(take(&mut message)?),
            }),
            [END] => Self::End,
            [byte] => return Err(BlockError::Unknown(byte)),
        };
        Ok((block, message))
    }

    /// Appends the block to a message. A refused block appends nothing.
    pub fn write(&self, message: &mut Vec<u8>) -> Result<(), BlockError> {
        match *self {
            Self::Command { number, text } => {
                if text.contains(&0) {
                    return Err(BlockError::ZeroInText);
                }
                message.push(COMMAND);
                message.extend(number.to_le_bytes());
                message.extend(text);
                message.push(0);
            }
            Self::Update(header) => {
                message.push(UPDATE);
                message.extend(header.server_time_ms.to_le_bytes());
                message.extend(header.second_time_ms.to_le_bytes());
                message.extend([header.distance, header.flags]);
            }
            Self::End => message.push(END),
        }
        Ok(())
    }
}

/// Takes the next `N` bytes.
fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], BlockError> {
    let (field, rest) = bytes.split_first_chunk().ok_or(BlockError::Truncated)?;
    *bytes = rest;
    Ok(*field)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Written by hand from the layout, with invented values.
    const COMMAND_BYTES: &[u8] = &[0x0a, 0x05, 0x00, 0x00, 0x00, b'h', b'i', 0x00];

    const UPDATE_BYTES: &[u8] = &[
        0x0c, // update
        0x10, 0x27, 0x00, 0x00, // server time 10 000
        0xde, 0x26, 0x00, 0x00, // second time 9 950
        0x01, // the baseline is one message back
        0x10, // flags
    ];

    const HEADER: UpdateHeader = UpdateHeader {
        server_time_ms: 10_000,
        second_time_ms: 9_950,
        distance: 1,
        flags: 0x10,
    };

    fn written(block: Block<'_>) -> Vec<u8> {
        let mut message = Vec::new();
        block.write(&mut message).unwrap();
        message
    }

    /// One block of each kind, with its bytes.
    fn examples() -> [(&'static [u8], Block<'static>); 3] {
        let command = Block::Command {
            number: 5,
            text: b"hi",
        };
        [
            (COMMAND_BYTES, command),
            (UPDATE_BYTES, Block::Update(HEADER)),
            (&[0x0e], Block::End),
        ]
    }

    #[test]
    fn each_block_is_read() {
        for (bytes, block) in examples() {
            // Act
            let read = Block::read(bytes);

            // Assert
            assert_eq!(read, Ok((block, &[][..])));
        }
    }

    #[test]
    fn each_block_is_written() {
        for (bytes, block) in examples() {
            // Act
            let message = written(block);

            // Assert
            assert_eq!(message, bytes);
        }
    }

    #[test]
    fn a_block_leaves_what_follows_it() {
        // Arrange
        let message = [COMMAND_BYTES, &[0x0e, 0x00, 0x00]].concat();

        // Act
        let (_, rest) = Block::read(&message).unwrap();
        let next = Block::read(rest);

        // Assert
        assert_eq!(next, Ok((Block::End, &[0x00, 0x00][..])));
    }

    #[test]
    fn blocks_are_written_one_after_the_other() {
        // Arrange
        let mut message = Vec::new();

        // Act
        for (_, block) in examples() {
            block.write(&mut message).unwrap();
        }

        // Assert
        assert_eq!(message, [COMMAND_BYTES, UPDATE_BYTES, &[0x0e]].concat());
    }

    #[test]
    fn a_command_with_an_empty_text_is_read() {
        // Act
        let read = Block::read(&[0x0a, 0x05, 0x00, 0x00, 0x00, 0x00]);

        // Assert
        let empty = Block::Command {
            number: 5,
            text: b"",
        };
        assert_eq!(read, Ok((empty, &[][..])));
    }

    #[test]
    fn a_command_with_an_empty_text_is_written() {
        // Arrange
        let empty = Block::Command {
            number: 5,
            text: b"",
        };

        // Act
        let message = written(empty);

        // Assert
        assert_eq!(message, [0x0a, 0x05, 0x00, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn a_message_cut_inside_a_block_is_refused() {
        for bytes in [COMMAND_BYTES, UPDATE_BYTES] {
            for length in 0..bytes.len() {
                // Act
                let result = Block::read(&bytes[..length]);

                // Assert
                assert_eq!(result, Err(BlockError::Truncated), "{length}");
            }
        }
    }

    #[test]
    fn an_unknown_block_is_refused() {
        // Act
        let result = Block::read(&[0x0b]);

        // Assert
        assert_eq!(result, Err(BlockError::Unknown(0x0b)));
    }

    #[test]
    fn a_command_text_with_a_zero_is_not_written() {
        // Arrange
        let mut message = Vec::new();
        let command = Block::Command {
            number: 1,
            text: b"a\0b",
        };

        // Act
        let result = command.write(&mut message);

        // Assert
        assert_eq!(result, Err(BlockError::ZeroInText));
        assert!(message.is_empty());
    }

    #[test]
    fn a_command_text_that_ends_with_a_zero_is_not_written() {
        // Arrange
        let mut message = Vec::new();
        let command = Block::Command {
            number: 1,
            text: b"ab\0",
        };

        // Act
        let result = command.write(&mut message);

        // Assert
        assert_eq!(result, Err(BlockError::ZeroInText));
        assert!(message.is_empty());
    }

    #[test]
    fn printing_a_command_shows_no_text() {
        // Arrange
        let command = Block::Command {
            number: 1,
            text: b"tester",
        };

        // Act
        let printed = format!("{command:?}");

        // Assert
        assert_eq!(printed, "Command(1, 6 bytes)");
    }

    proptest! {
        #[test]
        fn any_message_is_refused_or_read_without_panic(
            first in prop::sample::select(vec![COMMAND, UPDATE, END]),
            mut bytes in prop::collection::vec(any::<u8>(), 0..300),
        ) {
            // Arrange
            bytes.insert(0, first);
            let mut rest = &bytes[..];

            // Act
            while let Ok((block, after)) = Block::read(rest) {
                // Assert
                prop_assert_eq!(written(block), &rest[..rest.len() - after.len()]);
                rest = after;
            }
        }
    }
}
