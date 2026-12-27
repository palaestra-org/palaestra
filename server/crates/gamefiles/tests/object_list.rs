//! Object list of a map. Every file is invented and written here.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gamefiles::{Error, MapObject, read_map_objects};

const SAMPLE: &str = r#"{
"classname" "worldspawn"
}
{
"classname" "mp_dm_spawn"
"origin" "16 128 -48"
"angles" "0 90 0"
}
{
"classname" "invented_object"
"Label!#2" ""
}"#;

/// An empty converted folder of its own for one test.
fn empty_folder(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("maps/mp_test")).unwrap();
    folder
}

fn object_list(folder: &Path) -> PathBuf {
    folder.join("maps/mp_test/map.ents")
}

/// Writes `content` as the object list and reads it back.
fn read(folder: &Path, content: &[u8]) -> Result<Vec<MapObject>, Error> {
    fs::write(object_list(folder), content).unwrap();
    read_map_objects(folder, "mp_test")
}

#[test]
fn every_object_is_returned_in_file_order_with_its_keys_and_values() {
    let folder = empty_folder("in_file_order");

    let objects = read(&folder, SAMPLE.as_bytes()).unwrap();

    assert_eq!(objects.len(), 3);
    assert_eq!(objects[0].get("classname"), Some("worldspawn"));
    assert_eq!(objects[0].get("origin"), None);
    assert_eq!(objects[1].get("classname"), Some("mp_dm_spawn"));
    assert_eq!(objects[1].get("origin"), Some("16 128 -48"));
    assert_eq!(objects[1].get("angles"), Some("0 90 0"));
    assert_eq!(objects[2].get("classname"), Some("invented_object"));
    assert_eq!(objects[2].get("Label!#2"), Some(""));
}

#[test]
fn one_line_end_after_the_last_object_is_accepted() {
    let folder = empty_folder("final_line_end");

    let objects = read(&folder, format!("{SAMPLE}\n").as_bytes()).unwrap();

    assert_eq!(objects.len(), 3);
}

#[test]
fn a_map_name_that_could_leave_the_folder_is_refused() {
    let folder = empty_folder("map_name");
    fs::write(object_list(&folder), SAMPLE).unwrap();
    let names = [
        "",
        ".",
        "..",
        "mp_test/../mp_test",
        "/mp_test",
        "maps\\mp_test",
        "MP_TEST",
        "mp test",
    ];

    for name in names {
        let error = read_map_objects(&folder, name).expect_err(name);

        assert!(
            matches!(&error, Error::MapName { map } if map == name),
            "{name:?}: {error:?}"
        );
    }
}

#[test]
fn a_missing_file_is_an_error_that_names_it() {
    let folder = empty_folder("missing_file");

    let error = read_map_objects(&folder, "mp_test").unwrap_err();

    assert!(matches!(
        &error,
        Error::Unreadable { file, source }
            if *file == object_list(&folder) && source.kind() == ErrorKind::NotFound
    ));
    assert!(error.to_string().contains("maps/mp_test/map.ents"));
}

#[test]
fn a_file_that_is_not_text_is_an_error_that_names_it() {
    let folder = empty_folder("not_text");

    let error = read(&folder, b"{\n\"classname\" \"\xff\"\n}\n").unwrap_err();

    assert!(matches!(
        &error,
        Error::Unreadable { file, .. } if *file == object_list(&folder)
    ));
}

/// A cut exactly after an object cannot be detected: the format has neither a
/// count nor an end mark. Every other cut must give an error.
#[test]
fn a_file_cut_anywhere_but_between_two_objects_is_an_error() {
    let folder = empty_folder("cut_file");

    for length in 0..SAMPLE.len() {
        let cut = &SAMPLE[..length];
        let between_objects = cut.ends_with('}') || cut.ends_with("}\n");

        let result = read(&folder, cut.as_bytes());

        assert_eq!(result.is_ok(), between_objects, "cut after {length} bytes");
    }
}

#[test]
fn a_line_that_breaks_the_format_is_an_error_that_gives_its_number() {
    let folder = empty_folder("broken_format");
    let cases: [(&str, &str, usize); 11] = [
        ("no object", "", 1),
        ("text between objects", "{\n}\ntext\n", 3),
        ("object inside an object", "{\n{\n}\n}\n", 2),
        ("end without a start", "}\n", 1),
        ("value without quotes", "{\n\"key\" value\n}\n", 2),
        ("two spaces", "{\n\"key\"  \"value\"\n}\n", 2),
        ("quote inside a value", "{\n\"key\" \"va\"lue\"\n}\n", 2),
        ("object not closed", "{\n\"key\" \"value\"\n", 2),
        ("key twice", "{\n\"key\" \"1\"\n\"key\" \"2\"\n}\n", 3),
        ("Windows line ends", "{\r\n}\r\n", 1),
        ("two line ends at the end", "{\n}\n\n", 3),
    ];

    for (case, content, expected_line) in cases {
        let error = read(&folder, content.as_bytes()).expect_err(case);

        assert!(
            matches!(
                &error,
                Error::Invalid { file, line, .. }
                    if *file == object_list(&folder) && *line == expected_line
            ),
            "{case}: {error:?}"
        );
        assert!(
            error.to_string().contains("maps/mp_test/map.ents"),
            "{case}"
        );
    }
}

#[test]
fn an_error_never_shows_the_content_of_the_file() {
    let folder = empty_folder("no_content_in_errors");
    let cases = [
        "{\nMARKER\n}\n",
        "{\n\"MARKER\" \"1\"\n\"MARKER\" \"2\"\n}\n",
        "{\n\"key\" \"MARKER\"\n",
    ];

    for content in cases {
        let error = read(&folder, content.as_bytes()).unwrap_err();

        let shown = format!("{error} {error:?}");
        assert!(!shown.contains("MARKER"), "{shown}");
    }
}

#[test]
fn damaged_data_never_crashes_the_reader() {
    // Pieces of the format reach further than plain random bytes.
    const PIECES: [&str; 8] = ["{", "}", "\n", "\"", " ", "\" \"", "a", "é"];
    let folder = empty_folder("damaged_data");
    // A fixed seed, so that a failure happens again.
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut random = move |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };

    for _ in 0..1000 {
        let length = random(200);
        let bytes: Vec<u8> = (0..length).map(|_| random(256) as u8).collect();
        let _ = read(&folder, &bytes);

        let pieces: String = (0..length).map(|_| PIECES[random(PIECES.len())]).collect();
        let _ = read(&folder, pieces.as_bytes());

        let mut damaged = SAMPLE.as_bytes().to_vec();
        let position = random(damaged.len());
        damaged[position] = random(256) as u8;
        let _ = read(&folder, &damaged);
    }
}

#[test]
fn reading_leaves_the_folder_as_it_was() {
    let folder = empty_folder("nothing_written");
    let names = |path: &Path| -> Vec<_> {
        fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect()
    };

    read(&folder, SAMPLE.as_bytes()).unwrap();
    read_map_objects(&folder, "mp_absent").unwrap_err();

    assert_eq!(names(&folder), ["maps"]);
    assert_eq!(names(&folder.join("maps")), ["mp_test"]);
    assert_eq!(names(&folder.join("maps/mp_test")), ["map.ents"]);
    assert_eq!(fs::read_to_string(object_list(&folder)).unwrap(), SAMPLE);
}
