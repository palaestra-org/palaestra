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
        let mut upload = StatsUpload::default();

        let masks: Vec<u64> = (0..6)
            .map(|number| upload.add(number, 6, &[number]).unwrap())
            .collect();

        assert_eq!(masks, [62, 60, 56, 48, 32, 0]);
        assert_eq!(upload.joined(), Some(vec![0, 1, 2, 3, 4, 5]));
    }

    #[test]
    fn pieces_join_in_order_however_they_arrive() {
        let mut upload = StatsUpload::default();
        assert_eq!(upload.add(2, 3, b"ef"), Ok(0b011));
        assert_eq!(upload.add(0, 3, b"ab"), Ok(0b010));
        assert_eq!(upload.joined(), None);

        // A repeated piece keeps the first copy.
        assert_eq!(upload.add(0, 3, b"zz"), Ok(0b010));
        assert_eq!(upload.add(1, 3, b"cd"), Ok(0));

        assert_eq!(upload.joined(), Some(b"abcdef".to_vec()));
    }

    #[test]
    fn a_piece_that_does_not_fit_is_refused_and_changes_nothing() {
        let mut upload = StatsUpload::default();
        // Each refused piece has another count than the upload that follows.
        assert_eq!(upload.add(0, 0, &[]), Err(StatsError::PieceCount));
        assert_eq!(upload.add(0, 65, &[]), Err(StatsError::PieceCount));
        assert_eq!(upload.add(3, 3, &[]), Err(StatsError::PieceNumber));
        assert_eq!(
            upload.add(0, 3, &[0; MAX_PIECE_SIZE + 1]),
            Err(StatsError::TooLarge)
        );
        assert_eq!(upload.joined(), None);

        assert_eq!(upload.add(0, 2, &[0; MAX_PIECE_SIZE]), Ok(0b10));
        assert_eq!(upload.add(1, 3, &[]), Err(StatsError::CountChanged));
        assert_eq!(upload.add(1, 2, &[]), Ok(0));
    }

    #[test]
    fn the_largest_upload_still_has_a_mask() {
        let mut upload = StatsUpload::default();

        assert_eq!(upload.add(0, 64, &[]), Ok(u64::MAX - 1));
    }

    proptest! {
        // E01-REQ-08
        #[test]
        fn any_series_of_pieces_never_panics(
            pieces in prop::collection::vec(
                (any::<u8>(), 0..70_u8, prop::collection::vec(any::<u8>(), 0..1_300)),
                0..20,
            )
        ) {
            let mut upload = StatsUpload::default();
            for (number, count, data) in pieces {
                let _ = upload.add(number, count, &data);
                let _ = upload.joined();
            }
        }
    }
}
