use proptest::prelude::*;

use super::*;

/// Written by hand, with invented values.
const PIECE: &[u8] = &[
    0x09, 0x00, 0x00, 0xc0, // sequence 9, flags c
    0x05, 0x05, // piece 5, the last one
    0xd0, 0x04, // a full piece holds 1232
    0x03, 0x00, // this one holds 3
    0xaa, 0xbb, 0xcc,
];

const ANSWERED: &[u8] = &[
    0x09, 0x00, 0x00, 0xa0, // sequence 9, flags a
    0x34, 0x12, // qport
    0x05, 0x05, 0xd0, 0x04, 0x03, 0x00, // the fields of the piece
    0x3f, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // pieces 0 to 5
];

pub(super) fn piece() -> Piece<'static> {
    Piece {
        sequence: 9,
        kind: PieceKind::OpeningState,
        number: 5,
        last: 5,
        data: Body(&[0xaa, 0xbb, 0xcc]),
    }
}

pub(super) fn message(length: usize) -> Vec<u8> {
    (0..length).map(|index| (index % 251) as u8).collect()
}

#[test]
fn a_piece_is_read() {
    // Act
    let read = Piece::read(PIECE);

    // Assert
    assert_eq!(read, Ok(piece()));
}

#[test]
fn a_piece_is_written() {
    // Arrange
    let piece = piece();

    // Act
    let written = piece.to_bytes();

    // Assert
    assert_eq!(written, Ok(PIECE.to_vec()));
}

#[test]
fn a_piece_is_answered_with_its_fields_and_the_pieces_received() {
    // Arrange
    let piece = piece();

    // Act
    let written = piece.answer(0x1234, 0b11_1111).to_bytes();

    // Assert
    assert_eq!(written, Ok(ANSWERED.to_vec()));
}

#[test]
fn an_answer_is_read() {
    // Arrange
    let answer = piece().answer(0x1234, 0b11_1111);

    // Act
    let read = PieceAnswer::read(ANSWERED);

    // Assert
    assert_eq!(read, Ok(answer));
}

#[test]
fn a_piece_of_a_large_update_has_its_own_flags() {
    // Arrange
    let update = Piece {
        kind: PieceKind::Update,
        ..piece()
    };

    // Act
    let written = update.to_bytes().unwrap();
    let read = Piece::read(&written);

    // Assert
    assert_eq!(written[3], 0x80);
    assert_eq!(read, Ok(update));
}

#[test]
fn a_message_is_cut_into_full_pieces_and_a_rest() {
    // Arrange
    let sent = message(6_260);

    // Act
    let datagrams = cut(9, PieceKind::OpeningState, &sent).unwrap();

    // Assert
    let sizes: Vec<usize> = datagrams
        .iter()
        .map(|datagram| Piece::read(datagram).unwrap().data.0.len())
        .collect();
    assert_eq!(sizes, [1_232, 1_232, 1_232, 1_232, 1_232, 100]);
}

#[test]
fn a_message_that_fills_its_pieces_has_no_rest() {
    // Arrange
    let sent = message(2 * PIECE_SIZE);

    // Act
    let datagrams = cut(9, PieceKind::OpeningState, &sent);

    // Assert
    assert_eq!(datagrams.unwrap().len(), 2);
}

#[test]
fn a_message_of_nothing_is_cut_into_no_piece() {
    // Act
    let datagrams = cut(9, PieceKind::OpeningState, &[]);

    // Assert
    assert_eq!(datagrams, Ok(Vec::new()));
}

#[test]
fn a_message_beyond_what_an_answer_can_name_is_refused() {
    // Arrange
    let too_large = message(MAX_PIECES * PIECE_SIZE + 1);

    // Act
    let result = cut(9, PieceKind::OpeningState, &too_large);

    // Assert
    assert_eq!(result, Err(PacketError::TooLarge));
}

#[test]
fn a_piece_whose_fields_contradict_each_other_is_refused() {
    // Byte to change, and its new value.
    let cases = [
        (4, 6),    // piece 6 when the last is 5
        (6, 0xd1), // another full size
        (8, 2),    // another size than the data
    ];
    for (offset, value) in cases {
        // Arrange
        let mut datagram = PIECE.to_vec();
        datagram[offset] = value;

        // Act
        let result = Piece::read(&datagram);

        // Assert
        assert_eq!(result, Err(PacketError::Piece), "byte {offset}");
    }
}

#[test]
fn a_piece_beyond_what_an_answer_can_name_is_refused() {
    // Arrange
    let beyond = Piece {
        number: 128,
        last: 128,
        ..piece()
    };

    // Act
    let result = beyond.to_bytes();

    // Assert
    assert_eq!(result, Err(PacketError::Piece));
}

#[test]
fn a_piece_beyond_what_an_answer_can_name_is_not_read() {
    // Arrange
    let mut datagram = PIECE.to_vec();
    // Piece 128, the last one.
    datagram[4..6].copy_from_slice(&[128, 128]);

    // Act
    let result = Piece::read(&datagram);

    // Assert
    assert_eq!(result, Err(PacketError::Piece));
}

#[test]
fn a_piece_larger_than_a_full_one_is_not_read() {
    // Arrange
    let data = [0; PIECE_SIZE + 1];
    // Size 1233, followed by as many bytes.
    let datagram = [&PIECE[..8], &[0xd1, 0x04], &data].concat();

    // Act
    let result = Piece::read(&datagram);

    // Assert
    assert_eq!(result, Err(PacketError::Piece));
}

#[test]
fn a_piece_larger_than_a_full_one_is_not_written() {
    // Arrange
    let data = [0; PIECE_SIZE + 1];
    let large = Piece {
        data: Body(&data),
        ..piece()
    };

    // Act
    let result = large.to_bytes();

    // Assert
    assert_eq!(result, Err(PacketError::Piece));
}

#[test]
fn a_piece_that_is_not_full_is_not_written_unless_it_is_the_last() {
    // Arrange
    // Piece 2 of 6 with 3 bytes would leave a hole in the message.
    let short = Piece {
        number: 2,
        ..piece()
    };

    // Act
    let result = short.to_bytes();

    // Assert
    assert_eq!(result, Err(PacketError::Piece));
}

#[test]
fn a_piece_that_is_not_full_is_not_read_unless_it_is_the_last() {
    // Arrange
    let mut datagram = PIECE.to_vec();
    // Piece 2 of 6.
    datagram[4] = 2;

    // Act
    let result = Piece::read(&datagram);

    // Assert
    assert_eq!(result, Err(PacketError::Piece));
}

#[test]
fn an_answer_whose_fields_contradict_each_other_is_refused() {
    // Byte to change, and its new value.
    let cases = [
        (6, 6),    // piece 6 when the last is 5
        (6, 2),    // a piece that is not full and not the last
        (8, 0xd1), // another full size
    ];
    for (offset, value) in cases {
        // Arrange
        let mut datagram = ANSWERED.to_vec();
        datagram[offset] = value;

        // Act
        let result = PieceAnswer::read(&datagram);

        // Assert
        assert_eq!(result, Err(PacketError::Piece), "byte {offset}");
    }
}

#[test]
fn a_piece_with_a_sequence_number_too_large_is_not_written() {
    // Arrange
    let too_large = Piece {
        sequence: MAX_SEQUENCE + 1,
        ..piece()
    };

    // Act
    let result = too_large.to_bytes();

    // Assert
    assert_eq!(result, Err(PacketError::Sequence));
}

#[test]
fn an_answer_with_a_sequence_number_too_large_is_not_written() {
    // Arrange
    let too_large = PieceAnswer {
        sequence: MAX_SEQUENCE + 1,
        ..piece().answer(0x1234, 0)
    };

    // Act
    let result = too_large.to_bytes();

    // Assert
    assert_eq!(result, Err(PacketError::Sequence));
}

#[test]
fn a_piece_with_other_flags_is_refused() {
    // Act
    // The flags of an answer.
    let result = Piece::read(ANSWERED);

    // Assert
    assert_eq!(result, Err(PacketError::Flags(0xa)));
}

#[test]
fn a_piece_cut_inside_its_fields_is_refused() {
    // 4 bytes of header and 6 of fields.
    for length in 0..10 {
        // Act
        let result = Piece::read(&PIECE[..length]);

        // Assert
        assert_eq!(result, Err(PacketError::Truncated), "{length}");
    }
}

#[test]
fn a_piece_with_less_data_than_announced_is_refused() {
    for length in 10..PIECE.len() {
        // Act
        let result = Piece::read(&PIECE[..length]);

        // Assert
        assert_eq!(result, Err(PacketError::Piece), "{length}");
    }
}

#[test]
fn an_answer_with_other_flags_is_refused() {
    // Act
    // The flags of a piece.
    let result = PieceAnswer::read(PIECE);

    // Assert
    assert_eq!(result, Err(PacketError::Flags(0xc)));
}

#[test]
fn an_answer_with_a_byte_too_many_is_refused() {
    // Arrange
    let datagram = [ANSWERED, &[0]].concat();

    // Act
    let result = PieceAnswer::read(&datagram);

    // Assert
    assert_eq!(result, Err(PacketError::Piece));
}

#[test]
fn an_answer_cut_short_is_refused() {
    for length in 0..ANSWERED.len() {
        // Act
        let result = PieceAnswer::read(&ANSWERED[..length]);

        // Assert
        assert_eq!(result, Err(PacketError::Truncated), "{length}");
    }
}

proptest! {
    #[test]
    fn random_bytes_never_panic(datagram in prop::collection::vec(any::<u8>(), 0..1_500)) {
        // Act
        let _ = PieceAnswer::read(&datagram);
        let _ = Piece::read(&datagram);
    }

    #[test]
    fn a_full_piece_with_random_fields_never_panics(
        mut datagram in prop::collection::vec(any::<u8>(), 28..1_500),
        is_last in any::<bool>(),
    ) {
        // Arrange
        // Force the flags, the size of a full piece and a number within
        // range, so that pieces are accepted too.
        let full_size = (PIECE_SIZE as u16).to_le_bytes();
        datagram[3] = 0xc0;
        datagram[5] %= MAX_PIECES as u8;
        datagram[4] = if is_last {
            datagram[5]
        } else {
            datagram[4] % (datagram[5] + 1)
        };
        datagram[6..8].copy_from_slice(&full_size);
        let size = (datagram.len() - 10) as u16;
        datagram[8..10].copy_from_slice(&size.to_le_bytes());

        // Act
        let _ = Piece::read(&datagram);
    }

    #[test]
    fn an_answer_with_any_fields_in_range_is_read(
        mut datagram in prop::collection::vec(any::<u8>(), 28),
    ) {
        // Arrange
        // The flags, a number within range and full sizes; the rest is
        // random.
        let full_size = (PIECE_SIZE as u16).to_le_bytes();
        datagram[3] = 0xa0;
        datagram[7] %= MAX_PIECES as u8;
        datagram[6] %= datagram[7] + 1;
        datagram[8..10].copy_from_slice(&full_size);
        datagram[10..12].copy_from_slice(&full_size);

        // Act
        let read = PieceAnswer::read(&datagram);

        // Assert
        prop_assert!(read.is_ok(), "{read:?}");
    }
}
