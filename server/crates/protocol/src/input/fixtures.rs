//! Bodies written by hand, for the tests of reading and writing.

use super::{ClientBlock, Input};
use crate::bits::{BitWriter, written};

pub(super) const KEY: u32 = 0x0123_4567;
pub(super) const VIEW: [u16; 3] = [100, 200, 0];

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
        ..Input::default()
    }
}

pub(super) fn one_block(inputs: Vec<Input>) -> Vec<ClientBlock<'static>> {
    vec![ClientBlock::Inputs {
        from_update: true,
        inputs,
    }]
}

/// Two inputs in their short form, and their bytes.
pub(super) fn two_short_inputs() -> (Vec<ClientBlock<'static>>, Vec<u8>) {
    let first = Input {
        time: 1000,
        yaw: 0x0200,
        forward: 127,
        ..resting()
    };
    let second = Input {
        time: 1005,
        ..first
    };
    let bytes = written(|w| {
        w.bits(3, 0);
        w.bytes(&[2]);
        // The time on 4 bytes, changed, short form.
        w.bit(false);
        w.bytes(&1000_u32.to_le_bytes());
        w.bits(1, 1 ^ KEY);
        w.bits(1, KEY);
        let timed = KEY ^ 1000;
        w.bits(1, timed); // button 31, off
        w.bit(false); // pitch
        w.bit(true);
        w.bytes(&(0x0200 ^ timed as u16).to_le_bytes());
        w.bit(true);
        w.bytes(&[127 ^ timed as u8]);
        for _ in 0..6 {
            w.bit(false);
        }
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
        roll: 3,
        buttons: 1 << 15 | 1 << 44,
        weapon: 0x2ab_cdef,
        unknown_with_button_15: [0, 9, 0],
        unknown_8_bits: 6,
        unknown_with_button_44: 0x1234,
        ..resting()
    };
    let bytes = written(|w| {
        w.bits(3, 0);
        w.bytes(&[1]);
        w.bit(true);
        w.bytes(&[7]);
        w.bits(1, 1 ^ KEY);
        w.bits(1, 1 ^ KEY); // long form
        w.bits(1, KEY); // button 31, off
        for _ in 0..9 {
            w.bit(false);
        }
        // The key changes here.
        let timed = KEY ^ 7;
        w.bit(true);
        w.bytes(&(3 ^ timed as u16).to_le_bytes());
        w.bit(true);
        w.bits(32, (1 << 15) ^ timed);
        w.bit(true);
        w.bits(32, (1 << 12) ^ timed);
        w.bit(true);
        w.bits(26, 0x2ab_cdef ^ timed);
        w.bit(false);
        w.bit(false);
        // With button 15: three optional bytes.
        w.bit(false);
        w.bit(true);
        w.bytes(&[9 ^ timed as u8]);
        w.bit(false);
        // The pair of 10 and 8 bits.
        w.bit(true);
        w.bit(false);
        w.bit(true);
        w.bits(8, 6 ^ timed);
        // With button 44.
        w.bit(true);
        w.bits(16, 0x1234 ^ timed);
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
