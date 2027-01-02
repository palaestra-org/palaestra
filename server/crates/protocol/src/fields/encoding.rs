//! The ways the value of a field travels.

/// How the value of a field travels. "Old" is the value of the field in the
/// update that this one is a delta from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Encoding {
    /// A whole number of 1 to 32 bits: a bit at 0 for 0, else a bit at 1 and
    /// the bits that differ from old, those past a whole number of bytes as
    /// bits and the rest as bytes.
    Unsigned(u8),
    /// As `Unsigned`, the bits being a signed number.
    Signed(u8),
    /// A decimal: 0 with its sign on 2 bits, a whole number from -4096 to 4095
    /// on 13 bits that differ from old, or the 4 bytes that differ from old.
    Decimal,
    /// A time: a bit at 0 and its age at the time of the update on 8 bits, or
    /// a bit at 1 and its 4 bytes.
    Time,
    /// A number of 1 to 32 bits, as it is.
    Raw(u8),
    /// A number on 1 byte.
    Byte,
    /// A number on 2 bytes.
    Short,
    /// The 4 bytes that differ from old.
    Xor,
    /// The change from old plus 1, as a count and its sign.
    Counter,
    /// A bit at 0 and the place of the only bit that changes on 5 bits, or a
    /// bit at 1 and 24 bits. So a value with a bit past the 24th is written only
    /// when a single bit changes, and is refused otherwise.
    Flags,
    /// An angle: a listed turn from old, a turn from old of at most 12 bits,
    /// or its 2 bytes.
    Angle,
    /// 4 characters: a bit at 0 for four zeros, or a bit at 1 and the 4 bytes.
    Text,
    /// A decimal from 0 to `high` cut in `steps`: the bits of its number of
    /// steps that differ from those of old, on the width of `steps`.
    ///
    /// A value is written as its nearest step, so a reader holds that step and
    /// not the value written; both take the same step from what they hold for
    /// the next update. A reader takes a number of steps past `steps` as it is.
    Range { high: f32, steps: u32 },
}
