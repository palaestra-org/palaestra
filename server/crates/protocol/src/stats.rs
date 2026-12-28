//! Reassembly of the `stats` upload, which a client sends in pieces while it
//! joins. The server answers each piece with the mask of those still
//! missing.
//!
//! Joined, the pieces are one raw deflate stream, assumed to hold the player's
//! saved statistics and classes. Nothing reads it yet, so it stays compressed
//! and is never printed.

use std::fmt;

/// The size of a full piece.
const MAX_PIECE_SIZE: usize = 1_224;

/// One bit of the mask per piece.
const MAX_PIECES: u8 = 64;

/// Why a piece is refused. A refused piece changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsError {
    /// No piece, or more than the limit.
    PieceCount,
    /// The number of pieces differs from the earlier ones.
    CountChanged,
    /// The piece number is not below the number of pieces.
    PieceNumber,
    TooLarge,
}

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::PieceCount => "stats upload with an impossible number of pieces",
            Self::CountChanged => "stats piece with a new number of pieces",
            Self::PieceNumber => "stats piece outside the upload",
            Self::TooLarge => "stats piece too large",
        })
    }
}

impl std::error::Error for StatsError {}

/// The pieces that one client has sent so far.
#[derive(Default)]
pub struct StatsUpload {
    pieces: Vec<Option<Box<[u8]>>>,
}

impl fmt::Debug for StatsUpload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StatsUpload({} pieces)", self.pieces.len())
    }
}

impl StatsUpload {
    /// Takes piece `number`, from 0, of `count`, and returns the mask to
    /// answer with: bit `n` is set while piece `n` is missing.
    pub fn add(&mut self, number: u8, count: u8, data: &[u8]) -> Result<u64, StatsError> {
        if count == 0 || count > MAX_PIECES {
            return Err(StatsError::PieceCount);
        }
        if !self.pieces.is_empty() && self.pieces.len() != usize::from(count) {
            return Err(StatsError::CountChanged);
        }
        if number >= count {
            return Err(StatsError::PieceNumber);
        }
        if data.len() > MAX_PIECE_SIZE {
            return Err(StatsError::TooLarge);
        }

        self.pieces.resize(usize::from(count), None);
        self.pieces[usize::from(number)].get_or_insert_with(|| data.into());
        Ok(self.missing())
    }

    /// The pieces in order, once none is missing.
    pub fn joined(&self) -> Option<Vec<u8>> {
        if self.pieces.is_empty() || self.missing() != 0 {
            return None;
        }
        let pieces: Vec<&[u8]> = self.pieces.iter().flatten().map(AsRef::as_ref).collect();
        Some(pieces.concat())
    }

    fn missing(&self) -> u64 {
        let pieces = self.pieces.iter().enumerate();
        pieces
            .filter(|(_, piece)| piece.is_none())
            .fold(0, |mask, (number, _)| mask | 1 << number)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn each_piece_is_answered_with_the_mask_of_those_missing() {
        // Arrange
        let mut upload = StatsUpload::default();

        // Act
        let masks: Vec<u64> = (0..6)
            .map(|number| upload.add(number, 6, &[number]).unwrap())
            .collect();
        let joined = upload.joined();

        // Assert
        assert_eq!(masks, [62, 60, 56, 48, 32, 0]);
        assert_eq!(joined, Some(vec![0, 1, 2, 3, 4, 5]));
    }

    #[test]
    fn an_upload_of_one_piece_is_complete_at_once() {
        // Arrange
        let mut upload = StatsUpload::default();

        // Act
        let missing = upload.add(0, 1, b"ab");
        let joined = upload.joined();

        // Assert
        assert_eq!(missing, Ok(0));
        assert_eq!(joined, Some(b"ab".to_vec()));
    }

    #[test]
    fn an_upload_with_a_piece_missing_joins_nothing() {
        // Arrange
        let mut upload = StatsUpload::default();

        // Act
        let after_the_third = upload.add(2, 3, b"ef");
        let after_the_first = upload.add(0, 3, b"ab");
        let joined = upload.joined();

        // Assert
        assert_eq!(after_the_third, Ok(0b011));
        assert_eq!(after_the_first, Ok(0b010));
        assert_eq!(joined, None);
    }

    #[test]
    fn pieces_join_in_order_however_they_arrive() {
        // Arrange
        let mut upload = StatsUpload::default();
        upload.add(2, 3, b"ef").unwrap();
        upload.add(0, 3, b"ab").unwrap();

        // Act
        let missing = upload.add(1, 3, b"cd");
        let joined = upload.joined();

        // Assert
        assert_eq!(missing, Ok(0));
        assert_eq!(joined, Some(b"abcdef".to_vec()));
    }

    #[test]
    fn a_repeated_piece_keeps_the_first_copy() {
        // Arrange
        let mut upload = StatsUpload::default();
        upload.add(2, 3, b"ef").unwrap();
        upload.add(0, 3, b"ab").unwrap();

        // Act
        let missing = upload.add(0, 3, b"zz");
        upload.add(1, 3, b"cd").unwrap();
        let joined = upload.joined();

        // Assert
        assert_eq!(missing, Ok(0b010));
        assert_eq!(joined, Some(b"abcdef".to_vec()));
    }

    #[test]
    fn a_piece_that_does_not_fit_is_refused_and_changes_nothing() {
        // Arrange
        let mut upload = StatsUpload::default();

        // Act
        // Each refused piece has another count than the upload that follows.
        let no_piece = upload.add(0, 0, &[]);
        let too_many = upload.add(0, 65, &[]);
        let beyond = upload.add(3, 3, &[]);
        let too_large = upload.add(0, 3, &[0; 1_225]);
        let joined = upload.joined();
        let next = upload.add(0, 2, &[0; 1_224]);

        // Assert
        assert_eq!(no_piece, Err(StatsError::PieceCount));
        assert_eq!(too_many, Err(StatsError::PieceCount));
        assert_eq!(beyond, Err(StatsError::PieceNumber));
        assert_eq!(too_large, Err(StatsError::TooLarge));
        assert_eq!(joined, None);
        assert_eq!(next, Ok(0b10));
    }

    #[test]
    fn a_piece_with_another_count_is_refused_and_changes_nothing() {
        // Arrange
        let mut upload = StatsUpload::default();
        upload.add(0, 2, &[0; 1_224]).unwrap();

        // Act
        let changed = upload.add(1, 3, &[]);
        let next = upload.add(1, 2, &[]);

        // Assert
        assert_eq!(changed, Err(StatsError::CountChanged));
        assert_eq!(next, Ok(0));
    }

    #[test]
    fn the_largest_upload_still_has_a_mask() {
        // Arrange
        let mut upload = StatsUpload::default();

        // Act
        let missing = upload.add(0, 64, &[]);

        // Assert
        assert_eq!(missing, Ok(u64::MAX - 1));
    }

    #[test]
    fn the_largest_upload_joins_every_piece() {
        // Arrange
        let mut upload = StatsUpload::default();
        for number in 0..63 {
            upload.add(number, 64, &[number; 1_224]).unwrap();
        }

        // Act
        let missing = upload.add(63, 64, &[63; 1_224]);
        let joined = upload.joined().unwrap();

        // Assert
        assert_eq!(missing, Ok(0));
        assert_eq!(joined.len(), 78_336);
        assert_eq!(joined[78_335], 63);
    }

    proptest! {
        #[test]
        fn any_series_of_pieces_never_panics(
            pieces in prop::collection::vec(
                (any::<u8>(), 0..70_u8, prop::collection::vec(any::<u8>(), 0..1_300)),
                0..20,
            )
        ) {
            // Arrange
            let mut upload = StatsUpload::default();

            // Act
            for (number, count, data) in pieces {
                let _ = upload.add(number, count, &data);
                let _ = upload.joined();
            }
        }
    }
}
