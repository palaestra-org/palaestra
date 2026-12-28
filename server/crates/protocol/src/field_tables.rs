//! The field tables are chosen from the checksum that the client sends when
//! it connects, not from its version (AD-11).
//!
//! One set of tables is known. How the client shows a refusal to the player is
//! not known yet, so this only decides and names the cause.

use std::fmt;

/// The checksum of the only field tables known.
pub const KNOWN_CHECKSUM: i32 = -1_413_969_007;

/// Why a client's field tables are not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownFieldTables {
    /// The client sent no checksum.
    NoChecksum,
    /// What it sent cannot be read as a checksum. It is not kept.
    Unreadable,
    /// Its checksum matches no known field tables.
    Unmatched(i32),
}

impl fmt::Display for UnknownFieldTables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown field tables: ")?;
        match self {
            Self::NoChecksum => f.write_str("the client sent no checksum"),
            Self::Unreadable => f.write_str("the client's checksum cannot be read"),
            Self::Unmatched(checksum) => {
                write!(f, "the client's checksum {checksum} matches none")
            }
        }
    }
}

impl std::error::Error for UnknownFieldTables {}

/// Accepts a client whose checksum, the decimal text that it sent, matches
/// known field tables.
pub fn check(checksum: Option<&[u8]>) -> Result<(), UnknownFieldTables> {
    let text = checksum.ok_or(UnknownFieldTables::NoChecksum)?;
    match str::from_utf8(text).ok().and_then(|text| text.parse().ok()) {
        Some(KNOWN_CHECKSUM) => Ok(()),
        Some(other) => Err(UnknownFieldTables::Unmatched(other)),
        None => Err(UnknownFieldTables::Unreadable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checksum_of_the_known_tables_is_accepted() {
        // Act
        let result = check(Some(b"-1413969007"));

        // Assert
        assert_eq!(result, Ok(()));
    }

    // E01-REQ-06
    #[test]
    fn a_checksum_one_bit_away_is_refused_with_the_cause() {
        // Act
        // -1413969007 with its lowest bit changed.
        let refusal = check(Some(b"-1413969008")).unwrap_err();

        // Assert
        assert_eq!(refusal, UnknownFieldTables::Unmatched(-1_413_969_008));
        assert_eq!(
            refusal.to_string(),
            "unknown field tables: the client's checksum -1413969008 matches none"
        );
    }

    #[test]
    fn a_client_without_a_checksum_is_refused() {
        // Act
        let refusal = check(None).unwrap_err();

        // Assert
        assert_eq!(refusal, UnknownFieldTables::NoChecksum);
        assert_eq!(
            refusal.to_string(),
            "unknown field tables: the client sent no checksum"
        );
    }

    #[test]
    fn a_checksum_that_cannot_be_read_is_refused_without_its_text() {
        for sent in [&b""[..], b"tables", b"99999999999"] {
            // Act
            let refusal = check(Some(sent)).unwrap_err();

            // Assert
            assert_eq!(refusal, UnknownFieldTables::Unreadable);
            assert_eq!(
                refusal.to_string(),
                "unknown field tables: the client's checksum cannot be read"
            );
        }
    }
}
