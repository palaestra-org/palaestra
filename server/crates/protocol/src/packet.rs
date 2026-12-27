//! The envelope of the packets exchanged once a client is connected.
//!
//! A packet starts with four bytes: a sequence number in the low 28 bits and
//! flags in the high 4. Each side numbers its messages from 1. Flags 0 mark
//! a whole message. Integers are little-endian.
//!
//! The number of the last message received is in the clear, so the server
//! can choose a delta baseline without reading a body. Bodies are carried as
//! they are: reading a compressed one is not possible yet.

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
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Written by hand, with invented values.
    const CLIENT: &[u8] = &[
        0x05, 0x00, 0x00, 0x00, // sequence 5, flags 0
        0x34, 0x12, // qport
        0x80, // unknown
        0x02, 0x01, 0x00, 0x00, // last server message 258
        0x07, 0x00, 0x00, 0x00, // last server command 7
        0x01, // compressed
        0xaa, 0xbb, // body
    ];

    const SERVER: &[u8] = &[
        0x2a, 0x00, 0x00, 0x00, // sequence 42, flags 0
        0x03, 0x00, 0x00, 0x00, // last client command 3
        0x00, // clear
        0xaa, 0xbb, // body
    ];

    fn client() -> ClientPacket<'static> {
        ClientPacket {
            sequence: 5,
            qport: 0x1234,
            unknown: 0x80,
            last_server_message: 258,
            last_server_command: 7,
            compression: Compression::Compressed,
            body: Body(&[0xaa, 0xbb]),
        }
    }

    fn server() -> ServerPacket<'static> {
        ServerPacket {
            sequence: 42,
            message: ServerMessage {
                last_client_command: 3,
                compression: Compression::Clear,
                body: Body(&[0xaa, 0xbb]),
            },
        }
    }

    #[test]
    fn a_client_packet_is_read_and_written() {
        assert_eq!(ClientPacket::read(CLIENT), Ok(client()));
        assert_eq!(client().to_bytes(), Ok(CLIENT.to_vec()));
    }

    #[test]
    fn a_server_packet_is_read_and_written() {
        assert_eq!(ServerPacket::read(SERVER), Ok(server()));
        assert_eq!(server().to_bytes(), Ok(SERVER.to_vec()));
    }

    #[test]
    fn a_packet_shorter_than_its_fixed_fields_is_refused() {
        // 16 fixed bytes from a client, 9 from a server.
        for length in 0..16 {
            let result = ClientPacket::read(&CLIENT[..length]);
            assert_eq!(result, Err(PacketError::Truncated), "{length}");
        }
        for length in 0..9 {
            let result = ServerPacket::read(&SERVER[..length]);
            assert_eq!(result, Err(PacketError::Truncated), "{length}");
        }
    }

    #[test]
    fn a_packet_with_other_flags_is_not_a_whole_message() {
        let mut piece = SERVER.to_vec();
        piece[3] = 0xc0;
        assert_eq!(ServerPacket::read(&piece), Err(PacketError::Flags(0xc)));
        // A connection message, which starts with `ff ff ff ff`.
        assert_eq!(
            ClientPacket::read(&[0xff; 20]),
            Err(PacketError::Flags(0xf))
        );
    }

    #[test]
    fn an_unknown_compression_byte_is_refused() {
        let mut packet = SERVER.to_vec();
        packet[8] = 0x02;

        assert_eq!(
            ServerPacket::read(&packet),
            Err(PacketError::Compression(2))
        );
    }

    #[test]
    fn a_sequence_number_never_spills_into_the_flags() {
        let largest = ServerPacket {
            sequence: MAX_SEQUENCE,
            ..server()
        };
        let written = largest.to_bytes().unwrap();
        assert_eq!(written[..4], [0xff, 0xff, 0xff, 0x0f]);
        assert_eq!(ServerPacket::read(&written), Ok(largest));

        let too_large = ServerPacket {
            sequence: MAX_SEQUENCE + 1,
            ..server()
        };
        assert_eq!(too_large.to_bytes(), Err(PacketError::Sequence));
    }

    #[test]
    fn printing_a_packet_shows_no_body() {
        let printed = format!("{:?} {:?}", client(), server());

        assert!(printed.contains("Body(2 bytes)"), "{printed}");
        assert!(!printed.contains("170"), "{printed}");
    }

    proptest! {
        #[test]
        fn any_packet_survives_being_written_and_read(
            sequence in 0..=MAX_SEQUENCE,
            qport in any::<u16>(),
            unknown in any::<u8>(),
            (first, second) in any::<(u32, u32)>(),
            compressed in any::<bool>(),
            body in prop::collection::vec(any::<u8>(), 0..2_000),
        ) {
            let compression = if compressed {
                Compression::Compressed
            } else {
                Compression::Clear
            };
            let client = ClientPacket {
                sequence,
                qport,
                unknown,
                last_server_message: first,
                last_server_command: second,
                compression,
                body: Body(&body),
            };
            let written = client.to_bytes().unwrap();
            prop_assert_eq!(ClientPacket::read(&written), Ok(client));

            let server = ServerPacket {
                sequence,
                message: ServerMessage {
                    last_client_command: first,
                    compression,
                    body: Body(&body),
                },
            };
            let written = server.to_bytes().unwrap();
            prop_assert_eq!(ServerPacket::read(&written), Ok(server));
        }

        // E01-REQ-08
        #[test]
        fn random_bytes_never_panic(
            mut datagram in prop::collection::vec(any::<u8>(), 0..2_000),
        ) {
            let _ = ClientPacket::read(&datagram);
            let _ = ServerPacket::read(&datagram);
            // Force the flags, so that the other fields get random values too.
            if datagram.len() > 3 {
                datagram[3] &= 0x0f;
                let _ = ClientPacket::read(&datagram);
                let _ = ServerPacket::read(&datagram);
            }
        }
    }
}
