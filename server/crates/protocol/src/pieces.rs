//! A server message cut into pieces, and the answers of the client.
//!
//! All the pieces of a message share its sequence number; joined, their data
//! is the message, as [`ServerMessage::to_bytes`] writes it. The client
//! answers the pieces of an opening state with the four fields of their header
//! and one bit per piece received.
//!
//! Assumption: it does not answer those of a large update.
//!
//! Assumption: a message of more than 6 pieces works the same way. Sending a
//! piece again is not built, so a lost piece leaves the message incomplete.
//!
//! [`ServerMessage::to_bytes`]: crate::packet::ServerMessage::to_bytes

use std::fmt;

use crate::packet::{Body, MAX_SEQUENCE, PacketError, header, take};

/// The data of a full piece.
pub const PIECE_SIZE: usize = 1_232;

/// The answer of the client holds one bit per piece in 16 bytes. Assumption:
/// all of them can be used, the lowest bit of the first byte being piece 0.
pub const MAX_PIECES: usize = 128;

/// The flags of the client's answer.
const ANSWER: u8 = 0xa;

/// The flags of a piece. What sets the two apart is not described.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    /// A large update. Assumption: the client does not answer these.
    Update = 0x8,
    /// An opening state.
    OpeningState = 0xc,
}

/// One piece of a server message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece<'a> {
    pub sequence: u32,
    pub kind: PieceKind,
    /// From 0.
    pub number: u8,
    /// The number of the last piece of the message.
    pub last: u8,
    pub data: Body<'a>,
}

/// The answer of a client to a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PieceAnswer {
    /// Sequence of the message, not of the client.
    pub sequence: u32,
    pub qport: u16,
    /// Of the four fields of the piece answered. The full size, which is
    /// constant, is not kept.
    pub number: u8,
    pub last: u8,
    pub size: u16,
    /// Bit `n` is set once piece `n` is received.
    pub received: u128,
}

impl<'a> Piece<'a> {
    pub fn read(mut datagram: &'a [u8]) -> Result<Self, PacketError> {
        let header = u32::from_le_bytes(take(&mut datagram)?);
        let kind = match (header >> 28) as u8 {
            0x8 => PieceKind::Update,
            0xc => PieceKind::OpeningState,
            flags => return Err(PacketError::Flags(flags)),
        };
        let fields = Fields::read(&mut datagram)?;
        if datagram.len() != usize::from(fields.size) {
            return Err(PacketError::Piece);
        }
        Ok(Self {
            sequence: header & MAX_SEQUENCE,
            kind,
            number: fields.number,
            last: fields.last,
            data: Body(datagram),
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, PacketError> {
        let header = header(self.kind as u8, self.sequence)?;
        let fields = self.fields().to_bytes()?;
        Ok([&header[..], &fields, self.data.0].concat())
    }

    /// The answer to this piece, naming the pieces `received` so far.
    pub fn answer(&self, qport: u16, received: u128) -> PieceAnswer {
        let Fields { number, last, size } = self.fields();
        PieceAnswer {
            sequence: self.sequence,
            qport,
            number,
            last,
            size,
            received,
        }
    }

    fn fields(&self) -> Fields {
        Fields {
            number: self.number,
            last: self.last,
            // A length that does not fit is refused as too long.
            size: u16::try_from(self.data.0.len()).unwrap_or(u16::MAX),
        }
    }
}

impl PieceAnswer {
    pub fn read(mut datagram: &[u8]) -> Result<Self, PacketError> {
        let header = u32::from_le_bytes(take(&mut datagram)?);
        let flags = (header >> 28) as u8;
        if flags != ANSWER {
            return Err(PacketError::Flags(flags));
        }
        let qport = u16::from_le_bytes(take(&mut datagram)?);
        let Fields { number, last, size } = Fields::read(&mut datagram)?;
        let received = u128::from_le_bytes(take(&mut datagram)?);
        if !datagram.is_empty() {
            return Err(PacketError::Piece);
        }
        Ok(Self {
            sequence: header & MAX_SEQUENCE,
            qport,
            number,
            last,
            size,
            received,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, PacketError> {
        let header = header(ANSWER, self.sequence)?;
        let fields = Fields {
            number: self.number,
            last: self.last,
            size: self.size,
        };
        Ok([
            &header[..],
            &self.qport.to_le_bytes(),
            &fields.to_bytes()?,
            &self.received.to_le_bytes(),
        ]
        .concat())
    }
}

/// The four fields of a piece: its number, the last number, the size of a
/// full piece and its own size. Only those of the piece vary.
#[derive(Clone, Copy)]
struct Fields {
    number: u8,
    last: u8,
    size: u16,
}

impl Fields {
    fn read(bytes: &mut &[u8]) -> Result<Self, PacketError> {
        let [number, last] = take(bytes)?;
        let full_size = u16::from_le_bytes(take(bytes)?);
        let size = u16::from_le_bytes(take(bytes)?);
        if usize::from(full_size) != PIECE_SIZE {
            return Err(PacketError::Piece);
        }
        Self { number, last, size }.checked()
    }

    fn to_bytes(self) -> Result<[u8; 6], PacketError> {
        let Self { number, last, size } = self.checked()?;
        let [full_low, full_high] = (PIECE_SIZE as u16).to_le_bytes();
        let [low, high] = size.to_le_bytes();
        Ok([number, last, full_low, full_high, low, high])
    }

    fn checked(self) -> Result<Self, PacketError> {
        let size = usize::from(self.size);
        let fits = self.number <= self.last
            && usize::from(self.last) < MAX_PIECES
            && size <= PIECE_SIZE
            // Every piece but the last one is full.
            && (self.number == self.last || size == PIECE_SIZE);
        fits.then_some(self).ok_or(PacketError::Piece)
    }
}

/// Cuts a message into the datagrams of its pieces: full ones, then the rest.
///
/// The size from which a message has to be cut is not described, so the
/// caller decides what to cut.
///
/// Assumptions: a message that fills its last piece has no empty one after
/// it, and a short message can be a single piece.
pub fn cut(sequence: u32, kind: PieceKind, message: &[u8]) -> Result<Vec<Vec<u8>>, PacketError> {
    if message.len() > MAX_PIECES * PIECE_SIZE {
        return Err(PacketError::TooLarge);
    }
    let pieces = message.chunks(PIECE_SIZE);
    let last = pieces.len().saturating_sub(1) as u8;
    pieces
        .zip(0..)
        .map(|(data, number)| {
            let piece = Piece {
                sequence,
                kind,
                number,
                last,
                data: Body(data),
            };
            piece.to_bytes()
        })
        .collect()
}

/// The pieces of one message that a client has received so far.
#[derive(Default)]
pub struct Reassembly {
    sequence: u32,
    pieces: Vec<Option<Box<[u8]>>>,
}

impl fmt::Debug for Reassembly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Reassembly(message {})", self.sequence)
    }
}

impl Reassembly {
    /// Takes a piece, and returns the bits to answer it with.
    pub fn add(&mut self, piece: &Piece<'_>) -> Result<u128, PacketError> {
        let Fields { number, last, .. } = piece.fields().checked()?;
        let count = usize::from(last) + 1;
        if self.pieces.is_empty() {
            self.sequence = piece.sequence;
            self.pieces.resize(count, None);
        }
        if piece.sequence != self.sequence {
            return Err(PacketError::OtherMessage);
        }
        if count != self.pieces.len() {
            return Err(PacketError::Piece);
        }
        self.pieces[usize::from(number)].get_or_insert_with(|| piece.data.0.into());
        Ok(self.received())
    }

    /// The message, once no piece is missing.
    pub fn message(&self) -> Option<Vec<u8>> {
        if self.pieces.is_empty() || self.pieces.contains(&None) {
            return None;
        }
        let pieces: Vec<&[u8]> = self.pieces.iter().flatten().map(AsRef::as_ref).collect();
        Some(pieces.concat())
    }

    fn received(&self) -> u128 {
        let pieces = self.pieces.iter().enumerate();
        pieces
            .filter(|(_, piece)| piece.is_some())
            .fold(0, |received, (number, _)| received | 1 << number)
    }
}

#[cfg(test)]
mod tests {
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

    fn piece() -> Piece<'static> {
        Piece {
            sequence: 9,
            kind: PieceKind::OpeningState,
            number: 5,
            last: 5,
            data: Body(&[0xaa, 0xbb, 0xcc]),
        }
    }

    fn message(length: usize) -> Vec<u8> {
        (0..length).map(|index| (index % 251) as u8).collect()
    }

    /// Joins the datagrams as a client does, and returns the bits of each
    /// answer.
    fn join(datagrams: &[Vec<u8>], reassembly: &mut Reassembly) -> Vec<u128> {
        let add = |datagram: &Vec<u8>| reassembly.add(&Piece::read(datagram).unwrap()).unwrap();
        datagrams.iter().map(add).collect()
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
    fn the_client_names_every_piece_received_so_far() {
        // Arrange
        let datagrams = cut(9, PieceKind::OpeningState, &message(6_260)).unwrap();
        let mut reassembly = Reassembly::default();

        // Act
        let answers = join(&datagrams[..5], &mut reassembly);
        let joined = reassembly.message();

        // Assert
        assert_eq!(answers, [0x01, 0x03, 0x07, 0x0f, 0x1f]);
        assert_eq!(joined, None);
    }

    #[test]
    fn the_client_gets_the_message_back_with_the_last_piece() {
        // Arrange
        let sent = message(6_260);
        let datagrams = cut(9, PieceKind::OpeningState, &sent).unwrap();
        let mut reassembly = Reassembly::default();
        join(&datagrams[..5], &mut reassembly);

        // Act
        let answers = join(&datagrams[5..], &mut reassembly);
        let joined = reassembly.message();

        // Assert
        assert_eq!(answers, [0x3f]);
        assert_eq!(joined, Some(sent));
    }

    #[test]
    fn the_largest_message_is_named_whole_by_its_last_answer() {
        // Arrange
        let largest = message(MAX_PIECES * PIECE_SIZE);
        let datagrams = cut(9, PieceKind::OpeningState, &largest).unwrap();
        let mut reassembly = Reassembly::default();

        // Act
        let answers = join(&datagrams, &mut reassembly);

        // Assert
        assert_eq!(answers.last(), Some(&u128::MAX));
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
    fn a_piece_that_is_not_full_is_not_joined_unless_it_is_the_last() {
        // Arrange
        // Piece 2 of 6 with 3 bytes would leave a hole in the message.
        let short = Piece {
            number: 2,
            ..piece()
        };
        let mut reassembly = Reassembly::default();

        // Act
        let result = reassembly.add(&short);

        // Assert
        assert_eq!(result, Err(PacketError::Piece));
    }

    #[test]
    fn a_piece_of_another_message_is_not_mixed_in() {
        // Arrange
        let mut reassembly = Reassembly::default();
        reassembly.add(&piece()).unwrap();
        let other = Piece {
            sequence: 10,
            ..piece()
        };

        // Act
        let result = reassembly.add(&other);

        // Assert
        assert_eq!(result, Err(PacketError::OtherMessage));
    }

    #[test]
    fn a_piece_that_counts_the_pieces_differently_is_refused() {
        // Arrange
        let mut reassembly = Reassembly::default();
        reassembly.add(&piece()).unwrap();
        let shorter = Piece {
            number: 4,
            last: 4,
            ..piece()
        };

        // Act
        let result = reassembly.add(&shorter);

        // Assert
        assert_eq!(result, Err(PacketError::Piece));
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
        // E01-REQ-08
        #[test]
        fn random_bytes_never_panic(datagram in prop::collection::vec(any::<u8>(), 0..1_500)) {
            // Act
            let _ = PieceAnswer::read(&datagram);
            let _ = Piece::read(&datagram);
        }

        // E01-REQ-08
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

        // E01-REQ-08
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

        #[test]
        fn pieces_join_in_any_order(length in 1..20_000_usize, rotation in 0..20_usize) {
            // Arrange
            let sent = message(length);
            let mut datagrams = cut(9, PieceKind::Update, &sent).unwrap();
            let count = datagrams.len();
            datagrams.rotate_left(rotation % count);
            datagrams.reverse();
            let mut reassembly = Reassembly::default();

            // Act
            join(&datagrams, &mut reassembly);
            let joined = reassembly.message();

            // Assert
            prop_assert_eq!(joined, Some(sent));
        }
    }
}
