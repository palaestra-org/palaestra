//! Builds invented compiled scripts, and writes them in a converted folder.

use std::fs;
use std::path::{Path, PathBuf};

/// An invented script, turned into bytes by `build`.
#[derive(Default)]
pub struct Invented {
    pub includes: &'static [&'static str],
    /// Name and number of parameters.
    pub functions: &'static [(&'static str, u8)],
    /// Function, the script that has it (empty when none does) and the number
    /// of places that use it.
    pub imports: &'static [(&'static str, &'static str, usize)],
    /// Text and number of places that use it.
    pub texts: &'static [(&'static [u8], usize)],
}

/// Where the parts of a built script are, to damage one of them.
pub struct Built {
    pub bytes: Vec<u8>,
    pub code: usize,
    pub include_table: usize,
    pub function_table: usize,
    pub import_table: usize,
    pub text_table: usize,
}

pub const MAGIC: [u8; 8] = [0x80, b'G', b'S', b'C', 0x0d, 0x0a, 0x00, 0x06];

pub fn put_u16(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 2].copy_from_slice(&u16::try_from(value).unwrap().to_le_bytes());
}

pub fn put_u32(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 4].copy_from_slice(&u32::try_from(value).unwrap().to_le_bytes());
}

pub fn push_u16(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend(u16::try_from(value).unwrap().to_le_bytes());
}

pub fn push_u32(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend(u32::try_from(value).unwrap().to_le_bytes());
}

pub fn push_text(bytes: &mut Vec<u8>, text: &[u8]) -> usize {
    let at = bytes.len();
    bytes.extend(text);
    bytes.push(0);
    at
}

/// Each function has 8 bytes of code. The places of an import or of a text are
/// the bytes from byte 4 of the code of function 0 on: at most 4.
pub fn build(name: &str, script: &Invented) -> Built {
    let mut bytes = vec![0; 64];
    bytes[..8].copy_from_slice(&MAGIC);
    push_text(&mut bytes, name.as_bytes());
    let mut text = |text: &[u8]| push_text(&mut bytes, text);
    let includes: Vec<_> = script.includes.iter().map(|i| text(i.as_bytes())).collect();
    let functions: Vec<_> = script
        .functions
        .iter()
        .map(|f| text(f.0.as_bytes()))
        .collect();
    let imports: Vec<_> = script
        .imports
        .iter()
        .map(|i| (text(i.0.as_bytes()), text(i.1.as_bytes())))
        .collect();
    let texts: Vec<_> = script.texts.iter().map(|t| text(t.0)).collect();

    let include_table = bytes.len();
    for &at in &includes {
        push_u32(&mut bytes, at);
    }
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    let code = bytes.len();
    let code_size = 8 * functions.len().max(1);
    bytes.resize(code + code_size, 0);
    let place = code + 4;

    let function_table = bytes.len();
    for (n, (&at, function)) in functions.iter().zip(script.functions).enumerate() {
        push_u32(&mut bytes, 0);
        push_u32(&mut bytes, code + 8 * n);
        push_u16(&mut bytes, at);
        bytes.extend([function.1, 0]);
    }
    let import_table = bytes.len();
    for (&(function, owner), import) in imports.iter().zip(script.imports) {
        push_u16(&mut bytes, function);
        push_u16(&mut bytes, owner);
        push_u16(&mut bytes, import.2);
        bytes.extend([0, 1]);
        for n in 0..import.2 {
            push_u32(&mut bytes, place + n);
        }
    }
    let text_table = bytes.len();
    for (&at, text) in texts.iter().zip(script.texts) {
        push_u16(&mut bytes, at);
        bytes.extend([u8::try_from(text.1).unwrap(), 0]);
        for n in 0..text.1 {
            push_u32(&mut bytes, place + n);
        }
    }

    let size = bytes.len();
    for (at, value) in [
        (12, include_table),
        (16, size),
        (20, code),
        (24, text_table),
        (28, function_table),
        (32, import_table),
        (36, size),
        (40, size),
        (44, code_size),
    ] {
        put_u32(&mut bytes, at, value);
    }
    put_u16(&mut bytes, 48, 64);
    put_u16(&mut bytes, 50, texts.len());
    put_u16(&mut bytes, 52, functions.len());
    put_u16(&mut bytes, 54, imports.len());
    bytes[60] = u8::try_from(includes.len()).unwrap();

    Built {
        bytes,
        code,
        include_table,
        function_table,
        import_table,
        text_table,
    }
}

pub const MAIN: &str = "maps/mp/invented_main.gsc";

pub fn sample() -> Invented {
    Invented {
        includes: &["maps/mp/invented_include"],
        functions: &[("first", 0), ("second", 2)],
        imports: &[
            ("elsewhere", "maps/mp/invented_other", 1),
            ("builtin", "", 1),
        ],
        // A text used by the code may hold control characters.
        texts: &[(b"label", 1), (b"\x1b\x07", 1)],
    }
}

pub fn script_file(folder: &Path, name: &str) -> PathBuf {
    folder.join("scripts").join(name)
}

pub fn write(folder: &Path, name: &str, bytes: &[u8]) {
    let file = script_file(folder, name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, bytes).unwrap();
}

/// Makes `count` entries of `size` bytes use the name or text of the first one.
/// Its offset is at `field` in the first entry.
pub fn point_all_at_the_first(bytes: &mut [u8], field: usize, size: usize, count: usize) {
    for n in 1..count {
        bytes.copy_within(field..field + 2, field + size * n);
    }
}
