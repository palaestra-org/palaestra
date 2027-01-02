//! Taking the fields of a message off its front.

/// A message that stops before the end of a field. Each reader turns it into
/// its own error.
pub(crate) struct CutShort;

/// Takes the next `N` bytes.
pub(crate) fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], CutShort> {
    let (field, rest) = bytes.split_first_chunk().ok_or(CutShort)?;
    *bytes = rest;
    Ok(*field)
}
