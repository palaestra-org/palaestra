//! Connection messages: `ff ff ff ff`, a name in ASCII, then a content
//! that depends on the name.
//!
//! Assumption: of all the messages, only `challengeResponse` ends with a line
//! feed, and none ends with a zero byte.
//!
//! What is not understood is named `unknown`. The layouts are known for
//! free-for-all on Nuketown only: a value that is constant here may differ
//! elsewhere.

use std::fmt;
use std::str::{self, FromStr};

const PREFIX: [u8; 4] = [0xff; 4];

/// The limit bounds what a stranger can make the server allocate. It leaves
/// room above the 25 pairs of a `connect` list.
const MAX_PAIRS: usize = 64;

/// Bytes that are, or may be, about a person or an account. `Debug` never
/// prints them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Private<'a>(pub &'a [u8]);

impl fmt::Debug for Private<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<private>")
    }
}

/// The `\key\value` list of `connect`, in the order sent. Keys and values
/// hold no `\`.
///
/// It carries the password, the name and the account identifiers. A `\` in a
/// value would turn parts of one into keys, so `Debug` prints the number of
/// pairs only.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct KeyValues<'a>(pub Vec<(&'a [u8], &'a [u8])>);

impl<'a> KeyValues<'a> {
    /// The value of the first pair named `key`.
    pub fn get(&self, key: &str) -> Option<Private<'a>> {
        let pair = self.0.iter().find(|(name, _)| *name == key.as_bytes());
        pair.map(|&(_, value)| Private(value))
    }
}

impl fmt::Debug for KeyValues<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KeyValues({} pairs)", self.0.len())
    }
}

/// One piece of the `stats` upload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsPiece<'a> {
    pub qport: u16,
    /// From 0.
    pub number: u8,
    pub count: u8,
    pub data: Private<'a>,
}

/// A connection message from a client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientMessage<'a> {
    /// `connectReq`
    ConnectReq,
    /// `connectGTSReq`
    ConnectGtsReq,
    /// `moddl_list`
    ModListReq,
    /// `getchallenge`
    GetChallenge {
        unknown1: Private<'a>,
        ticket: Private<'a>,
        unknown2: Private<'a>,
    },
    /// `connect`
    Connect(KeyValues<'a>),
    /// `stats`
    Stats(StatsPiece<'a>),
}

/// A connection message from a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerMessage<'a> {
    /// `connectRes`
    ConnectRes {
        map: &'a str,
        game_mode: &'a str,
        /// Their sign and width are not described.
        unknown: [u32; 4],
    },
    /// `connectGTSRes`, whose content is not read yet.
    ConnectGtsRes { unknown: Private<'a> },
    /// `moddl_list_r`
    ModListRes,
    /// `challengeResponse`. The sign and width of the challenge are not
    /// described.
    ChallengeResponse { challenge: i32 },
    /// `connectResponse`
    ConnectResponse,
    /// `statresponse`: bit `n` is set while piece `n` of `stats` is missing.
    StatResponse { missing: u64 },
}

/// Why a datagram is not a connection message that we know. It never quotes
/// the datagram, which may hold private values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionError {
    /// It does not start with `ff ff ff ff`.
    NoPrefix,
    UnknownName,
    /// The content does not have the layout of the message named here.
    Malformed(&'static str),
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPrefix => f.write_str("not a connection message"),
            Self::UnknownName => f.write_str("unknown connection message"),
            Self::Malformed(name) => write!(f, "malformed {name}"),
        }
    }
}

impl std::error::Error for ConnectionError {}

impl<'a> ClientMessage<'a> {
    pub fn read(datagram: &'a [u8]) -> Result<Self, ConnectionError> {
        let (name, content) = split(datagram)?;
        let bare = |message, name| {
            content
                .is_empty()
                .then_some(message)
                .ok_or(ConnectionError::Malformed(name))
        };
        match name {
            b"connectReq" => bare(Self::ConnectReq, "connectReq"),
            b"connectGTSReq" => bare(Self::ConnectGtsReq, "connectGTSReq"),
            b"moddl_list" => bare(Self::ModListReq, "moddl_list"),
            b"getchallenge" => {
                read_get_challenge(content).ok_or(ConnectionError::Malformed("getchallenge"))
            }
            b"connect" => read_key_values(content)
                .map(Self::Connect)
                .ok_or(ConnectionError::Malformed("connect")),
            b"stats" => read_stats_piece(content)
                .map(Self::Stats)
                .ok_or(ConnectionError::Malformed("stats")),
            _ => Err(ConnectionError::UnknownName),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::ConnectReq => datagram("connectReq", &[]),
            Self::ConnectGtsReq => datagram("connectGTSReq", &[]),
            Self::ModListReq => datagram("moddl_list", &[]),
            Self::GetChallenge {
                unknown1,
                ticket,
                unknown2,
            } => datagram(
                "getchallenge",
                &[b" ", unknown1.0, b" ", ticket.0, b" ", unknown2.0].concat(),
            ),
            Self::Connect(list) => {
                let mut content = b" \"".to_vec();
                for (key, value) in &list.0 {
                    content.extend([b"\\", *key, b"\\", *value].concat());
                }
                content.push(b'"');
                datagram("connect", &content)
            }
            Self::Stats(piece) => {
                let [low, high] = piece.qport.to_le_bytes();
                let header = [0, low, high, piece.number, piece.count];
                datagram("stats", &[&header[..], piece.data.0].concat())
            }
        }
    }
}

impl<'a> ServerMessage<'a> {
    pub fn read(datagram: &'a [u8]) -> Result<Self, ConnectionError> {
        let (name, content) = split(datagram)?;
        let exactly = |expected: &[u8], message, name| {
            (content == expected)
                .then_some(message)
                .ok_or(ConnectionError::Malformed(name))
        };
        match name {
            b"connectRes" => {
                read_connect_res(content).ok_or(ConnectionError::Malformed("connectRes"))
            }
            CONNECT_GTS_RES => Ok(Self::ConnectGtsRes {
                unknown: Private(content),
            }),
            b"moddl_list_r" => exactly(MOD_LIST, Self::ModListRes, "moddl_list_r"),
            b"challengeResponse" => content
                .strip_prefix(b" ")
                .and_then(|content| content.strip_suffix(b"\n"))
                .and_then(decimal)
                .map(|challenge| Self::ChallengeResponse { challenge })
                .ok_or(ConnectionError::Malformed("challengeResponse")),
            b"connectResponse" => {
                exactly(CONNECT_RESPONSE, Self::ConnectResponse, "connectResponse")
            }
            b"statresponse" => content
                .strip_prefix(b" ")
                .and_then(decimal)
                .map(|missing| Self::StatResponse { missing })
                .ok_or(ConnectionError::Malformed("statresponse")),
            _ => Err(ConnectionError::UnknownName),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::ConnectRes {
                map,
                game_mode,
                unknown: [a, b, c, d],
            } => datagram(
                "connectRes",
                format!(" \"{map}\" \"{game_mode}\" {a} {b} {c} {d}").as_bytes(),
            ),
            Self::ConnectGtsRes { unknown } => datagram("connectGTSRes", unknown.0),
            Self::ModListRes => datagram("moddl_list_r", MOD_LIST),
            Self::ChallengeResponse { challenge } => {
                datagram("challengeResponse", format!(" {challenge}\n").as_bytes())
            }
            Self::ConnectResponse => datagram("connectResponse", CONNECT_RESPONSE),
            Self::StatResponse { missing } => {
                datagram("statresponse", format!(" {missing}").as_bytes())
            }
        }
    }
}

/// The content of `moddl_list_r` and `connectResponse`. Its meaning is
/// not described. Assumption: it does not change.
const MOD_LIST: &[u8] = b" \"\" \"\" 0 0";
const CONNECT_RESPONSE: &[u8] = b" \"\"";

/// The content of this message may start with a letter or `_`, so its name is
/// recognised as a prefix.
const CONNECT_GTS_RES: &[u8] = b"connectGTSRes";

/// The name, a run of letters and `_` after the prefix, and the content.
fn split(datagram: &[u8]) -> Result<(&[u8], &[u8]), ConnectionError> {
    let after = datagram
        .strip_prefix(&PREFIX)
        .ok_or(ConnectionError::NoPrefix)?;
    if let Some(content) = after.strip_prefix(CONNECT_GTS_RES) {
        return Ok((CONNECT_GTS_RES, content));
    }
    let end = after
        .iter()
        .position(|&byte| !(byte.is_ascii_alphabetic() || byte == b'_'))
        .unwrap_or(after.len());
    Ok(after.split_at(end))
}

fn datagram(name: &str, content: &[u8]) -> Vec<u8> {
    [&PREFIX[..], name.as_bytes(), content].concat()
}

fn decimal<T: FromStr>(bytes: &[u8]) -> Option<T> {
    str::from_utf8(bytes).ok()?.parse().ok()
}

/// A space after the name, then three words separated by spaces.
fn read_get_challenge(content: &[u8]) -> Option<ClientMessage<'_>> {
    let mut words = content.strip_prefix(b" ")?.split(|&byte| byte == b' ');
    let mut word = || words.next().filter(|word| !word.is_empty()).map(Private);
    let message = ClientMessage::GetChallenge {
        unknown1: word()?,
        ticket: word()?,
        unknown2: word()?,
    };
    words.next().is_none().then_some(message)
}

/// A space, then the list between quotes.
fn read_key_values(content: &[u8]) -> Option<KeyValues<'_>> {
    let list = content
        .strip_prefix(b" \"")?
        .strip_suffix(b"\"")?
        .strip_prefix(b"\\")?;
    let mut words = list.split(|&byte| byte == b'\\');
    let mut pairs = Vec::new();
    while let Some(key) = words.next() {
        if pairs.len() == MAX_PAIRS {
            return None;
        }
        pairs.push((key, words.next()?));
    }
    Some(KeyValues(pairs))
}

/// A zero byte, `qport`, the piece number, the number of pieces, the data.
fn read_stats_piece(content: &[u8]) -> Option<StatsPiece<'_>> {
    let [0, low, high, number, count, data @ ..] = content else {
        return None;
    };
    Some(StatsPiece {
        qport: u16::from_le_bytes([*low, *high]),
        number: *number,
        count: *count,
        data: Private(data),
    })
}

/// The map and the game mode between quotes, then four numbers.
fn read_connect_res(content: &[u8]) -> Option<ServerMessage<'_>> {
    let (map, content) = quoted(content)?;
    let (game_mode, content) = quoted(content)?;
    let mut numbers = content.strip_prefix(b" ")?.split(|&byte| byte == b' ');
    let mut number = || numbers.next().and_then(decimal);
    let unknown = [number()?, number()?, number()?, number()?];
    let message = ServerMessage::ConnectRes {
        map: str::from_utf8(map).ok()?,
        game_mode: str::from_utf8(game_mode).ok()?,
        unknown,
    };
    numbers.next().is_none().then_some(message)
}

/// The bytes between ` "` and the next `"`, and what follows.
fn quoted(content: &[u8]) -> Option<(&[u8], &[u8])> {
    let content = content.strip_prefix(b" \"")?;
    let end = content.iter().position(|&byte| byte == b'"')?;
    Some((&content[..end], &content[end + 1..]))
}

#[cfg(test)]
mod tests;
