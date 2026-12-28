//! Pieces numbered from 0, kept until none is missing: what a large server
//! message is cut into, and what a `stats` upload comes in. Each user checks
//! the number, the count and the size of a piece before keeping it.

/// The pieces received so far, by number. Empty before the first one.
pub(crate) type Pieces = Vec<Option<Box<[u8]>>>;

/// Whether a piece out of `count` agrees with those already kept.
pub(crate) fn agrees(pieces: &Pieces, count: usize) -> bool {
    pieces.is_empty() || pieces.len() == count
}

/// Keeps piece `number` of `count`. A piece sent again keeps its first copy.
pub(crate) fn keep(pieces: &mut Pieces, number: u8, count: usize, data: &[u8]) {
    pieces.resize(count, None);
    pieces[usize::from(number)].get_or_insert_with(|| data.into());
}

/// One bit per piece: bit `n` is set when `wanted` holds for piece `n`.
pub(crate) fn mask(pieces: &Pieces, wanted: fn(&Option<Box<[u8]>>) -> bool) -> u128 {
    let pieces = pieces.iter().enumerate();
    pieces
        .filter(|(_, piece)| wanted(piece))
        .fold(0, |mask, (number, _)| mask | 1 << number)
}

/// The data of all the pieces in order, once none is missing.
pub(crate) fn joined(pieces: &Pieces) -> Option<Vec<u8>> {
    let pieces: Option<Vec<&[u8]>> = pieces.iter().map(Option::as_deref).collect();
    pieces.filter(|all| !all.is_empty()).map(|all| all.concat())
}
