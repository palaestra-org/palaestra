//! Loading the files of a match. Every file is invented and written here.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use server::match_files::{FREE_FOR_ALL, MatchFiles, Mode, load};

const MAP: &str = "mp_nuketown_2020";
const INVENTED_MODE: Mode = Mode {
    name: "invented",
    spawn_class: "mp_invented_spawn",
};
const OBJECT_LIST: &str = "maps/mp_nuketown_2020/map.ents";
const MODE_SCRIPT: &str = "scripts/maps/mp/gametypes/dm.gsc";
const MAP_SCRIPT: &str = "scripts/maps/mp/mp_nuketown_2020.gsc";
const INCLUDED_SCRIPT: &str = "scripts/maps/mp/invented.gsc";

/// Three objects, two of them spawn points.
const OBJECTS: &str = "{\n\"classname\" \"worldspawn\"\n}\n\
                       {\n\"classname\" \"mp_dm_spawn\"\n}\n\
                       {\n\"classname\" \"mp_dm_spawn\"\n}\n";

/// A compiled script with `functions` functions and `includes`, after
/// `contracts/game-files/`. It has no import and no text reference.
fn script(functions: usize, includes: &[&str]) -> Vec<u8> {
    const CODE: usize = 64;
    let function_table = CODE + 8;
    let include_table = function_table + 12 * functions;
    let texts = include_table + 4 * includes.len();

    // The name of every function, then the names of the included scripts.
    let mut names = b"f\0".to_vec();
    let mut include_names = Vec::new();
    for include in includes {
        include_names.push(texts + names.len());
        names.extend(include.bytes());
        names.push(0);
    }
    let size = texts + names.len();

    let mut bytes = vec![0; function_table];
    bytes[..8].copy_from_slice(&[0x80, b'G', b'S', b'C', 0x0d, 0x0a, 0x00, 0x06]);
    let mut put = |at: usize, value: usize| {
        bytes[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes());
    };
    for (at, value) in [
        (12, include_table),
        (20, CODE),
        (24, size),
        (28, function_table),
        (32, size),
        (36, size),
        (40, size),
        (44, 8),
    ] {
        put(at, value);
    }
    bytes[52..54].copy_from_slice(&(functions as u16).to_le_bytes());
    bytes[60] = includes.len() as u8;
    for _ in 0..functions {
        bytes.extend(0u32.to_le_bytes());
        bytes.extend((CODE as u32).to_le_bytes());
        bytes.extend((texts as u16).to_le_bytes());
        bytes.extend([0, 0]);
    }
    for at in include_names {
        bytes.extend((at as u32).to_le_bytes());
    }
    bytes.extend(names);
    bytes
}

fn empty_folder(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn write(folder: &Path, file: &str, content: impl AsRef<[u8]>) {
    let file = folder.join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, content).unwrap();
}

/// A folder that the server can use: 3 scripts, 6 functions, 2 spawn points.
fn good_folder(test: &str) -> PathBuf {
    let folder = empty_folder(test);
    write(&folder, OBJECT_LIST, OBJECTS);
    write(&folder, MODE_SCRIPT, script(2, &["maps/mp/invented"]));
    write(&folder, MAP_SCRIPT, script(1, &[]));
    write(&folder, INCLUDED_SCRIPT, script(3, &[]));
    folder
}

#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Loads a free-for-all on Nuketown, and returns what was logged.
fn load_and_log(folder: Option<&Path>) -> (Option<MatchFiles>, Vec<String>) {
    load_match_and_log(folder, MAP, &FREE_FOR_ALL)
}

/// Loads, and returns what was logged: each line without its time.
fn load_match_and_log(
    folder: Option<&Path>,
    map: &str,
    mode: &Mode,
) -> (Option<MatchFiles>, Vec<String>) {
    let output = Output::default();
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_target(false)
        .with_writer(move || writer.clone())
        .finish();
    let loaded = tracing::subscriber::with_default(subscriber, || load(folder, map, mode));
    let text = String::from_utf8(output.0.lock().unwrap().clone()).unwrap();
    let lines = text
        .lines()
        .map(|line| line.split_once(' ').unwrap().1.trim_start().to_owned())
        .collect();
    (loaded, lines)
}

const SCRIPTS_READ: &str = "INFO scripts read scripts=3 functions=6";
const MAP_READ: &str = "INFO map read map=\"mp_nuketown_2020\" objects=3 spawn_points=2";

#[test]
fn good_files_are_kept_and_counted() {
    // Arrange
    let folder = good_folder("load_good");

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    let loaded = loaded.expect("the folder can be used");
    assert_eq!(loaded.scripts.script_count(), 3);
    assert_eq!(loaded.map_objects.len(), 3);
    assert_eq!(lines, [SCRIPTS_READ, MAP_READ]);
}

#[test]
fn another_map_and_another_mode_are_read_from_their_own_files() {
    // Arrange
    let folder = empty_folder("load_other_match");
    write(
        &folder,
        "maps/mp_other/map.ents",
        "{\n\"classname\" \"worldspawn\"\n}\n\
         {\n\"classname\" \"mp_dm_spawn\"\n}\n\
         {\n\"classname\" \"mp_dm_spawn\"\n}\n\
         {\n\"classname\" \"mp_invented_spawn\"\n}\n",
    );
    write(
        &folder,
        "scripts/maps/mp/gametypes/invented.gsc",
        script(4, &[]),
    );
    write(&folder, "scripts/maps/mp/mp_other.gsc", script(1, &[]));

    // Act
    let (loaded, lines) = load_match_and_log(Some(&folder), "mp_other", &INVENTED_MODE);

    // Assert
    assert!(loaded.is_some(), "{lines:?}");
    assert_eq!(
        lines,
        [
            "INFO scripts read scripts=2 functions=5",
            "INFO map read map=\"mp_other\" objects=4 spawn_points=1",
        ]
    );
}

#[test]
fn a_missing_spawn_point_is_reported_with_the_map_and_class_of_the_match() {
    // Arrange
    let folder = empty_folder("load_other_no_spawn");
    // Its spawn points are those of another mode.
    write(&folder, "maps/mp_other/map.ents", OBJECTS);
    write(
        &folder,
        "scripts/maps/mp/gametypes/invented.gsc",
        script(1, &[]),
    );
    write(&folder, "scripts/maps/mp/mp_other.gsc", script(1, &[]));

    // Act
    let (loaded, lines) = load_match_and_log(Some(&folder), "mp_other", &INVENTED_MODE);

    // Assert
    assert!(loaded.is_none());
    assert_eq!(
        lines[1..],
        [
            "INFO map read map=\"mp_other\" objects=3 spawn_points=0",
            "ERROR no spawn point map=\"mp_other\" classname=\"mp_invented_spawn\"",
        ]
    );
}

#[test]
fn a_map_name_that_leads_out_of_the_folder_is_refused() {
    // Arrange
    let folder = good_folder("load_map_outside");

    // Act
    let (loaded, lines) =
        load_match_and_log(Some(&folder), "../maps/mp_nuketown_2020", &FREE_FOR_ALL);

    // Assert
    assert!(loaded.is_none());
    assert_eq!(
        lines,
        [
            "ERROR invalid script name \"maps/mp/../maps/mp_nuketown_2020.gsc\"",
            "ERROR invalid map name \"../maps/mp_nuketown_2020\"",
        ]
    );
}

#[test]
fn with_no_folder_players_are_refused_and_one_line_says_why() {
    // Act
    let (loaded, lines) = load_and_log(None);

    // Assert
    assert!(loaded.is_none());
    assert_eq!(
        lines,
        ["ERROR no game files folder: give it as the first argument"]
    );
}

#[test]
fn a_missing_folder_is_one_line_that_names_it() {
    // Arrange
    let folder = empty_folder("load_no_folder").join("absent");

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    let start = format!("ERROR cannot read the game files folder folder={folder:?} cause=");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with(&start), "{lines:?}");
}

#[test]
fn an_empty_folder_names_the_scripts_folder_and_the_object_list() {
    // Arrange
    let folder = empty_folder("load_empty");

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    let scripts = folder.join("scripts");
    let objects = folder
        .join("maps")
        .join("mp_nuketown_2020")
        .join("map.ents");
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].starts_with(&format!("ERROR cannot read file={scripts:?} cause=")));
    assert!(lines[1].starts_with(&format!("ERROR cannot read file={objects:?} cause=")));
}

#[test]
fn a_folder_with_only_the_object_list_counts_it_and_refuses_players() {
    // Arrange
    let folder = empty_folder("load_one_file");
    write(&folder, OBJECT_LIST, OBJECTS);

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].starts_with("ERROR cannot read file="), "{lines:?}");
    assert_eq!(lines[1], MAP_READ);
}

#[test]
fn a_script_cut_short_is_named_and_the_map_is_still_read() {
    // Arrange
    let folder = good_folder("load_script_cut");
    let whole = script(2, &["maps/mp/invented"]);
    write(&folder, MODE_SCRIPT, &whole[..whole.len() - 1]);

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    let file = folder.join("scripts").join("maps/mp/gametypes/dm.gsc");
    assert_eq!(
        lines,
        [
            format!(
                "ERROR invalid file={file:?} problem=\"size differs from the one in the header\""
            ),
            MAP_READ.to_owned(),
        ]
    );
}

#[test]
fn an_object_list_cut_short_is_named_with_its_line() {
    // Arrange
    let folder = good_folder("load_objects_cut");
    write(&folder, OBJECT_LIST, "{\n\"classname\" \"worldspawn\"\n");

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    let file = folder
        .join("maps")
        .join("mp_nuketown_2020")
        .join("map.ents");
    assert_eq!(
        lines,
        [
            SCRIPTS_READ.to_owned(),
            format!("ERROR invalid file={file:?} line=2 problem=\"object not closed\""),
        ]
    );
}

#[test]
fn one_damaged_script_among_good_ones_is_named() {
    // Arrange
    let folder = good_folder("load_one_damaged");
    write(&folder, INCLUDED_SCRIPT, "not a script");

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    let file = folder.join("scripts").join("maps/mp/invented.gsc");
    let start = format!("ERROR invalid file={file:?} problem=");
    assert!(lines[0].starts_with(&start), "{lines:?}");
}

#[test]
fn every_missing_script_is_named() {
    // Arrange
    let folder = good_folder("load_missing_scripts");
    let includes = ["maps/mp/invented_second", "maps/mp/invented_first"];
    write(&folder, INCLUDED_SCRIPT, script(3, &includes));

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    assert_eq!(
        lines,
        [
            SCRIPTS_READ,
            "ERROR missing script name=\"maps/mp/invented_first.gsc\"",
            "ERROR missing script name=\"maps/mp/invented_second.gsc\"",
            MAP_READ,
        ]
    );
}

#[test]
fn a_map_with_no_spawn_point_refuses_players() {
    // Arrange
    let folder = good_folder("load_no_spawn");
    write(&folder, OBJECT_LIST, "{\n\"classname\" \"worldspawn\"\n}\n");

    // Act
    let (loaded, lines) = load_and_log(Some(&folder));

    // Assert
    assert!(loaded.is_none());
    assert_eq!(
        lines[1..],
        [
            "INFO map read map=\"mp_nuketown_2020\" objects=1 spawn_points=0",
            "ERROR no spawn point map=\"mp_nuketown_2020\" classname=\"mp_dm_spawn\"",
        ]
    );
}

#[test]
fn a_folder_name_with_a_line_break_cannot_add_a_line() {
    // Arrange
    let folder = empty_folder("load_line_break").join("a\nERROR false line");

    // Act
    let (_, lines) = load_and_log(Some(&folder));

    // Assert
    assert_eq!(lines.len(), 1, "{lines:?}");
}

// Windows does not allow such a folder.
#[cfg(unix)]
#[test]
fn a_file_path_with_a_line_break_cannot_add_a_line() {
    // Arrange
    let folder = empty_folder("load_file_line_break").join("a\nERROR false line");
    fs::create_dir(&folder).unwrap();
    // No scripts folder, and a damaged object list.
    write(&folder, OBJECT_LIST, "{\n");

    // Act
    let (_, lines) = load_and_log(Some(&folder));

    // Assert
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].starts_with("ERROR cannot read "), "{lines:?}");
    assert!(lines[1].starts_with("ERROR invalid "), "{lines:?}");
}

#[test]
fn the_logs_never_show_the_content_of_a_file() {
    // Arrange
    let folder = good_folder("load_no_content");
    write(
        &folder,
        OBJECT_LIST,
        "{\n\"classname\" \"MARKER\"\n}\nMARKER\n",
    );
    write(&folder, MODE_SCRIPT, script(1, &["MARKER"]));

    // Act
    let (_, lines) = load_and_log(Some(&folder));

    // Assert
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(!lines.join("\n").contains("MARKER"), "{lines:?}");
}
