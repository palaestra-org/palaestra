//! The field tables are chosen from the checksum that the client sends when
//! it connects, not from its version (AD-11).
//!
//! One set of tables is known. How the client shows a refusal to the player is
//! not known yet, so this only decides and names the cause.

use std::fmt;

/// The checksum of the only field tables known.
pub const KNOWN_CHECKSUM: i32 = -1_413_969_007;

/// The checksum of a client matches no known field tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownFieldTables {
    /// `None` when the client sent no number.
    pub checksum: Option<i32>,
}

impl fmt::Display for UnknownFieldTables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown field tables: ")?;
        match self.checksum {
            Some(checksum) => write!(f, "the client's checksum {checksum} matches none"),
            None => f.write_str("the client sent no checksum"),
        }
    }
}

impl std::error::Error for UnknownFieldTables {}

/// Accepts a client whose checksum, the decimal text that it sent, matches
/// known field tables.
pub fn check(checksum: Option<&[u8]>) -> Result<(), UnknownFieldTables> {
    let checksum = checksum.and_then(|text| str::from_utf8(text).ok()?.parse().ok());
    match checksum {
        Some(KNOWN_CHECKSUM) => Ok(()),
        _ => Err(UnknownFieldTables { checksum }),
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
        assert_eq!(refusal.checksum, Some(-1_413_969_008));
        assert_eq!(
            refusal.to_string(),
            "unknown field tables: the client's checksum -1413969008 matches none"
        );
    }

    #[test]
    fn a_client_without_a_checksum_number_is_refused() {
        for sent in [None, Some(&b""[..]), Some(b"tables"), Some(b"99999999999")] {
            // Act
            let refusal = check(sent).unwrap_err();

            // Assert
            assert_eq!(refusal.checksum, None);
            assert_eq!(
                refusal.to_string(),
                "unknown field tables: the client sent no checksum"
            );
        }
    }
}
