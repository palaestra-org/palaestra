//! Bodies written by hand, for the tests of reading and writing.

use super::{ClientBlock, Input};
use crate::bits::{BitWriter, written};

pub(super) const KEY: u32 = 0x0123_4567;
pub(super) const VIEW: [u16; 3] = [100, 200, 300];

/// The end of a block of inputs as written here, and the end of the body.
pub(super) fn end(w: &mut BitWriter) {
    w.bytes(&[0; 16]);
    w.bit(false);
    w.bit(false);
    w.bits(3, 3);
}

pub(super) fn resting() -> Input {
    Input {
        pitch: 100,
        yaw: 200,
        roll: 300,
        ..Input::default()
    }
}

pub(super) fn one_block(inputs: Vec<Input>) -> Vec<ClientBlock<'static>> {
    vec![ClientBlock::Inputs {
        from_update: true,
        inputs,
    }]
}

/// An optional byte, short or number that is there, hidden with `key`.
fn byte(w: &mut BitWriter, value: u8, key: u32) {
    w.bit(true);
    w.bytes(&[value ^ key as u8]);
}

fn short(w: &mut BitWriter, value: u16, key: u32) {
    w.bit(true);
    w.bytes(&(value ^ key as u16).to_le_bytes());
}

fn number(w: &mut BitWriter, length: u32, value: u32, key: u32) {
    w.bit(true);
    w.bits(length, value ^ key);
}

/// Two inputs in their short form, and their bytes. The time of the first is
/// odd, so that it changes the lowest bit of the key.
pub(super) fn two_short_inputs() -> (Vec<ClientBlock<'static>>, Vec<u8>) {
    let first = Input {
        time: 1001,
        pitch: 0x0102,
        yaw: 0x0304,
        forward: 127,
        right: -127,
        buttons: 1 << 31,
        unknown_bytes: [5, 6],
        unknown_shorts: [0x0708, 0x090a, 0x0b0c],
        ..resting()
    };
    let second = Input {
        time: 1006,
        ..first
    };
    let bytes = written(|w| {
        w.bits(3, 0);
        w.bytes(&[2]);
        // The time on 4 bytes, changed, short form.
        w.bit(false);
        w.bytes(&1001_u32.to_le_bytes());
        w.bits(1, 1 ^ KEY);
        w.bits(1, KEY);
        let timed = KEY ^ 1001;
        w.bits(1, 1 ^ timed); // button 31, on
        short(w, 0x0102, timed);
        short(w, 0x0304, timed);
        byte(w, 127, timed);
        byte(w, 0x81, timed); // -127
        byte(w, 5, timed);
        byte(w, 6, timed);
        short(w, 0x0708, timed);
        short(w, 0x090a, timed);
        short(w, 0x0b0c, timed);
        // 5 ms later, nothing else changed.
        w.bit(true);
        w.bytes(&[5]);
        w.bits(1, KEY);
        end(w);
    });

    (one_block(vec![first, second]), bytes)
}

/// An input in its long form, and its bytes.
pub(super) fn a_long_input() -> (Vec<ClientBlock<'static>>, Vec<u8>) {
    let input = Input {
        time: 7,
        pitch: 0x1112,
        yaw: 0x1314,
        roll: 0x1516,
        forward: 17,
        right: -18,
        buttons: 1 << 15 | 1 << 31 | 1 << 44,
        weapon: 0x2ab_cdef,
        second_weapon: 0x111_2222,
        third_weapon: 0x333_4444,
        unknown_bytes: [19, 20],
        unknown_shorts: [0x2122, 0x2324, 0x2526],
        unknown_with_button_15: [31, 32, 33],
        unknown_10_bits: 0x2b5,
        unknown_8_bits: 0x69,
        unknown_with_button_44: 0x1234,
    };
    let bytes = written(|w| {
        w.bits(3, 0);
        w.bytes(&[1]);
        w.bit(true);
        w.bytes(&[7]);
        w.bits(1, 1 ^ KEY);
        w.bits(1, 1 ^ KEY); // long form
        w.bits(1, 1 ^ KEY); // button 31, on
        short(w, 0x1112, KEY);
        short(w, 0x1314, KEY);
        byte(w, 17, KEY);
        byte(w, 0xee, KEY); // -18
        byte(w, 19, KEY);
        byte(w, 20, KEY);
        short(w, 0x2122, KEY);
        short(w, 0x2324, KEY);
        short(w, 0x2526, KEY);
        // The key changes here.
        let timed = KEY ^ 7;
        short(w, 0x1516, timed);
        number(w, 32, 1 << 15 | 1 << 31, timed);
        number(w, 32, 1 << 12, timed);
        number(w, 26, 0x2ab_cdef, timed);
        number(w, 26, 0x111_2222, timed);
        number(w, 26, 0x333_4444, timed);
        // With button 15.
        byte(w, 31, timed);
        byte(w, 32, timed);
        byte(w, 33, timed);
        // The pair of 10 and 8 bits.
        w.bit(true);
        number(w, 10, 0x2b5, timed);
        number(w, 8, 0x69, timed);
        // With button 44.
        number(w, 16, 0x1234, timed);
        end(w);
    });

    (one_block(vec![input]), bytes)
}

/// An input that only holds its time, `later` ms after the resting one, sent on
/// 1 byte or on 4, and its bytes.
pub(super) fn an_input_later(later: u32) -> (Vec<ClientBlock<'static>>, Vec<u8>) {
    let input = Input {
        time: later,
        ..resting()
    };
    let bytes = written(|w| {
        w.bits(3, 0);
        w.bytes(&[1]);
        match u8::try_from(later) {
            Ok(later) => {
                w.bit(true);
                w.bytes(&[later]);
            }
            Err(_) => {
                w.bit(false);
                w.bytes(&later.to_le_bytes());
            }
        }
        w.bits(1, KEY);
        end(w);
    });

    (one_block(vec![input]), bytes)
}

/// A command, and its bytes.
pub(super) fn a_command() -> (Vec<ClientBlock<'static>>, Vec<u8>) {
    let bytes = written(|w| {
        w.bits(3, 2);
        w.bytes(&12_u32.to_le_bytes());
        w.bytes(b"say hi\0");
        w.bits(3, 3);
    });
    let blocks = [ClientBlock::Command {
        number: 12,
        text: b"say hi",
    }];

    (blocks.to_vec(), bytes)
}
