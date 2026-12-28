//! What is refused, and that no error shows the content of a script.

use std::fs;
use std::path::Path;

use gamefiles::{Error, Script, read_script, read_scripts};

use crate::builder::*;
use crate::common;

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
