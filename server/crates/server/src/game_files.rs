//! The game files that the server loads at startup.

use std::path::Path;

use gamefiles::{Error, MapObject, Scripts, read_map_objects, read_scripts};
use tracing::{error, info};

/// The map that the server runs, and its mode: free-for-all.
const MAP: &str = "mp_nuketown_2020";
/// The scripts of the mode and of the map. The others are reached from them.
const FIRST_SCRIPTS: [&str; 2] = ["maps/mp/gametypes/dm.gsc", "maps/mp/mp_nuketown_2020.gsc"];
/// The class of the objects where a player can appear in this mode.
const SPAWN_CLASS: &str = "mp_dm_spawn";

/// What the server keeps of the game files.
#[derive(Debug)]
pub struct GameFiles {
    pub scripts: Scripts,
    pub map_objects: Vec<MapObject>,
}

/// Reads the game files from the converted `folder`, and logs what was read and
/// what is wrong. `None` means that the server cannot use them: it must keep
/// running and refuse players.
pub fn load(folder: Option<&Path>) -> Option<GameFiles> {
    let Some(folder) = folder else {
        error!("no game files folder: give it as the first argument");
        return None;
    };
    // A wrong mount: one line about the folder, not one about each file.
    if let Err(cause) = folder.read_dir() {
        error!(?folder, %cause, "cannot read the game files folder");
        return None;
    }
    // Both are read before giving up, so that one start names both problems.
    let scripts = load_scripts(folder);
    let map_objects = load_map(folder);
    Some(GameFiles {
        scripts: scripts?,
        map_objects: map_objects?,
    })
}

fn load_scripts(folder: &Path) -> Option<Scripts> {
    let scripts = read_scripts(folder, &FIRST_SCRIPTS)
        .map_err(|error| log(&error))
        .ok()?;
    info!(
        scripts = scripts.script_count(),
        functions = scripts.function_count(),
        "scripts read"
    );
    for name in scripts.missing() {
        error!(name, "missing script");
    }
    let complete = scripts.missing().next().is_none();
    complete.then_some(scripts)
}

fn load_map(folder: &Path) -> Option<Vec<MapObject>> {
    let objects = read_map_objects(folder, MAP)
        .map_err(|error| log(&error))
        .ok()?;
    let spawn_points = objects
        .iter()
        .filter(|object| object.get("classname") == Some(SPAWN_CLASS))
        .count();
    info!(map = MAP, objects = objects.len(), spawn_points, "map read");
    if spawn_points == 0 {
        error!(map = MAP, classname = SPAWN_CLASS, "no spawn point");
        return None;
    }
    Some(objects)
}

/// Logs why a file cannot be used. A path goes in with `?`, which escapes it:
/// a name with a line break cannot add a line to the logs.
fn log(error: &Error) {
    match error {
        Error::Unreadable { file, source } => error!(?file, cause = %source, "cannot read"),
        Error::Invalid {
            file,
            line,
            problem,
        } => error!(?file, line = *line, problem, "invalid"),
        // The two other errors escape the name they show.
        other => error!("{other}"),
    }
}
