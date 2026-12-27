//! A model of the history of updates that the client keeps (E01-REQ-53).
//!
//! It uses nothing from the server, neither code nor constant: otherwise it
//! would repeat the server's mistakes. It moves to the simulated client when
//! that exists.

/// The client keeps 16 places (AD-1), counted here in message numbers.
///
/// Assumption: a message without an update takes a place in the history too.
/// This is the stricter reading.
const HISTORY: usize = 16;

#[derive(Default)]
pub struct ClientHistory {
    /// The update of message `n`, once received, sits in place `n % HISTORY`.
    held: [Option<u64>; HISTORY],
    newest: Option<u64>,
}

impl ClientHistory {
    /// Takes an update as it arrives, and says whether the client
    /// acknowledges it. Fails on a delta that the client cannot decode.
    pub fn receive(&mut self, number: u64, baseline: Option<u64>) -> Result<bool, String> {
        let refused = |baseline| {
            Err(format!(
                "update {number} is a delta from update {baseline}, \
                 which the client does not hold"
            ))
        };
        // Too old, whatever the client has received (E01-REQ-53).
        if let Some(baseline) = baseline
            && number
                .checked_sub(baseline)
                .is_none_or(|age| age >= HISTORY as u64)
        {
            return refused(baseline);
        }
        // Assumption: the client drops an update older than one it already has.
        if self.newest >= Some(number) {
            return Ok(false);
        }
        if let Some(baseline) = baseline
            && self.held[baseline as usize % HISTORY] != Some(baseline)
        {
            return refused(baseline);
        }
        self.held[number as usize % HISTORY] = Some(number);
        self.newest = Some(number);
        Ok(true)
    }
}
