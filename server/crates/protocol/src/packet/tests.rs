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
fn a_client_packet_is_read() {
    // Act
    let read = ClientPacket::read(CLIENT);

    // Assert
    assert_eq!(read, Ok(client()));
}

#[test]
fn a_client_packet_is_written() {
    // Arrange
    let packet = client();

    // Act
    let written = packet.to_bytes();

    // Assert
    assert_eq!(written, Ok(CLIENT.to_vec()));
}

#[test]
fn a_server_packet_is_read() {
    // Act
    let read = ServerPacket::read(SERVER);

    // Assert
    assert_eq!(read, Ok(server()));
}

#[test]
fn a_server_packet_is_written() {
    // Arrange
    let packet = server();

    // Act
    let written = packet.to_bytes();

    // Assert
    assert_eq!(written, Ok(SERVER.to_vec()));
}

#[test]
fn a_client_packet_shorter_than_its_fixed_fields_is_refused() {
    // 16 fixed bytes.
    for length in 0..16 {
        // Act
        let result = ClientPacket::read(&CLIENT[..length]);

        // Assert
        assert_eq!(result, Err(PacketError::Truncated), "{length}");
    }
}

#[test]
fn a_server_packet_shorter_than_its_fixed_fields_is_refused() {
    // 9 fixed bytes.
    for length in 0..9 {
        // Act
        let result = ServerPacket::read(&SERVER[..length]);

        // Assert
        assert_eq!(result, Err(PacketError::Truncated), "{length}");
    }
}

#[test]
fn a_client_packet_with_an_empty_body_is_read() {
    // Arrange
    // The 16 fixed bytes alone.
    let datagram = &CLIENT[..16];

    // Act
    let read = ClientPacket::read(datagram);

    // Assert
    let empty = ClientPacket {
        body: Body(&[]),
        ..client()
    };
    assert_eq!(read, Ok(empty));
}

#[test]
fn a_server_packet_with_an_empty_body_is_read() {
    // Arrange
    // The 9 fixed bytes alone.
    let datagram = &SERVER[..9];

    // Act
    let read = ServerPacket::read(datagram);

    // Assert
    let mut empty = server();
    empty.message.body = Body(&[]);
    assert_eq!(read, Ok(empty));
}

#[test]
fn a_packet_with_other_flags_is_not_a_whole_message() {
    // Arrange
    let mut piece = SERVER.to_vec();
    piece[3] = 0xc0;

    // Act
    let result = ServerPacket::read(&piece);

    // Assert
    assert_eq!(result, Err(PacketError::Flags(0xc)));
}

#[test]
fn the_lowest_flag_alone_is_refused() {
    // Arrange
    let mut packet = SERVER.to_vec();
    packet[3] = 0x10;

    // Act
    let result = ServerPacket::read(&packet);

    // Assert
    assert_eq!(result, Err(PacketError::Flags(1)));
}

#[test]
fn a_connection_message_is_not_a_packet_in_game() {
    // Arrange
    // A connection message starts with `ff ff ff ff`.
    let datagram = [0xff; 20];

    // Act
    let result = ClientPacket::read(&datagram);

    // Assert
    assert_eq!(result, Err(PacketError::Flags(0xf)));
}

#[test]
fn an_unknown_compression_byte_is_refused() {
    // Arrange
    let mut packet = SERVER.to_vec();
    packet[8] = 0x02;

    // Act
    let result = ServerPacket::read(&packet);

    // Assert
    assert_eq!(result, Err(PacketError::Compression(2)));
}

#[test]
fn a_client_packet_with_an_unknown_compression_byte_is_refused() {
    // Arrange
    let mut packet = CLIENT.to_vec();
    packet[15] = 0x02;

    // Act
    let result = ClientPacket::read(&packet);

    // Assert
    assert_eq!(result, Err(PacketError::Compression(2)));
}

#[test]
fn a_sequence_number_never_spills_into_the_flags() {
    // Arrange
    let largest = ServerPacket {
        sequence: MAX_SEQUENCE,
        ..server()
    };

    // Act
    let written = largest.to_bytes().unwrap();
    let read = ServerPacket::read(&written);

    // Assert
    assert_eq!(written[..4], [0xff, 0xff, 0xff, 0x0f]);
    assert_eq!(read, Ok(largest));
}

#[test]
fn a_sequence_number_too_large_is_not_written() {
    // Arrange
    let too_large = ServerPacket {
        sequence: MAX_SEQUENCE + 1,
        ..server()
    };

    // Act
    let result = too_large.to_bytes();

    // Assert
    assert_eq!(result, Err(PacketError::Sequence));
}

#[test]
fn a_client_sequence_number_too_large_is_not_written() {
    // Arrange
    let too_large = ClientPacket {
        sequence: MAX_SEQUENCE + 1,
        ..client()
    };

    // Act
    let result = too_large.to_bytes();

    // Assert
    assert_eq!(result, Err(PacketError::Sequence));
}

#[test]
fn printing_a_packet_shows_no_body() {
    // Arrange
    let (client, server) = (client(), server());

    // Act
    let printed = format!("{client:?} {server:?}");

    // Assert
    assert_eq!(
        printed,
        "ClientPacket { sequence: 5, qport: 4660, unknown: 128, \
         last_server_message: 258, last_server_command: 7, \
         compression: Compressed, body: Body(2 bytes) } \
         ServerPacket { sequence: 42, message: ServerMessage { \
         last_client_command: 3, compression: Clear, body: Body(2 bytes) } }"
    );
}

proptest! {
    #[test]
    fn any_client_packet_survives_being_written_and_read(
        sequence in 0..=MAX_SEQUENCE,
        qport in any::<u16>(),
        unknown in any::<u8>(),
        (first, second) in any::<(u32, u32)>(),
        compressed in any::<bool>(),
        body in prop::collection::vec(any::<u8>(), 0..2_000),
    ) {
        // Arrange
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

        // Act
        let written = client.to_bytes().unwrap();
        let read = ClientPacket::read(&written);

        // Assert
        prop_assert_eq!(read, Ok(client));
    }

    #[test]
    fn any_server_packet_survives_being_written_and_read(
        sequence in 0..=MAX_SEQUENCE,
        last_client_command in any::<u32>(),
        compressed in any::<bool>(),
        body in prop::collection::vec(any::<u8>(), 0..2_000),
    ) {
        // Arrange
        let compression = if compressed {
            Compression::Compressed
        } else {
            Compression::Clear
        };
        let server = ServerPacket {
            sequence,
            message: ServerMessage {
                last_client_command,
                compression,
                body: Body(&body),
            },
        };

        // Act
        let written = server.to_bytes().unwrap();
        let read = ServerPacket::read(&written);

        // Assert
        prop_assert_eq!(read, Ok(server));
    }

    #[test]
    fn random_bytes_never_panic(
        datagram in prop::collection::vec(any::<u8>(), 0..2_000),
    ) {
        // Act
        let _ = ClientPacket::read(&datagram);
        let _ = ServerPacket::read(&datagram);
    }

    #[test]
    fn random_fields_behind_the_flags_of_a_whole_message_never_panic(
        mut datagram in prop::collection::vec(any::<u8>(), 0..2_000),
    ) {
        // Arrange
        // Force the flags, so that the other fields get random values too.
        if datagram.len() > 3 {
            datagram[3] &= 0x0f;
        }

        // Act
        let _ = ClientPacket::read(&datagram);
        let _ = ServerPacket::read(&datagram);
    }
}
