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
mod tests;
