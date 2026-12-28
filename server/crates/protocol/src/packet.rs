//! The envelope of the packets exchanged once a client is connected.
//!
//! A packet starts with four bytes: a sequence number in the low 28 bits and
//! flags in the high 4. Each side numbers its messages from 1. Flags 0 mark
//! a whole message. Integers are little-endian.
//!
//! The number of the last message received is in the clear, so the server
//! can choose a delta baseline without reading a body. Bodies are carried as
//! they are.

use std::fmt;

/// The largest sequence number that fits. What follows it is not described.
pub const MAX_SEQUENCE: u32 = 0x0fff_ffff;

/// Whether a body is compressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    Clear = 0,
    Compressed = 1,
}

impl Compression {
    fn read(bytes: &mut &[u8]) -> Result<Self, PacketError> {
        match take(bytes)? {
            [0] => Ok(Self::Clear),
            [1] => Ok(Self::Compressed),
            [byte] => Err(PacketError::Compression(byte)),
        }
    }
}

/// The body of a message. It may hold what a player typed, so `Debug` prints
/// its length only.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Body<'a>(pub &'a [u8]);

impl fmt::Debug for Body<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Body({} bytes)", self.0.len())
    }
}

/// What the server sends, whole or cut into pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerMessage<'a> {
    /// Number of the last client command received.
    pub last_client_command: u32,
    pub compression: Compression,
    pub body: Body<'a>,
}

/// A packet from the server that holds a whole message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerPacket<'a> {
    pub sequence: u32,
    pub message: ServerMessage<'a>,
}

/// A packet from a client that holds a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientPacket<'a> {
    pub sequence: u32,
    /// Repeated in every packet of a client, and in its `connect` list.
    pub qport: u16,
    /// `00` or `80`; other values may exist. Its meaning is not described.
    pub unknown: u8,
    /// Sequence of the last server message received.
    pub last_server_message: u32,
    /// Number of the last server command received.
    pub last_server_command: u32,
    pub compression: Compression,
    pub body: Body<'a>,
}

/// Why a packet cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketError {
    /// Shorter than its fixed fields.
    Truncated,
    /// The flags are not those of this kind of packet.
    Flags(u8),
    /// The compression byte is neither `00` nor `01`.
    Compression(u8),
    /// A sequence number above [`MAX_SEQUENCE`].
    Sequence,
    /// The fields of a piece contradict each other, its data or the pieces
    /// received before.
    Piece,
    /// A message that would take more pieces than an answer can name.
    TooLarge,
    /// A piece of another message than the one being joined.
    OtherMessage,
}

impl fmt::Display for PacketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("truncated packet"),
            Self::Flags(flags) => write!(f, "unexpected packet flags {flags:x}"),
            Self::Compression(byte) => write!(f, "unknown compression byte {byte:02x}"),
            Self::Sequence => f.write_str("sequence number out of range"),
            Self::Piece => f.write_str("inconsistent piece"),
            Self::TooLarge => f.write_str("message too large to cut into pieces"),
            Self::OtherMessage => f.write_str("piece of another message"),
        }
    }
}

impl std::error::Error for PacketError {}

impl<'a> ServerMessage<'a> {
    pub fn read(mut bytes: &'a [u8]) -> Result<Self, PacketError> {
        Ok(Self {
            last_client_command: u32::from_le_bytes(take(&mut bytes)?),
            compression: Compression::read(&mut bytes)?,
            body: Body(bytes),
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        [
            &self.last_client_command.to_le_bytes()[..],
            &[self.compression as u8],
            self.body.0,
        ]
        .concat()
    }
}

impl<'a> ServerPacket<'a> {
    pub fn read(datagram: &'a [u8]) -> Result<Self, PacketError> {
        let (sequence, bytes) = read_whole_message_header(datagram)?;
        Ok(Self {
            sequence,
            message: ServerMessage::read(bytes)?,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, PacketError> {
        let header = header(WHOLE_MESSAGE, self.sequence)?;
        Ok([&header[..], &self.message.to_bytes()].concat())
    }
}

impl<'a> ClientPacket<'a> {
    pub fn read(datagram: &'a [u8]) -> Result<Self, PacketError> {
        let (sequence, mut bytes) = read_whole_message_header(datagram)?;
        let [low, high, unknown] = take(&mut bytes)?;
        Ok(Self {
            sequence,
            qport: u16::from_le_bytes([low, high]),
            unknown,
            last_server_message: u32::from_le_bytes(take(&mut bytes)?),
            last_server_command: u32::from_le_bytes(take(&mut bytes)?),
            compression: Compression::read(&mut bytes)?,
            body: Body(bytes),
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, PacketError> {
        let [low, high] = self.qport.to_le_bytes();
        Ok([
            &header(WHOLE_MESSAGE, self.sequence)?[..],
            &[low, high, self.unknown],
            &self.last_server_message.to_le_bytes(),
            &self.last_server_command.to_le_bytes(),
            &[self.compression as u8],
            self.body.0,
        ]
        .concat())
    }
}

/// The flags of a packet that holds a whole message.
const WHOLE_MESSAGE: u8 = 0;

/// The four bytes that start a packet.
pub(crate) fn header(flags: u8, sequence: u32) -> Result<[u8; 4], PacketError> {
    if sequence > MAX_SEQUENCE {
        return Err(PacketError::Sequence);
    }
    Ok((u32::from(flags) << 28 | sequence).to_le_bytes())
}

/// The sequence of a packet with a whole message, and what follows it.
fn read_whole_message_header(mut datagram: &[u8]) -> Result<(u32, &[u8]), PacketError> {
    let header = u32::from_le_bytes(take(&mut datagram)?);
    match (header >> 28) as u8 {
        WHOLE_MESSAGE => Ok((header & MAX_SEQUENCE, datagram)),
        flags => Err(PacketError::Flags(flags)),
    }
}

/// Takes the next `N` bytes.
pub(crate) fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], PacketError> {
    let (field, rest) = bytes.split_first_chunk().ok_or(PacketError::Truncated)?;
    *bytes = rest;
    Ok(*field)
}

#[cfg(test)]
mod tests;
