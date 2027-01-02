//! Reads the content of an update.

use std::collections::BTreeMap;

use super::{
    AFTER_GLASS, CLIENT_NUMBER, COUNTERS, Content, MAX_CLIENTS, NO_OBJECT, OBJECT_NUMBER,
    PLAYER_LAST, PLAYER_STEPS, STEPS, State, UNBUILT_PARTS, UpdateError, resent, reset,
};
use crate::bits::{BitReader, width};
use crate::fields::Field;
use crate::tables::{CLIENT, MATCH, PLAYER};

/// Reads the content of an update, and returns what follows it. `time` is the
/// server time of its header. `baseline` is `None` for a full update.
pub fn read<'a>(
    bytes: &'a [u8],
    time: u32,
    baseline: Option<&State>,
) -> Result<(Content, &'a [u8]), UpdateError> {
    let reader = &mut BitReader::new(bytes);
    let zero = State::default();
    let from = |flag: bool| match (flag, baseline) {
        (false, _) => Ok(&zero),
        (true, Some(baseline)) => Ok(baseline),
        (true, None) => Err(UpdateError::Malformed("no baseline")),
    };

    let old = from(reader.bit()?)?;
    reader.number(0, None)?;
    if reader.bit()? {
        return Err(UpdateError::Malformed("the match removed"));
    }
    let match_state = read_element(reader, &MATCH, &old.match_state, time)?;

    let old = from(reader.bit()?)?;
    let position_from_zero = reader.bit()?;
    let vehicle_from_zero = reader.bit()?;
    let old_player = reset(&old.player, position_from_zero, vehicle_from_zero);
    if reader.bit()? {
        return Err(UpdateError::NotBuilt("set of changed fields"));
    }
    let past_last = reader.bits(PLAYER_LAST)? as usize;
    let player = match past_last.checked_sub(1) {
        Some(last) => read_fields(reader, &PLAYER, &old_player, last, PLAYER_STEPS, time)?,
        None => old_player,
    };
    let mut counters = old.counters;
    if reader.bit()? {
        let sent = reader.bits(COUNTERS as u32)?;
        for (place, counter) in counters.iter_mut().enumerate() {
            if sent & 1 << place != 0 {
                *counter = if place + 1 == COUNTERS {
                    reader.byte()?.into()
                } else {
                    reader.u16()?
                };
            }
        }
    }
    for part in UNBUILT_PARTS {
        if reader.bit()? {
            return Err(UpdateError::NotBuilt(part));
        }
    }

    if reader.number(OBJECT_NUMBER, None)? != NO_OBJECT {
        return Err(UpdateError::NotBuilt("objects"));
    }

    let mut clients = baseline.map_or_else(BTreeMap::new, |state| state.clients.clone());
    // Assumption: client numbers rise, as object numbers do.
    let mut last = None;
    while reader.bit()? {
        let number = reader.number(CLIENT_NUMBER, last)?;
        let rising = last.is_none_or(|last| number > last);
        let client = u8::try_from(number).ok().filter(|&n| n < MAX_CLIENTS);
        let client = client
            .filter(|_| rising)
            .ok_or(UpdateError::Malformed("a client out of order"))?;
        last = Some(number);
        if reader.bit()? {
            let gone = clients.remove(&client);
            gone.ok_or(UpdateError::Malformed("a client removed that is not there"))?;
        } else {
            // Assumption: a client that the baseline does not hold starts from
            // 0, as every state does.
            let old = clients.remove(&client).unwrap_or([0; CLIENT.len()]);
            clients.insert(client, read_element(reader, &CLIENT, &old, time)?);
        }
    }

    if reader.bit()? {
        return Err(UpdateError::NotBuilt("actors"));
    }
    if reader.bit()? {
        return Err(UpdateError::NotBuilt("glass"));
    }
    if reader.array()? != AFTER_GLASS {
        return Err(UpdateError::Malformed("no mark after the glass"));
    }
    if reader.bits(2)? != 0 {
        return Err(UpdateError::NotBuilt("measures"));
    }

    let state = State {
        match_state,
        player,
        counters,
        clients,
    };
    let content = Content {
        state,
        position_from_zero,
        vehicle_from_zero,
    };
    Ok((content, reader.rest()))
}

fn read_element<const N: usize>(
    reader: &mut BitReader<'_>,
    table: &[Field; N],
    old: &[u32; N],
    time: u32,
) -> Result<[u32; N], UpdateError> {
    if !reader.bit()? {
        return Ok(*old);
    }
    // An ignored bit.
    reader.bit()?;
    let last = reader.bits(width(table.len() as u32))? as usize;
    read_fields(reader, table, old, last, STEPS, time)
}

/// Reads the changed fields up to the one at `last`, then those that are sent
/// again.
fn read_fields<const N: usize>(
    reader: &mut BitReader<'_>,
    table: &[Field; N],
    old: &[u32; N],
    last: usize,
    group: u32,
    time: u32,
) -> Result<[u32; N], UpdateError> {
    if last >= N {
        return Err(UpdateError::Malformed("a field past the last one"));
    }
    let mut values = *old;
    let mut previous = None;
    while previous != Some(last) {
        let step = reader.step(group)? as usize;
        let place = previous.map_or(Some(step - 1), |previous: usize| previous.checked_add(step));
        let place = place
            .filter(|&place| place <= last)
            .ok_or(UpdateError::Malformed("a field past the last one"))?;
        values[place] = table[place].read(reader, old[place], time)?;
        previous = Some(place);
    }
    // Assumption: a field sent again that also changed starts from the baseline
    // both times.
    for place in resent(table, last) {
        values[place] = table[place].read(reader, old[place], time)?;
    }
    Ok(values)
}

#[cfg(test)]
mod tests;
