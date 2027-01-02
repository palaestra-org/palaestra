//! The dedicated server. Today it loads the game files, then waits.

use std::env;
use std::path::PathBuf;
use std::thread;

use server::match_files::{self, FREE_FOR_ALL};

/// The map and the mode of every match: there are no settings yet.
const MAP: &str = "mp_nuketown_2020";
const MODE: match_files::Mode = FREE_FOR_ALL;

fn main() {
    // One line each on standard output, with the time in UTC.
    tracing_subscriber::fmt().with_target(false).init();
    let folder = env::args_os().nth(1).map(PathBuf::from);
    // Kept in memory for as long as the server runs.
    let _match_files = match_files::load(folder.as_deref(), MAP, &MODE);
    loop {
        thread::park();
    }
}
