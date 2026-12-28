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
