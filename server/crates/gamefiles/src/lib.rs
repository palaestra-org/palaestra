//! Reading of the converted game files.
//!
//! The format of the folder is described in `contracts/game-files/`. This
//! crate only reads: it writes nothing to disk. Its errors name the file and
//! the line, never the content.

mod script;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

pub use script::{Function, Import, Script, Scripts, TextReference, read_script, read_scripts};

/// One object of a map: its keys and their values.
#[derive(Debug)]
pub struct MapObject(BTreeMap<String, String>);

impl MapObject {
    /// The value of `key`, if the object has this key.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
}

/// Why a converted game file could not be used.
#[derive(Debug)]
pub enum Error {
    /// The name cannot be the name of a map. No file was opened.
    MapName { map: String },
    /// The name cannot be the name of a script. No file was opened.
    ScriptName { name: String },
    /// A file or a folder is missing or cannot be read, or a file is not text.
    Unreadable { file: PathBuf, source: io::Error },
    /// The file does not follow its format, for example because it is cut.
    Invalid {
        file: PathBuf,
        /// The wrong line, for a file made of lines.
        line: Option<usize>,
        problem: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MapName { map } => write!(f, "invalid map name {map:?}"),
            Self::ScriptName { name } => write!(f, "invalid script name {name:?}"),
            Self::Unreadable { file, source } => {
                write!(f, "cannot read {}: {source}", file.display())
            }
            Self::Invalid {
                file,
                line,
                problem,
            } => {
                write!(f, "invalid {}", file.display())?;
                if let Some(line) = line {
                    write!(f, ", line {line}")?;
                }
                write!(f, ": {problem}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Reads the object list of `map` from a converted folder, in file order.
pub fn read_map_objects(folder: &Path, map: &str) -> Result<Vec<MapObject>, Error> {
    if !is_name(map) {
        return Err(Error::MapName {
            map: map.to_owned(),
        });
    }
    let file = folder.join("maps").join(map).join("map.ents");
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(source) => return Err(Error::Unreadable { file, source }),
    };
    parse_objects(&text).map_err(|(line, problem)| Error::Invalid {
        file,
        line: Some(line),
        problem,
    })
}

/// Whether `name` can be one part of a path in the folder: a name from a
/// caller or from a file must not lead out of it.
fn is_name(name: &str) -> bool {
    let allowed = |byte: u8| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_');
    !name.is_empty() && name.bytes().all(allowed)
}

/// The objects of a list, or the number of the first wrong line and why.
fn parse_objects(text: &str) -> Result<Vec<MapObject>, (usize, &'static str)> {
    let mut objects = Vec::new();
    // The object whose `{` was read and whose `}` was not.
    let mut open: Option<MapObject> = None;
    let mut last_line = 1;

    for (number, line) in (1..).zip(text.split_terminator('\n')) {
        last_line = number;
        match (line, &mut open) {
            ("{", None) => open = Some(MapObject(BTreeMap::new())),
            ("}", Some(_)) => objects.extend(open.take()),
            (_, Some(object)) => {
                let (key, value) =
                    parse_pair(line).ok_or((number, "expected `\"key\" \"value\"` or `}`"))?;
                if object.0.insert(key, value).is_some() {
                    return Err((number, "key given twice in one object"));
                }
            }
            (_, None) => return Err((number, "expected `{`")),
        }
    }

    if open.is_some() {
        Err((last_line, "object not closed"))
    } else if objects.is_empty() {
        Err((last_line, "no object"))
    } else {
        Ok(objects)
    }
}

fn parse_pair(line: &str) -> Option<(String, String)> {
    let (key, value) = line
        .strip_prefix('"')?
        .strip_suffix('"')?
        .split_once("\" \"")?;
    let quoted = key.contains('"') || value.contains('"');
    (!quoted).then(|| (key.to_owned(), value.to_owned()))
}
