//! Updates written by hand, for the tests of reading and writing.

use super::{Content, State, player};
use crate::bits::{BitWriter, written};

mod clients;

pub(super) use clients::{
    a_client_coming_back, a_client_leaving, a_client_unchanged, a_new_client_of_zeros,
    client_fields_sent_again,
};

pub(super) const TIME: u32 = 100_050;

/// Only the time of the last move of the player changes, from 100000 to
/// 100040: the baseline, the content and its bytes.
pub(super) fn smallest_update() -> (State, Content, [u8; 9]) {
    let mut baseline = State::default();
    baseline.player[player::LAST_MOVE_TIME] = 100_000;
    let mut content = Content {
        state: baseline.clone(),
        ..Content::default()
    };
    content.state.player[player::LAST_MOVE_TIME] = 100_040;
    let bytes = [0x13, 0x01, 0x29, 0x00, 0xfe, 0x0f, 0xca, 0x75, 0x00];
    (baseline, content, bytes)
}

/// A full update with the four counters, a field of the match and a client,
/// and its bytes.
pub(super) fn full_update() -> (Content, Vec<u8>) {
    let mut content = Content {
        position_from_zero: true,
        ..Content::default()
    };
    content.state.match_state[0] = 1;
    content.state.counters = [100, 0x0201, 0x0403, 5];
    let client = content.state.client_mut(0).unwrap();
    client[0] = 2;
    client[1] = 3;
    let bytes = written(|w| {
        w.bit(false);
        w.bit(true); // number 0
        w.bit(false); // not removed
        w.bit(true); // changed
        w.bit(false); // ignored
        w.bits(5, 0); // the last changed field
        w.bit(true); // field 0, from -1
        w.bit(true);
        w.mixed(1, 1);
        w.bit(false);
        w.bit(true); // position from 0
        w.bits(2, 0); // vehicle, form 0
        w.bits(8, 0);
        w.bit(true); // counters: the four
        w.bits(4, 0b1111);
        w.bytes(&100_u16.to_le_bytes());
        w.bytes(&0x0201_u16.to_le_bytes());
        w.bytes(&0x0403_u16.to_le_bytes());
        w.bytes(&[5]);
        w.bits(5, 0); // weapons, two ammunitions, objectives, screen
        no_object_then(w, |w| {
            w.bit(true);
            w.number(5, None, 0);
            w.bit(false); // not removed
            w.bit(true); // changed
            w.bit(false); // ignored
            w.bits(7, 1); // the last changed field
            w.bit(true); // field 0
            w.bit(true);
            w.mixed(3, 2);
            w.bit(true); // field 1
            w.bit(true);
            w.mixed(6, 3);
        });
    });
    (content, bytes)
}

/// Up to `last`, steps of `groups` of 4 bits: a bit at 0, then the groups.
fn long_step(w: &mut BitWriter, groups: &[u32]) {
    w.bit(false);
    for &group in groups {
        w.bits(4, group);
    }
}

/// A delta that changes the match, the player, the counters and the clients,
/// with the vehicle sent from 0: the baseline, the content and its bytes.
pub(super) fn many_changes() -> (State, Content, Vec<u8>) {
    let mut baseline = State::default();
    baseline.match_state[1] = 9;
    baseline.match_state[3] = 11;
    baseline.match_state[21] = 0x0102_0304;
    baseline.player[1] = 2.0_f32.to_bits();
    baseline.player[2] = 10;
    baseline.player[35] = 1;
    baseline.player[39] = 3;
    baseline.player[168] = 0x11;
    baseline.player[169] = 0x1234_5678;
    baseline.counters = [100, 200, 300, 40];
    let client = baseline.client_mut(3).unwrap();
    client[0] = 2;
    client[2] = 7;
    baseline.client_mut(7).unwrap()[1] = 9;

    let mut state = baseline.clone();
    state.match_state[1] = -6_i32 as u32;
    state.match_state[21] = 0x0a0b_0c0d;
    state.player[1] = 3.0_f32.to_bits();
    state.player[2] = 9;
    state.player[39] = -3_i32 as u32;
    state.player[88] = 1;
    state.player[168] = 0x101;
    state.player[169] = 0xff;
    state.player[209] = TIME - 7;
    state.counters = [101, 200, 301, 41];
    state.client_mut(3).unwrap()[0] = 5;
    state.client_mut(5).unwrap()[1] = 0x2a;
    state.remove_client(7);
    state.client_mut(8).unwrap()[1] = 1;
    let content = Content {
        state,
        vehicle_from_zero: true,
        ..Content::default()
    };

    let bytes = written(|w| {
        // The match, from the baseline.
        w.bit(true);
        w.bit(true); // number 0
        w.bit(false);
        w.bit(true);
        w.bit(false); // ignored
        w.bits(5, 21);
        w.bits(2, 0b10); // field 1
        w.bit(true);
        w.mixed(21, 0x1f_fffa ^ 9); // -6 on 21 bits
        w.bits(20, 1 << 19); // field 21
        w.bit(true);
        w.mixed(32, 0x0a0b_0c0d ^ 0x0102_0304);
        // The player: position kept, vehicle from 0, last field 209.
        w.bit(true);
        w.bit(false);
        w.bit(true);
        w.bit(false); // form 0
        w.bits(8, 210);
        long_step(w, &[1]); // field 1
        w.bytes(&(3.0_f32.to_bits() ^ 2.0_f32.to_bits()).to_le_bytes());
        w.bit(true); // field 2: 10 + 1 - 2
        w.count(2);
        w.bit(true);
        long_step(w, &[15, 15, 6]); // field 39
        w.bit(true);
        w.mixed(8, 0xfd ^ 3);
        long_step(w, &[15, 15, 15, 3]); // field 88
        w.bit(true);
        w.mixed(1, 1);
        long_step(w, &[15, 15, 15, 15, 15, 4]); // field 168
        w.bit(true);
        w.mixed(9, 0x101);
        w.bit(true); // field 169
        w.bytes(&0xff_u32.to_le_bytes());
        long_step(w, &[15, 15, 9]); // field 209
        w.bit(false);
        w.bits(8, 7);
        // Sent again: the fields 35, 41, 88, 106, 112, 132, 149 and 162.
        w.bit(true);
        w.mixed(1, 0);
        w.bit(false);
        w.bit(true);
        w.mixed(1, 1);
        w.bits(5, 0);
        // The counters 0, 2 and 3.
        w.bit(true);
        w.bits(4, 0b1101);
        w.bytes(&101_u16.to_le_bytes());
        w.bytes(&301_u16.to_le_bytes());
        w.bytes(&[41]);
        w.bits(5, 0);
        no_object_then(w, |w| {
            // Client 3: field 0.
            w.bit(true);
            w.bit(false);
            w.bits(5, 3);
            w.bit(false);
            w.bit(true);
            w.bit(false);
            w.bits(7, 0);
            w.bit(true);
            w.bit(true);
            w.mixed(3, 5 ^ 2);
            // Client 5, new: field 1.
            w.bit(true);
            w.bit(false);
            w.bits(5, 5);
            w.bit(false);
            w.bit(true);
            w.bit(false);
            w.bits(7, 1);
            w.bits(2, 0b10);
            w.bit(true);
            w.mixed(6, 0x2a);
            // Client 7 leaves.
            w.bit(true);
            w.bit(false);
            w.bits(5, 7);
            w.bit(true);
            // Client 8, the number that follows.
            w.bit(true);
            w.bit(true);
            w.bit(false);
            w.bit(true);
            w.bit(false);
            w.bits(7, 1);
            w.bits(2, 0b10);
            w.bit(true);
            w.mixed(6, 1);
        });
    });
    (baseline, content, bytes)
}

/// A delta with the position sent from 0 and the vehicle kept: the baseline,
/// the content and its bytes.
pub(super) fn a_position_from_zero() -> (State, Content, Vec<u8>) {
    let mut baseline = State::default();
    baseline.player[1] = 2.0_f32.to_bits();
    baseline.player[169] = 0x1234_5678;
    let content = Content {
        state: baseline.clone(),
        position_from_zero: true,
        vehicle_from_zero: false,
    };
    let bytes = written(|w| {
        w.bit(true);
        w.bit(true);
        w.bits(2, 0);
        w.bit(true);
        w.bit(true); // position from 0
        w.bits(2, 0); // vehicle kept, form 0
        w.bits(8, 2); // the last changed field is 1
        long_step(w, &[1]);
        // The same value as before, sent whole since it starts from 0.
        w.bytes(&2.0_f32.to_bits().to_le_bytes());
        w.bits(6, 0);
        no_object_then(w, |_| {});
    });
    (baseline, content, bytes)
}

/// A full update where only the last field of the player changes, and its
/// bytes.
pub(super) fn the_last_field() -> (Content, Vec<u8>) {
    let mut content = Content::default();
    content.state.player[220] = 5;
    let bytes = written(|w| {
        w.bit(false);
        w.bit(true);
        w.bits(2, 0);
        w.bit(false);
        w.bits(3, 0);
        w.bits(8, 221);
        // 221 fields from -1: 14 groups of 15, then 10.
        let mut groups = [15; 15];
        groups[14] = 10;
        long_step(w, &groups);
        w.bit(true);
        w.mixed(3, 5);
        w.bits(8, 0); // the 8 fields sent again, all 0
        w.bits(6, 0);
        no_object_then(w, |_| {});
    });
    (content, bytes)
}

/// The last changed field of the player, 41, is one of those sent again: the
/// baseline, the content and its bytes.
pub(super) fn a_last_field_sent_again() -> (State, Content, Vec<u8>) {
    let mut baseline = State::default();
    baseline.player[35] = 1;
    let mut content = Content {
        state: baseline.clone(),
        ..Content::default()
    };
    content.state.player[41] = 1;
    let bytes = written(|w| {
        w.bit(true);
        w.bit(true); // number 0
        w.bits(2, 0);
        w.bit(true);
        w.bits(3, 0); // position, vehicle, form 0
        w.bits(8, 42);
        long_step(w, &[15, 15, 11]); // field 41
        w.bit(true);
        w.mixed(1, 1);
        // Sent again before it: field 35, unchanged. Field 41 is not.
        w.bit(true);
        w.mixed(1, 0);
        w.bits(6, 0);
        no_object_then(w, |_| {});
    });
    (baseline, content, bytes)
}

/// The places of the position and speed of the player.
const POSITION: [usize; 9] = [1, 4, 7, 8, 9, 10, 13, 38, 39];

/// The places of the same for the vehicle.
const VEHICLE: [usize; 19] = [
    168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186,
];

/// A delta that sends one group from 0 and changes nothing else, from a
/// baseline where no value is 0: the baseline, the content and its bytes.
pub(super) fn a_group_from_zero(vehicle: bool) -> (State, Content, Vec<u8>) {
    let mut baseline = State {
        match_state: std::array::from_fn(|place| place as u32 + 1),
        player: std::array::from_fn(|place| place as u32 + 1),
        counters: [1, 2, 3, 4],
        ..State::default()
    };
    let values = baseline.client_mut(9).unwrap();
    *values = std::array::from_fn(|place| place as u32 + 1);

    let mut state = baseline.clone();
    let places: &[usize] = if vehicle { &VEHICLE } else { &POSITION };
    for &place in places {
        state.player[place] = 0;
    }
    let content = Content {
        state,
        position_from_zero: !vehicle,
        vehicle_from_zero: vehicle,
    };
    let bytes = written(|w| {
        w.bit(true);
        w.bit(true);
        w.bits(2, 0);
        w.bit(true);
        w.bit(!vehicle);
        w.bit(vehicle);
        w.bit(false); // form 0
        w.bits(8, 0);
        w.bits(6, 0);
        no_object_then(w, |_| {});
    });
    (baseline, content, bytes)
}

/// Up to the objects: the match and the player as in the baseline or as 0,
/// nothing changed.
pub(super) fn unchanged_until_counters(w: &mut BitWriter, from_baseline: bool) {
    w.bit(from_baseline);
    w.bit(true); // number 0
    w.bits(2, 0); // not removed, nothing changed
    w.bit(from_baseline);
    w.bits(3, 0); // position, vehicle, form 0
    w.bits(8, 0); // no field
}

/// From the objects to the end.
pub(super) fn no_object_then(w: &mut BitWriter, clients: impl FnOnce(&mut BitWriter)) {
    w.number(10, None, 1023);
    clients(w);
    w.bit(false); // end of clients
    w.bit(false); // no actor
    w.bit(false); // no glass
    w.bytes(&[0xca, 0x75]);
    w.bits(2, 0); // no measure
}
