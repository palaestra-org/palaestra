//! The files of a match: the scripts of its mode and of its map, and the
//! map's objects.

use std::path::Path;

use gamefiles::{Error, MapObject, Scripts, read_map_objects, read_scripts};
use tracing::{error, info};

/// A mode, and what the server looks for in the files for it.
pub struct Mode {
    /// Its short name in the game.
    pub name: &'static str,
    /// The class of the objects where a player can appear.
    pub spawn_class: &'static str,
}

/// Free-for-all.
pub const FREE_FOR_ALL: Mode = Mode {
    name: "dm",
    spawn_class: "mp_dm_spawn",
};

/// What the server keeps of the files of a match.
#[derive(Debug)]
pub struct MatchFiles {
    pub scripts: Scripts,
    pub map_objects: Vec<MapObject>,
}

/// Reads the files of a match on `map` in `mode` from the converted `folder`,
/// and logs what was read and what is wrong. `None` means that the server cannot
/// use them: it must keep running and refuse players.
pub fn load(folder: Option<&Path>, map: &str, mode: &Mode) -> Option<MatchFiles> {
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
    let scripts = load_scripts(folder, map, mode);
    let map_objects = load_map(folder, map, mode);
    Some(MatchFiles {
        scripts: scripts?,
        map_objects: map_objects?,
    })
}

fn load_scripts(folder: &Path, map: &str, mode: &Mode) -> Option<Scripts> {
    // Scripts call each other by these names, so the converted folder keeps
    // them. Every other script is reached from these two.
    let of_mode = format!("maps/mp/gametypes/{}.gsc", mode.name);
    let of_map = format!("maps/mp/{map}.gsc");
    let scripts = read_scripts(folder, &[&of_mode, &of_map])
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

fn load_map(folder: &Path, map: &str, mode: &Mode) -> Option<Vec<MapObject>> {
    let objects = read_map_objects(folder, map)
        .map_err(|error| log(&error))
        .ok()?;
    let spawn_points = objects
        .iter()
        .filter(|object| object.get("classname") == Some(mode.spawn_class))
        .count();
    info!(map, objects = objects.len(), spawn_points, "map read");
    if spawn_points == 0 {
        error!(map, classname = mode.spawn_class, "no spawn point");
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
