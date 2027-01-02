//! Pieces numbered from 0, kept until none is missing: what a large server
//! message is cut into, and what a `stats` upload comes in. Each user checks
//! the number, the count and the size of a piece before keeping it.

/// The pieces received so far, by number.
#[derive(Default)]
pub(crate) struct Pieces(Vec<Option<Box<[u8]>>>);

impl Pieces {
    /// The number of pieces of the whole, or 0 before the first one.
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether a piece out of `count` agrees with those already kept.
    pub(crate) fn agrees(&self, count: usize) -> bool {
        self.is_empty() || self.len() == count
    }

    /// Keeps piece `number` of `count`. A piece sent again keeps its first
    /// copy.
    pub(crate) fn keep(&mut self, number: u8, count: usize, data: &[u8]) {
        self.0.resize(count, None);
        self.0[usize::from(number)].get_or_insert_with(|| data.into());
    }

    /// Bit `n` is set once piece `n` is kept.
    pub(crate) fn received(&self) -> u128 {
        self.mask(true)
    }

    /// Bit `n` is set while piece `n` is missing.
    pub(crate) fn missing(&self) -> u128 {
        self.mask(false)
    }

    /// The data of all the pieces in order, once none is missing.
    pub(crate) fn joined(&self) -> Option<Vec<u8>> {
        let pieces: Option<Vec<&[u8]>> = self.0.iter().map(Option::as_deref).collect();
        pieces.filter(|all| !all.is_empty()).map(|all| all.concat())
    }

    /// One bit per piece: those kept, or those missing.
    fn mask(&self, kept: bool) -> u128 {
        let pieces = self.0.iter().enumerate();
        pieces
            .filter(|(_, piece)| piece.is_some() == kept)
            .fold(0, |mask, (number, _)| mask | 1 << number)
    }
}
