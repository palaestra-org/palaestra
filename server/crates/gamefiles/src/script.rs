//! Compiled scripts: their tables, and the scripts they lead to.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;
use std::{fs, io};

use crate::{Error, is_name};

/// The first bytes of a compiled script of the version that is read.
const MAGIC: [u8; 8] = [0x80, b'G', b'S', b'C', 0x0d, 0x0a, 0x00, 0x06];

/// One compiled script.
#[derive(Debug)]
pub struct Script {
    /// The scripts it includes, by name without extension.
    pub includes: Vec<String>,
    pub functions: Vec<Function>,
    pub imports: Vec<Import>,
    pub text_references: Vec<TextReference>,
}

/// A function that a script defines.
#[derive(Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    /// Its first instruction, counted from the start of the file.
    pub code_offset: usize,
    pub parameters: u8,
}

/// A function that a script calls.
#[derive(Debug, PartialEq, Eq)]
pub struct Import {
    pub function: String,
    /// The script that has it, by name without extension, if one is named.
    pub script: Option<String>,
    /// Where the code uses it, counted from the start of the file.
    pub places: Vec<usize>,
}

/// A text that the code uses.
#[derive(Debug, PartialEq, Eq)]
pub struct TextReference {
    /// It may hold control characters.
    pub text: Vec<u8>,
    /// Where the code uses it, counted from the start of the file.
    pub places: Vec<usize>,
}

/// The scripts reached from a first set of scripts.
#[derive(Debug, Default)]
pub struct Scripts {
    found: BTreeMap<String, Script>,
    missing: BTreeSet<String>,
}

impl Scripts {
    /// A script that was read, by its name with its extension.
    pub fn get(&self, name: &str) -> Option<&Script> {
        self.found.get(name)
    }

    pub fn script_count(&self) -> usize {
        self.found.len()
    }

    pub fn function_count(&self) -> usize {
        self.found
            .values()
            .map(|script| script.functions.len())
            .sum()
    }

    /// The names of the scripts that were asked for and have no file.
    pub fn missing(&self) -> impl Iterator<Item = &str> {
        self.missing.iter().map(String::as_str)
    }
}

/// Reads one script, named as in `maps/mp/name.gsc`.
pub fn read_script(folder: &Path, name: &str) -> Result<Script, Error> {
    if !name.strip_suffix(".gsc").is_some_and(is_script_name) {
        return Err(Error::ScriptName {
            name: name.to_owned(),
        });
    }
    let file = folder.join("scripts").join(name);
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(source) => return Err(Error::Unreadable { file, source }),
    };
    parse(&bytes).map_err(|problem| Error::Invalid {
        file,
        line: None,
        problem,
    })
}

/// Reads the `first` scripts and every script they include or call. A script
/// with no file is listed as missing; a damaged one is an error, and so is a
/// converted folder with no readable `scripts` folder.
pub fn read_scripts(folder: &Path, first: &[&str]) -> Result<Scripts, Error> {
    // A wrong mount must not look like a list of scripts that are all missing.
    let root = folder.join("scripts");
    if let Err(source) = fs::read_dir(&root) {
        return Err(Error::Unreadable { file: root, source });
    }
    let mut scripts = Scripts::default();
    let mut to_read: Vec<String> = first.iter().map(|&name| name.to_owned()).collect();

    while let Some(name) = to_read.pop() {
        if scripts.found.contains_key(&name) || scripts.missing.contains(&name) {
            continue;
        }
        match read_script(folder, &name) {
            Ok(script) => {
                let called = script.imports.iter().filter_map(|i| i.script.as_ref());
                let others = script.includes.iter().chain(called);
                to_read.extend(others.map(|other| format!("{other}.gsc")));
                scripts.found.insert(name, script);
            }
            Err(Error::Unreadable { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
                scripts.missing.insert(name);
            }
            Err(error) => return Err(error),
        }
    }
    Ok(scripts)
}

/// Whether `name`, without extension, can be the name of a script.
fn is_script_name(name: &str) -> bool {
    name.split('/').all(is_name)
}

/// The content of a script, or why it cannot be read.
fn parse(bytes: &[u8]) -> Result<Script, &'static str> {
    let file = Bytes::new(bytes);
    if file.get(0, MAGIC.len())? != MAGIC {
        return Err("not a compiled script of the expected version");
    }
    if file.u32(36)? != bytes.len() || file.u32(40)? != bytes.len() {
        return Err("size differs from the one in the header");
    }
    let code_start = file.u32(20)?;
    let code_size = file.u32(44)?;
    file.get(code_start, code_size)?;
    let code = code_start..code_start + code_size;

    let include_table = file.u32(12)?;
    let includes = (0..usize::from(file.u8(60)?))
        .map(|n| file.script_name(file.u32(include_table + 4 * n)?))
        .collect::<Result<_, _>>()?;

    let function_table = file.u32(28)?;
    let functions = (0..file.u16(52)?)
        .map(|n| {
            let entry = function_table + 12 * n;
            file.get(entry, 12)?;
            Ok(Function {
                name: file.name(file.u16(entry + 8)?)?,
                code_offset: inside(&code, file.u32(entry + 4)?)?,
                parameters: file.u8(entry + 10)?,
            })
        })
        .collect::<Result<_, &'static str>>()?;

    let mut imports = Vec::new();
    let mut entry = file.u32(32)?;
    for _ in 0..file.u16(54)? {
        file.get(entry, 8)?;
        let script = file.u16(entry + 2)?;
        let count = file.u16(entry + 4)?;
        imports.push(Import {
            function: file.name(file.u16(entry)?)?,
            script: if file.text(script)?.is_empty() {
                None
            } else {
                Some(file.script_name(script)?)
            },
            places: file.places(entry + 8, count, &code)?,
        });
        entry += 8 + 4 * count;
    }

    let mut text_references = Vec::new();
    let mut entry = file.u32(24)?;
    for _ in 0..file.u16(50)? {
        file.get(entry, 4)?;
        let count = usize::from(file.u8(entry + 2)?);
        text_references.push(TextReference {
            text: file.copy(file.u16(entry)?)?,
            places: file.places(entry + 4, count, &code)?,
        });
        entry += 4 + 4 * count;
    }

    Ok(Script {
        includes,
        functions,
        imports,
        text_references,
    })
}

/// `place`, if it is in the code.
fn inside(code: &Range<usize>, place: usize) -> Result<usize, &'static str> {
    if code.contains(&place) {
        Ok(place)
    } else {
        Err("offset outside the code")
    }
}

/// The bytes of a file. Every read checks that the file holds it.
struct Bytes<'a> {
    bytes: &'a [u8],
    /// How many bytes of names and texts can still be copied out. Many entries
    /// may point to one long text: without a limit, a small damaged file makes
    /// the reader use a lot of memory.
    copies_left: Cell<usize>,
}

impl<'a> Bytes<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            copies_left: Cell::new(bytes.len()),
        }
    }

    fn get(&self, at: usize, length: usize) -> Result<&'a [u8], &'static str> {
        at.checked_add(length)
            .and_then(|end| self.bytes.get(at..end))
            .ok_or("offset or count past the end of the file")
    }

    fn array<const N: usize>(&self, at: usize) -> Result<[u8; N], &'static str> {
        let mut array = [0; N];
        array.copy_from_slice(self.get(at, N)?);
        Ok(array)
    }

    fn u8(&self, at: usize) -> Result<u8, &'static str> {
        Ok(u8::from_le_bytes(self.array(at)?))
    }

    fn u16(&self, at: usize) -> Result<usize, &'static str> {
        Ok(usize::from(u16::from_le_bytes(self.array(at)?)))
    }

    fn u32(&self, at: usize) -> Result<usize, &'static str> {
        Ok(u32::from_le_bytes(self.array(at)?) as usize)
    }

    /// The bytes from `at` to the next zero byte.
    fn text(&self, at: usize) -> Result<&'a [u8], &'static str> {
        let rest = self.get(at, self.bytes.len().saturating_sub(at))?;
        let end = rest.iter().position(|&byte| byte == 0);
        Ok(&rest[..end.ok_or("text without an end")?])
    }

    /// A copy of the text at `at`, counted against what can be copied.
    fn copy(&self, at: usize) -> Result<Vec<u8>, &'static str> {
        let text = self.text(at)?;
        let left = self.copies_left.get().checked_sub(text.len());
        self.copies_left
            .set(left.ok_or("more text than the file holds")?);
        Ok(text.to_vec())
    }

    fn name(&self, at: usize) -> Result<String, &'static str> {
        String::from_utf8(self.copy(at)?).map_err(|_| "name that is not text")
    }

    /// The name of another script, which becomes part of a path.
    fn script_name(&self, at: usize) -> Result<String, &'static str> {
        let name = self.name(at)?;
        if is_script_name(&name) {
            Ok(name)
        } else {
            Err("name that cannot be the name of a script")
        }
    }

    fn places(
        &self,
        at: usize,
        count: usize,
        code: &Range<usize>,
    ) -> Result<Vec<usize>, &'static str> {
        (0..count)
            .map(|n| inside(code, self.u32(at + 4 * n)?))
            .collect()
    }
}
