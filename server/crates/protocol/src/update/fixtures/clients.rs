//! Updates written by hand where the clients change.

use std::collections::BTreeMap;

use super::{no_object_then, unchanged_until_counters};
use crate::bits::{BitWriter, written};
use crate::update::{Content, State};

/// An update where client 4 leaves: the baseline, the content and its
/// bytes.
pub(in crate::update) fn a_client_leaving() -> (State, Content, Vec<u8>) {
    let mut baseline = State::default();
    baseline.client_mut(4).unwrap()[1] = 3;
    let content = Content {
        state: State {
            clients: BTreeMap::new(),
            ..baseline.clone()
        },
        ..Content::default()
    };
    let bytes = written(|w| {
        unchanged_until_counters(w, true);
        w.bits(6, 0); // counters, weapons, ammunitions, objectives, screen
        no_object_then(w, |w| {
            w.bit(true);
            w.number(5, None, 4);
            w.bit(true); // removed
        });
    });
    (baseline, content, bytes)
}

/// A delta where nothing but the clients changes, from its baseline.
fn only_clients(clients: impl FnOnce(&mut BitWriter)) -> Vec<u8> {
    written(|w| {
        unchanged_until_counters(w, true);
        w.bits(6, 0); // counters, weapons, ammunitions, objectives, screen
        no_object_then(w, clients);
    })
}

/// A client named by its number, that stays, and its changed element up to
/// the field at `last`.
fn client(w: &mut BitWriter, number: u32, last: u32) {
    w.bit(true);
    w.bit(false);
    w.bits(5, number);
    w.bit(false); // not removed
    w.bit(true); // changed
    w.bit(false); // ignored
    w.bits(7, last);
}

/// A step of `distance` fields in a table that is not the player's.
fn short_step(w: &mut BitWriter, distance: u32) {
    for _ in 1..distance {
        w.bit(false);
    }
    w.bit(true);
}

/// Client 1 stays as it was while client 2 changes: the baseline, the content
/// and its bytes.
pub(in crate::update) fn a_client_unchanged() -> (State, Content, Vec<u8>) {
    let mut baseline = State::default();
    let unchanged = baseline.client_mut(1).unwrap();
    unchanged[0] = 2;
    unchanged[1] = 9;
    baseline.client_mut(2).unwrap()[0] = 1;
    let mut content = Content {
        state: baseline.clone(),
        ..Content::default()
    };
    content.state.client_mut(2).unwrap()[0] = 4;
    let bytes = only_clients(|w| {
        client(w, 2, 0);
        short_step(w, 1);
        w.bit(true);
        w.mixed(3, 4 ^ 1);
    });
    (baseline, content, bytes)
}

/// A client that joins with every field at 0, and its bytes.
pub(in crate::update) fn a_new_client_of_zeros() -> (Content, Vec<u8>) {
    let mut content = Content::default();
    content.state.client_mut(6).unwrap();
    let bytes = written(|w| {
        unchanged_until_counters(w, false);
        w.bits(6, 0);
        no_object_then(w, |w| {
            w.bit(true);
            w.bit(false);
            w.bits(5, 6);
            w.bits(2, 0); // not removed, nothing changed
        });
    });
    (content, bytes)
}

/// Client 4 leaves, then comes back with other values: the state before, and
/// the content and bytes of each of the two updates.
pub(in crate::update) fn a_client_coming_back() -> (State, [(Content, Vec<u8>); 2]) {
    let (before, gone, leaving) = a_client_leaving();
    let mut back = Content::default();
    back.state.client_mut(4).unwrap()[0] = 2;
    let bytes = only_clients(|w| {
        client(w, 4, 0);
        short_step(w, 1);
        w.bit(true);
        // From 0, not from what the client held before leaving.
        w.mixed(3, 2);
    });
    (before, [(gone, leaving), (back, bytes)])
}

/// Fields 40 and 41 of a client are sent again: the baseline, the content and
/// its bytes.
pub(in crate::update) fn client_fields_sent_again() -> (State, Content, Vec<u8>) {
    let mut baseline = State::default();
    baseline.client_mut(3).unwrap()[40] = 1;
    baseline.client_mut(5).unwrap()[40] = 1;
    let mut content = Content {
        state: baseline.clone(),
        ..Content::default()
    };
    content.state.client_mut(3).unwrap()[43] = 3;
    content.state.client_mut(5).unwrap()[41] = 1;
    let bytes = only_clients(|w| {
        // Client 3: field 43, then 40 and 41 again.
        client(w, 3, 43);
        short_step(w, 44);
        w.bit(true);
        w.mixed(2, 3);
        w.bit(true);
        w.mixed(1, 0);
        w.bit(false);
        // Client 5: field 41 is the last one, so only 40 is sent again.
        client(w, 5, 41);
        short_step(w, 42);
        w.bit(true);
        w.mixed(1, 1);
        w.bit(true);
        w.mixed(1, 0);
    });
    (baseline, content, bytes)
}
