//! The client side: joins the pieces of one message.

use std::fmt;

use super::{Fields, Piece};
use crate::numbered::{self, Pieces};
use crate::packet::PacketError;

/// The pieces of one message that a client has received so far.
#[derive(Default)]
pub struct Reassembly {
    sequence: u32,
    pieces: Pieces,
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
        }
        if piece.sequence != self.sequence {
            return Err(PacketError::OtherMessage);
        }
        if !numbered::agrees(&self.pieces, count) {
            return Err(PacketError::Piece);
        }
        numbered::keep(&mut self.pieces, number, count, piece.data.0);
        Ok(numbered::mask(&self.pieces, Option::is_some))
    }

    /// The message, once no piece is missing.
    pub fn message(&self) -> Option<Vec<u8>> {
        numbered::joined(&self.pieces)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::packet::Body;
    use crate::pieces::tests::{message, piece};
    use crate::pieces::{MAX_PIECES, PIECE_SIZE, PieceKind, cut};

    /// Joins the datagrams as a client does, and returns the bits of each
    /// answer.
    fn join(datagrams: &[Vec<u8>], reassembly: &mut Reassembly) -> Vec<u128> {
        let add = |datagram: &Vec<u8>| reassembly.add(&Piece::read(datagram).unwrap()).unwrap();
        datagrams.iter().map(add).collect()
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
    fn a_client_with_no_piece_yet_has_no_message() {
        // Arrange
        let reassembly = Reassembly::default();

        // Act
        let joined = reassembly.message();

        // Assert
        assert_eq!(joined, None);
    }

    #[test]
    fn a_short_message_is_a_single_piece() {
        // Arrange
        let sent = message(3);
        let datagrams = cut(9, PieceKind::OpeningState, &sent).unwrap();
        let mut reassembly = Reassembly::default();

        // Act
        let answers = join(&datagrams, &mut reassembly);
        let joined = reassembly.message();

        // Assert
        assert_eq!(answers, [0b1]);
        assert_eq!(joined, Some(sent));
    }

    #[test]
    fn a_piece_received_again_keeps_the_first_copy() {
        // Arrange
        let sent = message(PIECE_SIZE + 3);
        let datagrams = cut(9, PieceKind::OpeningState, &sent).unwrap();
        let mut reassembly = Reassembly::default();
        join(&datagrams[1..], &mut reassembly);
        let other = Piece {
            data: Body(&[0xaa; 3]),
            ..Piece::read(&datagrams[1]).unwrap()
        };

        // Act
        let answer = reassembly.add(&other);
        join(&datagrams[..1], &mut reassembly);
        let joined = reassembly.message();

        // Assert
        assert_eq!(answer, Ok(0b10));
        assert_eq!(joined, Some(sent));
    }

    #[test]
    fn a_refused_piece_does_not_start_a_message() {
        // Arrange
        // Piece 2 of 6 with 3 bytes is refused.
        let short = Piece {
            number: 2,
            ..piece()
        };
        let next = Piece {
            sequence: 10,
            ..piece()
        };
        let mut reassembly = Reassembly::default();
        reassembly.add(&short).unwrap_err();

        // Act
        let answer = reassembly.add(&next);

        // Assert
        assert_eq!(answer, Ok(0b10_0000));
    }

    #[test]
    fn a_piece_refused_for_its_count_changes_nothing() {
        // Arrange
        let mut reassembly = Reassembly::default();
        reassembly.add(&piece()).unwrap();
        let shorter = Piece {
            number: 4,
            last: 4,
            ..piece()
        };
        reassembly.add(&shorter).unwrap_err();
        let first = Piece {
            number: 0,
            data: Body(&[0; PIECE_SIZE]),
            ..piece()
        };

        // Act
        let answer = reassembly.add(&first);

        // Assert
        // The answer still names piece 5.
        assert_eq!(answer, Ok(0b10_0001));
    }

    proptest! {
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
