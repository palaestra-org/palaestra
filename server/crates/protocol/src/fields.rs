//! How the value of a field is read and written. Every value is held on 32
//! bits, and cut to the size of its field. "Old" is the value of the field in
//! the update that this one is a delta from.

use crate::bits::{BitReader, BitWriter, all_ones, width};
use crate::update::UpdateError;

mod angle;
mod decimal;
mod encoding;
mod integer;
mod range;

use angle::{read_angle, write_angle};
use decimal::{read_decimal, write_decimal};
pub(crate) use encoding::Encoding;
use integer::{extend, read_integer, write_integer};
use range::Scale;

/// A value that a field cannot hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unfit;

/// A field of a table.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Field {
    encoding: Encoding,
    bytes: u8,
    group: Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    Plain,
    /// Sent again after the changed fields.
    Resent,
    /// The position and speed of the player.
    Position,
    /// The same for the vehicle.
    Vehicle,
}

const fn field(encoding: Encoding, bytes: u8) -> Field {
    // The tables are constants: a wrong length stops the build.
    if let Encoding::Unsigned(length) | Encoding::Signed(length) | Encoding::Raw(length) = encoding
    {
        assert!(length >= 1 && length <= 32, "a length is 1 to 32 bits");
    }
    Field {
        encoding,
        bytes,
        group: Group::Plain,
    }
}

pub(crate) const fn byte(encoding: Encoding) -> Field {
    field(encoding, 1)
}

pub(crate) const fn half(encoding: Encoding) -> Field {
    field(encoding, 2)
}

pub(crate) const fn word(encoding: Encoding) -> Field {
    field(encoding, 4)
}

/// A field of 8 bytes, whose value fits in 32 bits.
pub(crate) const fn long(encoding: Encoding) -> Field {
    field(encoding, 8)
}

impl Field {
    pub(crate) const fn resent(mut self) -> Self {
        self.group = Group::Resent;
        self
    }

    pub(crate) const fn position(mut self) -> Self {
        self.group = Group::Position;
        self
    }

    pub(crate) const fn vehicle(mut self) -> Self {
        self.group = Group::Vehicle;
        self
    }

    pub(crate) fn group(self) -> Group {
        self.group
    }

    /// The bits of the size of the field.
    fn size_mask(self) -> u32 {
        all_ones(u32::from(self.bytes) * 8)
    }

    /// The value nearest to `raw` that the field can hold.
    #[cfg(test)]
    pub(crate) fn held(self, raw: u32) -> u32 {
        let value = match self.encoding {
            Encoding::Unsigned(length) | Encoding::Raw(length) => raw & all_ones(length.into()),
            Encoding::Signed(length) => extend(raw & all_ones(length.into()), length.into()),
            Encoding::Byte => raw & 0xff,
            Encoding::Short | Encoding::Angle => raw & 0xffff,
            Encoding::Flags => raw & all_ones(24),
            Encoding::Range { high, steps } => Scale { high, steps }.value(raw % (steps + 1)),
            Encoding::Decimal
            | Encoding::Time
            | Encoding::Xor
            | Encoding::Counter
            | Encoding::Text => raw,
        };
        value & self.size_mask()
    }

    /// `time` is the server time of the update.
    pub(crate) fn read(
        self,
        reader: &mut BitReader<'_>,
        old: u32,
        time: u32,
    ) -> Result<u32, UpdateError> {
        let value = match self.encoding {
            Encoding::Decimal => read_decimal(reader, old)?,
            Encoding::Unsigned(length) => read_integer(reader, old, length.into())?,
            Encoding::Signed(length) => {
                let length = length.into();
                extend(read_integer(reader, old, length)?, length)
            }
            Encoding::Raw(length) => reader.bits(length.into())?,
            Encoding::Counter => {
                let magnitude = reader.count()?;
                let change = reader.signed(magnitude)?;
                old.wrapping_add(1).wrapping_add(change as u32)
            }
            Encoding::Time => {
                if reader.bit()? {
                    reader.u32()?
                } else {
                    time.wrapping_sub(reader.bits(8)?)
                }
            }
            Encoding::Short => u32::from(reader.u16()?),
            Encoding::Xor => reader.u32()? ^ old,
            Encoding::Byte => u32::from(reader.byte()?),
            Encoding::Flags => {
                if reader.bit()? {
                    reader.bits(24)?
                } else {
                    old ^ 1 << reader.bits(5)?
                }
            }
            Encoding::Angle => read_angle(reader, old)?,
            Encoding::Text => {
                if reader.bit()? {
                    reader.u32()?
                } else {
                    0
                }
            }
            Encoding::Range { high, steps } => {
                let sent = reader.bits(width(steps))?;
                let scale = Scale { high, steps };
                scale.value(sent ^ scale.step_of(old))
            }
        };
        Ok(value & self.size_mask())
    }

    /// Writes `new` in its shortest form.
    pub(crate) fn write(
        self,
        writer: &mut BitWriter,
        old: u32,
        new: u32,
        time: u32,
    ) -> Result<(), Unfit> {
        let holds = |mask: u32| (new & !mask == 0).then_some(()).ok_or(Unfit);
        holds(self.size_mask())?;
        match self.encoding {
            Encoding::Decimal => write_decimal(writer, old, new),
            Encoding::Unsigned(length) => {
                holds(all_ones(length.into()))?;
                write_integer(writer, old, new, length.into());
            }
            Encoding::Signed(length) => {
                let length = length.into();
                let sent = new & all_ones(length);
                if extend(sent, length) & self.size_mask() != new {
                    return Err(Unfit);
                }
                write_integer(writer, old, sent, length);
            }
            Encoding::Raw(length) => {
                holds(all_ones(length.into()))?;
                writer.bits(length.into(), new);
            }
            Encoding::Counter => {
                let length = u32::from(self.bytes.min(4)) * 8;
                let change = new.wrapping_sub(old).wrapping_sub(1) & all_ones(length);
                let change = extend(change, length).cast_signed();
                writer.count(change.unsigned_abs());
                writer.signed(change.into());
            }
            Encoding::Time => match u8::try_from(time.wrapping_sub(new)) {
                Ok(age) => {
                    writer.bit(false);
                    writer.bits(8, age.into());
                }
                Err(_) => {
                    writer.bit(true);
                    writer.bytes(&new.to_le_bytes());
                }
            },
            Encoding::Short => {
                holds(0xffff)?;
                writer.bytes(&(new as u16).to_le_bytes());
            }
            Encoding::Xor => writer.bytes(&(new ^ old).to_le_bytes()),
            Encoding::Byte => {
                holds(0xff)?;
                writer.bytes(&[new as u8]);
            }
            Encoding::Flags => {
                let changed = new ^ old;
                let one = changed.count_ones() == 1;
                if !one {
                    holds(all_ones(24))?;
                }
                writer.bit(!one);
                if one {
                    writer.bits(5, changed.trailing_zeros());
                } else {
                    writer.bits(24, new);
                }
            }
            Encoding::Angle => {
                holds(0xffff)?;
                write_angle(writer, old, new);
            }
            Encoding::Text => {
                writer.bit(new != 0);
                if new != 0 {
                    writer.bytes(&new.to_le_bytes());
                }
            }
            Encoding::Range { high, steps } => {
                if !(0.0..=high).contains(&f32::from_bits(new)) {
                    return Err(Unfit);
                }
                let scale = Scale { high, steps };
                writer.bits(width(steps), scale.step_of(new) ^ scale.step_of(old));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
