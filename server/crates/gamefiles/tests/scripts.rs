//! Compiled scripts. Every script is invented and built here, after the format
//! of `contracts/game-files/`.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use gamefiles::{Error, Function, Import, Script, TextReference, read_script, read_scripts};

/// An invented script, turned into bytes by `build`.
#[derive(Default)]
struct Invented {
    includes: &'static [&'static str],
    /// Name and number of parameters.
    functions: &'static [(&'static str, u8)],
    /// Function, the script that has it (empty when none does) and the number
    /// of places that use it.
    imports: &'static [(&'static str, &'static str, usize)],
    /// Text and number of places that use it.
    texts: &'static [(&'static [u8], usize)],
}

/// Where the parts of a built script are, to damage one of them.
struct Built {
    bytes: Vec<u8>,
    code: usize,
    include_table: usize,
    function_table: usize,
    import_table: usize,
    text_table: usize,
}

const MAGIC: [u8; 8] = [0x80, b'G', b'S', b'C', 0x0d, 0x0a, 0x00, 0x06];

fn put_u16(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 2].copy_from_slice(&u16::try_from(value).unwrap().to_le_bytes());
}

fn put_u32(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 4].copy_from_slice(&u32::try_from(value).unwrap().to_le_bytes());
}

fn push_u16(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend(u16::try_from(value).unwrap().to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend(u32::try_from(value).unwrap().to_le_bytes());
}

fn push_text(bytes: &mut Vec<u8>, text: &[u8]) -> usize {
    let at = bytes.len();
    bytes.extend(text);
    bytes.push(0);
    at
}

/// Each function has 8 bytes of code. The places of an import or of a text are
/// the bytes from byte 4 of the code of function 0 on: at most 4.
fn build(name: &str, script: &Invented) -> Built {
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

const MAIN: &str = "maps/mp/invented_main.gsc";

fn sample() -> Invented {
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

fn script_file(folder: &Path, name: &str) -> PathBuf {
    folder.join("scripts").join(name)
}

fn write(folder: &Path, name: &str, bytes: &[u8]) {
    let file = script_file(folder, name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, bytes).unwrap();
}

/// Every file and folder under `folder`, with the content of each file.
fn contents(folder: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(contents(&path));
            found.insert(path, None);
        } else {
            let content = fs::read(&path).unwrap();
            found.insert(path, Some(content));
        }
    }
    found
}

/// Reading the main script gave an error about its content that names it.
/// Returns the problem that the error states.
fn assert_invalid(folder: &Path, result: Result<Script, Error>, case: &str) -> &'static str {
    let error = result.expect_err(case);
    assert!(error.to_string().contains("invented_main.gsc"), "{case}");
    match error {
        Error::Invalid {
            file,
            line: None,
            problem,
        } if file == script_file(folder, MAIN) => problem,
        error => panic!("{case}: {error:?}"),
    }
}

#[test]
fn a_script_gives_its_includes_functions_imports_and_text_references() {
    // Arrange
    let folder = common::empty_folder("script_parts");
    let built = build(MAIN, &sample());
    write(&folder, MAIN, &built.bytes);

    // Act
    let result = read_script(&folder, MAIN);

    // Assert
    let script = result.unwrap();
    let code = built.code;
    assert_eq!(script.includes, ["maps/mp/invented_include"]);
    assert_eq!(
        script.functions,
        [
            Function {
                name: "first".to_owned(),
                code_offset: code,
                parameters: 0
            },
            Function {
                name: "second".to_owned(),
                code_offset: code + 8,
                parameters: 2
            },
        ]
    );
    assert_eq!(
        script.imports,
        [
            Import {
                function: "elsewhere".to_owned(),
                script: Some("maps/mp/invented_other".to_owned()),
                places: vec![code + 4],
            },
            Import {
                function: "builtin".to_owned(),
                script: None,
                places: vec![code + 4],
            },
        ]
    );
    assert_eq!(
        script.text_references,
        [
            TextReference {
                text: b"label".to_vec(),
                places: vec![code + 4],
            },
            TextReference {
                text: b"\x1b\x07".to_vec(),
                places: vec![code + 4],
            },
        ]
    );
}

#[test]
fn imports_and_texts_with_several_places_or_none_are_all_read() {
    // Arrange
    let folder = common::empty_folder("script_places");
    let script = Invented {
        imports: &[
            ("none", "", 0),
            ("two", "", 2),
            ("three", "", 3),
            ("last", "", 1),
        ],
        texts: &[(b"none", 0), (b"two", 2), (b"three", 3), (b"last", 1)],
        ..Invented::default()
    };
    let built = build(MAIN, &script);
    write(&folder, MAIN, &built.bytes);

    // Act
    let result = read_script(&folder, MAIN);

    // Assert
    let script = result.unwrap();
    let at = built.code + 4;
    let places = [vec![], vec![at, at + 1], vec![at, at + 1, at + 2], vec![at]];
    let imports = script.imports.iter().map(|i| (&*i.function, &i.places));
    let texts = script.text_references.iter().map(|t| (&*t.text, &t.places));
    assert!(imports.eq(["none", "two", "three", "last"].into_iter().zip(&places)));
    let names: [&[u8]; 4] = [b"none", b"two", b"three", b"last"];
    assert!(texts.eq(names.into_iter().zip(&places)));
}

#[test]
fn a_text_that_is_not_utf8_is_returned_as_it_is() {
    // Arrange
    let folder = common::empty_folder("script_text_bytes");
    let script = Invented {
        texts: &[(b"a\xffb", 1)],
        ..Invented::default()
    };
    write(&folder, MAIN, &build(MAIN, &script).bytes);

    // Act
    let result = read_script(&folder, MAIN);

    // Assert
    assert_eq!(result.unwrap().text_references[0].text, b"a\xffb");
}

#[test]
fn every_include_is_read_in_order_and_followed() {
    // Arrange
    let folder = common::empty_folder("script_includes");
    let main = Invented {
        includes: &["maps/mp/invented_second", "maps/mp/invented_first"],
        ..Invented::default()
    };
    write(&folder, MAIN, &build(MAIN, &main).bytes);
    for name in ["maps/mp/invented_first.gsc", "maps/mp/invented_second.gsc"] {
        write(&folder, name, &build(name, &Invented::default()).bytes);
    }

    // Act
    let result = read_scripts(&folder, &[MAIN]);

    // Assert
    let read = result.unwrap();
    assert_eq!(
        read.get(MAIN).unwrap().includes,
        ["maps/mp/invented_second", "maps/mp/invented_first"]
    );
    assert_eq!(read.script_count(), 3);
    assert_eq!(read.missing().count(), 0);
}

#[test]
fn includes_and_imports_are_followed_from_the_first_scripts() {
    // Arrange
    let folder = common::empty_folder("script_follow");
    let scripts = [
        (MAIN, sample()),
        (
            "maps/mp/invented_include.gsc",
            Invented {
                functions: &[("included", 0)],
                // Back to the first script: each one is read once.
                imports: &[("first", "maps/mp/invented_main", 1)],
                ..Invented::default()
            },
        ),
        (
            "maps/mp/invented_other.gsc",
            Invented {
                functions: &[("elsewhere", 0)],
                ..Invented::default()
            },
        ),
        (
            "maps/mp/invented_map.gsc",
            Invented {
                includes: &["maps/mp/invented_include"],
                functions: &[("main", 0)],
                ..Invented::default()
            },
        ),
        (
            "maps/mp/invented_unused.gsc",
            Invented {
                functions: &[("unused", 0)],
                ..Invented::default()
            },
        ),
    ];
    for (name, script) in &scripts {
        write(&folder, name, &build(name, script).bytes);
    }

    // Act
    let result = read_scripts(&folder, &[MAIN, "maps/mp/invented_map.gsc"]);

    // Assert
    let read = result.unwrap();
    assert_eq!(read.script_count(), 4);
    assert_eq!(read.function_count(), 5);
    assert_eq!(read.missing().count(), 0);
    assert!(read.get("maps/mp/invented_other.gsc").is_some());
    assert!(read.get("maps/mp/invented_unused.gsc").is_none());
}

#[test]
fn each_missing_script_is_reported_by_its_name() {
    // Arrange
    let folder = common::empty_folder("script_missing");
    write(&folder, MAIN, &build(MAIN, &sample()).bytes);

    // Act
    let result = read_scripts(&folder, &[MAIN, "maps/mp/invented_map.gsc"]);

    // Assert
    let read = result.unwrap();

    assert_eq!(read.script_count(), 1);
    assert_eq!(
        read.missing().collect::<Vec<_>>(),
        [
            "maps/mp/invented_include.gsc",
            "maps/mp/invented_map.gsc",
            "maps/mp/invented_other.gsc",
        ]
    );
}

#[test]
fn a_script_that_cannot_be_read_is_an_error_and_not_a_missing_one() {
    // Arrange
    let folder = common::empty_folder("script_unreadable");
    // A folder in the place of the script is there, and cannot be read.
    fs::create_dir_all(script_file(&folder, MAIN)).unwrap();

    // Act
    let result = read_scripts(&folder, &[MAIN]);

    // Assert
    let error = result.expect_err("a folder in the place of a script");
    assert!(
        matches!(&error, Error::Unreadable { file, .. } if *file == script_file(&folder, MAIN)),
        "{error:?}"
    );
}

#[test]
fn reading_scripts_leaves_the_folder_as_it_was() {
    // Arrange
    let folder = common::empty_folder("script_nothing_written");
    // The scripts it includes and calls have no file.
    write(&folder, MAIN, &build(MAIN, &sample()).bytes);
    let before = contents(&folder);

    // Act
    let result = read_scripts(&folder, &[MAIN]);

    // Assert
    result.unwrap();
    assert_eq!(contents(&folder), before);
}

#[test]
fn a_failed_read_of_scripts_leaves_the_folder_as_it_was() {
    // Arrange
    let folder = common::empty_folder("script_nothing_written_on_failure");
    write(&folder, MAIN, b"not a script");
    let before = contents(&folder);

    // Act
    let result = read_scripts(&folder, &[MAIN]);

    // Assert
    result.unwrap_err();
    assert_eq!(contents(&folder), before);
}

#[test]
fn a_damaged_script_on_the_way_is_an_error_that_names_it() {
    // Arrange
    let folder = common::empty_folder("script_damaged_on_the_way");
    write(&folder, MAIN, &build(MAIN, &sample()).bytes);
    write(&folder, "maps/mp/invented_include.gsc", b"not a script");

    // Act
    let result = read_scripts(&folder, &[MAIN]);

    // Assert
    let error = result.unwrap_err();
    assert!(error.to_string().contains("invented_include.gsc"));
}

#[test]
fn a_script_cut_anywhere_is_an_error() {
    // Arrange
    let folder = common::empty_folder("script_cut");
    let bytes = build(MAIN, &sample()).bytes;

    for length in 0..bytes.len() {
        // Arrange
        write(&folder, MAIN, &bytes[..length]);

        // Act
        let result = read_script(&folder, MAIN);

        // Assert
        assert_invalid(&folder, result, &format!("cut after {length}"));
    }
}

/// With its two sizes right, a cut script is read past its header.
#[test]
fn a_script_cut_anywhere_with_sizes_that_follow_never_crashes_the_reader() {
    // Arrange
    let folder = common::empty_folder("script_cut_sizes");
    let bytes = build(MAIN, &sample()).bytes;

    // The second size ends at byte 44.
    for length in 44..bytes.len() {
        // Arrange
        let mut cut = bytes[..length].to_vec();
        put_u32(&mut cut, 36, length);
        put_u32(&mut cut, 40, length);
        write(&folder, MAIN, &cut);

        // Act
        let _ = read_script(&folder, MAIN);
    }
}

#[test]
fn a_script_that_breaks_the_format_is_an_error() {
    // Arrange
    let folder = common::empty_folder("script_broken");
    let built = build(MAIN, &sample());
    let end = built.bytes.len();
    let broken = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut bytes = built.bytes.clone();
        change(&mut bytes);
        bytes
    };
    // The offset of the text of the first include.
    let include_name = built.include_table;
    let function_name = usize::from(u16::from_le_bytes([
        built.bytes[built.function_table + 8],
        built.bytes[built.function_table + 9],
    ]));

    let version = "not a compiled script of the expected version";
    let size = "size differs from the one in the header";
    let past_end = "offset or count past the end of the file";
    let outside_code = "offset outside the code";
    let cases = [
        ("other magic", broken(&|b| b[7] = 7), version),
        ("bytes after the end", broken(&|b| b.push(0)), size),
        ("first size", broken(&|b| put_u32(b, 36, end + 1)), size),
        ("second size", broken(&|b| put_u32(b, 40, end + 1)), size),
        (
            "include table outside",
            broken(&|b| put_u32(b, 12, end)),
            past_end,
        ),
        (
            "text table outside",
            broken(&|b| put_u32(b, 24, end)),
            past_end,
        ),
        (
            "function table outside",
            broken(&|b| put_u32(b, 28, end)),
            past_end,
        ),
        (
            "import table outside",
            broken(&|b| put_u32(b, 32, end)),
            past_end,
        ),
        ("code outside", broken(&|b| put_u32(b, 44, end)), past_end),
        ("too many texts", broken(&|b| put_u16(b, 50, 3)), past_end),
        (
            "name outside",
            broken(&|b| put_u32(b, include_name, end + 1)),
            past_end,
        ),
        (
            "name without end",
            broken(&|b| {
                b.push(b'a');
                put_u32(b, 36, end + 1);
                put_u32(b, 40, end + 1);
                put_u32(b, include_name, end);
            }),
            "text without an end",
        ),
        (
            "name that is not utf-8",
            broken(&|b| b[function_name] = 0xff),
            "name that is not text",
        ),
        (
            "function outside the code",
            broken(&|b| put_u32(b, built.function_table + 4, 0)),
            outside_code,
        ),
        (
            "import used outside the code",
            broken(&|b| put_u32(b, built.import_table + 8, end)),
            outside_code,
        ),
        (
            "text used outside the code",
            broken(&|b| put_u32(b, built.text_table + 4, 0)),
            outside_code,
        ),
    ];

    for (case, bytes, expected) in cases {
        // Arrange
        write(&folder, MAIN, &bytes);

        // Act
        let result = read_script(&folder, MAIN);

        // Assert
        assert_eq!(assert_invalid(&folder, result, case), expected, "{case}");
    }
}

/// Names that must not become part of a path.
const BAD_SCRIPT_NAMES: [&str; 6] = [
    "../invented",
    "/invented",
    "maps//invented",
    "maps\\invented",
    "maps/./invented",
    "maps/invented.gsc",
];

#[test]
fn a_script_that_names_a_file_outside_the_folder_is_an_error() {
    // Arrange
    let folder = common::empty_folder("script_leaves_folder");

    for include in BAD_SCRIPT_NAMES.into_iter().chain([""]) {
        // Arrange
        let includes: &'static [&'static str] = Box::leak(Box::new([include]));
        let script = Invented {
            includes,
            ..Invented::default()
        };

        write(&folder, MAIN, &build(MAIN, &script).bytes);

        // Act
        let result = read_script(&folder, MAIN);

        // Assert
        assert_invalid(&folder, result, include);
    }
}

#[test]
fn a_script_that_imports_from_a_file_outside_the_folder_is_an_error() {
    // Arrange
    let folder = common::empty_folder("script_import_leaves_folder");

    // An empty name is not here: it means that no script is named.
    for owner in BAD_SCRIPT_NAMES {
        // Arrange
        let imports: &'static [(&str, &str, usize)] = Box::leak(Box::new([("called", owner, 1)]));
        let script = Invented {
            imports,
            ..Invented::default()
        };

        write(&folder, MAIN, &build(MAIN, &script).bytes);

        // Act
        let result = read_script(&folder, MAIN);

        // Assert
        assert_invalid(&folder, result, owner);
    }
}

#[test]
fn an_asked_name_that_could_leave_the_folder_is_refused() {
    // Arrange
    let folder = common::empty_folder("script_asked_name");
    write(&folder, MAIN, &build(MAIN, &sample()).bytes);

    for name in [
        "",
        ".gsc",
        "../invented.gsc",
        "/maps/mp/invented_main.gsc",
        "maps/mp/../mp/invented_main.gsc",
        "maps/mp/invented_main",
    ] {
        // Act
        let result = read_scripts(&folder, &[name]);

        // Assert
        let error = result.expect_err(name);
        assert!(
            matches!(&error, Error::ScriptName { name: refused } if refused == name),
            "{name:?}: {error:?}"
        );
    }
}

#[test]
fn an_error_never_shows_the_content_of_a_script() {
    // Arrange
    let folder = common::empty_folder("script_no_content_in_errors");
    let in_include = Invented {
        includes: &["MARKER"],
        texts: &[(b"MARKER", 1)],
        ..Invented::default()
    };
    let in_import = Invented {
        imports: &[("MARKER", "MARKER", 1)],
        ..Invented::default()
    };

    for script in [in_include, in_import] {
        // Arrange
        write(&folder, MAIN, &build(MAIN, &script).bytes);

        // Act
        let result = read_script(&folder, MAIN);

        // Assert
        let error = result.unwrap_err();
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains("MARKER"), "{shown}");
    }
}

#[test]
fn noise_in_place_of_a_script_never_crashes_the_reader() {
    // Arrange
    let folder = common::empty_folder("script_noise");
    let mut random = common::Random::new();

    for _ in 0..2000 {
        // Arrange
        let length = 64 + random.below(200);
        let mut noise: Vec<u8> = (0..length).map(|_| random.below(256) as u8).collect();
        // A valid start and sizes, and offsets and counts small enough for the
        // tables to be read.
        noise[..8].copy_from_slice(&MAGIC);
        for at in [12, 24, 28, 32] {
            put_u32(&mut noise, at, random.below(length));
        }
        let code = random.below(length);
        put_u32(&mut noise, 20, code);
        put_u32(&mut noise, 44, random.below(length - code + 1));
        for at in [36, 40] {
            put_u32(&mut noise, at, length);
        }
        for at in [50, 52, 54] {
            put_u16(&mut noise, at, random.below(4));
        }
        noise[60] = random.below(4) as u8;
        write(&folder, MAIN, &noise);

        // Act
        let _ = read_scripts(&folder, &[MAIN]);
    }
}

/// A few wrong bytes in a good script reach further than plain noise.
#[test]
fn a_good_script_with_wrong_bytes_never_crashes_the_reader() {
    // Arrange
    let folder = common::empty_folder("script_wrong_bytes");
    let bytes = build(MAIN, &sample()).bytes;
    let mut random = common::Random::new();

    for _ in 0..2000 {
        // Arrange
        let mut damaged = bytes.clone();
        for _ in 0..=random.below(4) {
            let position = random.below(damaged.len());
            damaged[position] = random.below(256) as u8;
        }
        write(&folder, MAIN, &damaged);

        // Act
        let _ = read_scripts(&folder, &[MAIN]);
    }
}

/// Long enough for a few copies of it to be larger than a script.
const LONG: &str = concat!(
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
);
const LONG_TEXT: &[u8] = LONG.as_bytes();

/// Makes `count` entries of `size` bytes use the name or text of the first one.
/// Its offset is at `field` in the first entry.
fn point_all_at_the_first(bytes: &mut [u8], field: usize, size: usize, count: usize) {
    for n in 1..count {
        bytes.copy_within(field..field + 2, field + size * n);
    }
}

#[test]
fn a_text_that_two_entries_share_is_read_for_both() {
    // Arrange
    let folder = common::empty_folder("script_shared_text");
    let script = Invented {
        texts: &[(b"label", 1), (b"", 1)],
        ..Invented::default()
    };
    let mut built = build(MAIN, &script);
    point_all_at_the_first(&mut built.bytes, built.text_table, 8, 2);
    write(&folder, MAIN, &built.bytes);

    // Act
    let result = read_script(&folder, MAIN);

    // Assert
    let texts = result.unwrap().text_references;
    assert_eq!(texts[0].text, b"label");
    assert_eq!(texts[1].text, b"label");
}

#[test]
fn texts_that_add_up_to_more_than_the_script_are_an_error() {
    // Arrange
    let folder = common::empty_folder("script_text_copies");
    let script = Invented {
        texts: &[
            (LONG_TEXT, 1),
            (b"", 1),
            (b"", 1),
            (b"", 1),
            (b"", 1),
            (b"", 1),
            (b"", 1),
            (b"", 1),
        ],
        ..Invented::default()
    };
    let mut built = build(MAIN, &script);
    point_all_at_the_first(&mut built.bytes, built.text_table, 8, 8);
    write(&folder, MAIN, &built.bytes);

    // Act
    let result = read_script(&folder, MAIN);

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(
            error,
            Error::Invalid {
                problem: "more text than the file holds",
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn names_that_add_up_to_more_than_the_script_are_an_error() {
    // Arrange
    let folder = common::empty_folder("script_name_copies");
    let script = Invented {
        functions: &[
            (LONG, 0),
            ("", 0),
            ("", 0),
            ("", 0),
            ("", 0),
            ("", 0),
            ("", 0),
            ("", 0),
        ],
        ..Invented::default()
    };
    let mut built = build(MAIN, &script);
    // The offset of the name is at 8 in the 12 bytes of a function.
    point_all_at_the_first(&mut built.bytes, built.function_table + 8, 12, 8);
    write(&folder, MAIN, &built.bytes);

    // Act
    let result = read_script(&folder, MAIN);

    // Assert
    let error = result.unwrap_err();
    assert!(
        matches!(
            error,
            Error::Invalid {
                problem: "more text than the file holds",
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn a_missing_scripts_folder_is_an_error_that_names_it() {
    // Arrange
    let folder = common::empty_folder("script_no_scripts_folder");

    // Act
    let result = read_scripts(&folder, &[MAIN]);

    // Assert
    let error = result.expect_err("no scripts folder");
    assert!(
        matches!(&error, Error::Unreadable { file, .. } if *file == folder.join("scripts")),
        "{error:?}"
    );
}
