//! The dedicated server. Today it loads the game files, then waits.

use std::env;
use std::path::PathBuf;
use std::thread;

use server::game_files;

fn main() {
    // One line each on standard output, with the time in UTC.
    tracing_subscriber::fmt().with_target(false).init();
    let folder = env::args_os().nth(1).map(PathBuf::from);
    // Kept in memory for as long as the server runs.
    let _game_files = game_files::load(folder.as_deref());
    loop {
        thread::park();
    }
}
