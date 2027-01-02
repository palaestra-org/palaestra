//! The content of an update: the state of the match, the state of the player
//! who receives it, and what everyone knows of the players. It follows the
//! header of the update. Each value starts from the one of the baseline, the
//! earlier update that this one is a delta from, or from 0 when there is none.
//!
//! The objects of the map, actors, glass and measures are not built, and of
//! the player neither weapons, ammunition, objectives, screen elements nor
//! changed fields given as a set: a reader refuses an update that holds one.

use std::collections::BTreeMap;
use std::fmt;

use crate::bits::BitError;
use crate::fields::{Field, Group};
use crate::tables::{CLIENT, MATCH, PLAYER};

#[cfg(test)]
mod fixtures;
mod reading;
mod writing;

pub use reading::read;
pub use writing::write;

/// The place of the fields of the player that the server or its tests name.
pub mod player {
    /// The time of the last input that moved the player.
    pub const LAST_MOVE_TIME: usize = 0;
}

/// The number of fields of each table.
pub const MATCH_FIELDS: usize = MATCH.len();
pub const PLAYER_FIELDS: usize = PLAYER.len();
pub const CLIENT_FIELDS: usize = CLIENT.len();

/// The counters of the player, sent apart from the fields.
pub const COUNTERS: usize = 4;

/// Client numbers are below this.
pub const MAX_CLIENTS: u8 = 32;

/// What a client holds after an update. Its `Debug` prints no value of the
/// players: they may hold names and account numbers.
#[derive(Clone, PartialEq, Eq)]
pub struct State {
    /// The fields of the match.
    pub match_state: [u32; MATCH_FIELDS],
    /// The fields of the player who receives the update.
    pub player: [u32; PLAYER_FIELDS],
    /// Assumption: the first one is the health, and the last one is the one
    /// held on 1 byte.
    pub counters: [u16; COUNTERS],
    clients: BTreeMap<u8, [u32; CLIENT_FIELDS]>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            match_state: [0; MATCH_FIELDS],
            player: [0; PLAYER_FIELDS],
            counters: [0; COUNTERS],
            clients: BTreeMap::new(),
        }
    }
}

impl State {
    /// The fields of each player, by client number.
    pub fn clients(&self) -> &BTreeMap<u8, [u32; CLIENT_FIELDS]> {
        &self.clients
    }

    /// The fields of a player, all 0 for one not there yet; `None` for a
    /// number of no client.
    pub fn client_mut(&mut self, number: u8) -> Option<&mut [u32; CLIENT_FIELDS]> {
        (number < MAX_CLIENTS).then(|| self.clients.entry(number).or_insert([0; CLIENT_FIELDS]))
    }

    pub fn remove_client(&mut self, number: u8) {
        self.clients.remove(&number);
    }
}

impl fmt::Debug for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "State({} clients)", self.clients.len())
    }
}

/// The content of one update.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    pub state: State,
    /// The position and speed of the player are sent from 0. Assumption: the
    /// client then takes them instead of keeping the ones it predicted.
    pub position_from_zero: bool,
    /// The same for the vehicle.
    pub vehicle_from_zero: bool,
}

/// Why an update cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    Stream(BitError),
    /// A part of an update that is not built.
    NotBuilt(&'static str),
    /// Something the layout does not allow.
    Malformed(&'static str),
    /// A value that cannot be written at this place of a table.
    Unwritable {
        table: &'static str,
        place: usize,
    },
}

impl fmt::Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stream(error) => error.fmt(f),
            Self::NotBuilt(part) => write!(f, "an update with {part} cannot be read"),
            Self::Malformed(what) => write!(f, "an update with {what}"),
            Self::Unwritable { table, place } => {
                write!(f, "field {place} of the {table} cannot hold its value")
            }
        }
    }
}

impl std::error::Error for UpdateError {}

impl From<BitError> for UpdateError {
    fn from(error: BitError) -> Self {
        Self::Stream(error)
    }
}

/// The bits of the index of the last changed field of the player.
const PLAYER_LAST: u32 = 8;

/// The group of the steps between changed fields, of the player and of the
/// other tables.
const PLAYER_STEPS: u32 = 4;
const STEPS: u32 = 1;

/// The bits of the numbers of objects and of clients.
const OBJECT_NUMBER: u32 = 10;
const CLIENT_NUMBER: u32 = 5;

/// The object number that ends the objects.
const NO_OBJECT: u32 = 1023;

/// The parts of the player that are not built. Each has a bit, at 0 when
/// nothing is sent for it. Assumption: each then keeps what it had.
const UNBUILT_PARTS: [&str; 5] = [
    "weapons",
    "ammunition",
    "ammunition",
    "objectives",
    "screen elements",
];

/// What follows the bit of the glass.
const AFTER_GLASS: [u8; 2] = [0xca, 0x75];

/// The values the player starts from.
fn reset(player: &[u32; PLAYER_FIELDS], position: bool, vehicle: bool) -> [u32; PLAYER_FIELDS] {
    let from_zero = |group| match group {
        Group::Position => position,
        Group::Vehicle => vehicle,
        Group::Plain | Group::Resent => false,
    };
    let mut values = *player;
    for (value, field) in values.iter_mut().zip(&PLAYER) {
        if from_zero(field.group()) {
            *value = 0;
        }
    }
    values
}

/// The places before `last` of the fields that are sent again.
fn resent(table: &[Field], last: usize) -> impl Iterator<Item = usize> {
    let before = table.iter().enumerate().take(last);
    before
        .filter(|(_, field)| field.group() == Group::Resent)
        .map(|(place, _)| place)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn debug_shows_no_value_of_the_players() {
        // Arrange
        let mut state = State::default();
        state.client_mut(1).unwrap().fill(0x6d61_6e78);

        // Act
        let printed = format!("{state:?}");

        // Assert
        assert_eq!(printed, "State(1 clients)");
    }

    #[test]
    fn debug_of_an_update_shows_no_value_of_the_players() {
        // Arrange
        let mut content = Content::default();
        content.state.player.fill(0x4348_0000);

        // Act
        let printed = format!("{content:?}");

        // Assert
        assert_eq!(
            printed,
            "Content { state: State(0 clients), position_from_zero: false, vehicle_from_zero: false }"
        );
    }

    #[test]
    fn there_is_no_client_past_the_last_number() {
        // Arrange
        let mut state = State::default();

        // Act
        let client = state.client_mut(MAX_CLIENTS);

        // Assert
        assert_eq!(client, None);
    }

    fn values<const N: usize>(table: &'static [Field; N]) -> impl Strategy<Value = [u32; N]> {
        // Most values stay at 0.
        let value = prop_oneof![8 => Just(0), 1 => 1..4_u32, 1 => any::<u32>()];
        prop::collection::vec(value, N)
            .prop_map(move |raw| std::array::from_fn(|place| table[place].held(raw[place])))
    }

    fn state() -> impl Strategy<Value = State> {
        let counters = any::<(u16, u16, u16, u8)>();
        let clients = prop::collection::btree_map(0..MAX_CLIENTS, values(&CLIENT), 0..4);
        (values(&MATCH), values(&PLAYER), counters, clients).prop_map(
            |(match_state, player, (a, b, c, d), clients)| State {
                match_state,
                player,
                counters: [a, b, c, d.into()],
                clients,
            },
        )
    }

    proptest! {
        #[test]
        fn any_state_is_read_back(
            state in state(),
            baseline in prop::option::of(state()),
            position_from_zero in any::<bool>(),
            vehicle_from_zero in any::<bool>(),
            time in any::<u32>(),
        ) {
            // Arrange
            let content = Content { state, position_from_zero, vehicle_from_zero };

            // Act
            let bytes = write(&content, time, baseline.as_ref()).unwrap();
            let read = read(&bytes, time, baseline.as_ref());

            // Assert
            prop_assert_eq!(read, Ok((content, &[][..])));
        }
    }
}
