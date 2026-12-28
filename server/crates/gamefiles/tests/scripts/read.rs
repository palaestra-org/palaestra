//! What a good script, and a set of scripts, give.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use gamefiles::{Function, Import, TextReference, read_script, read_scripts};

use crate::builder::*;
use crate::common;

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
