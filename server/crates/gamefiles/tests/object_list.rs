//! Object list of a map. Every file is invented and written here.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gamefiles::{Error, read_map_objects};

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

/// Built part by part, so that it is displayed like the path in an error.
fn object_list(folder: &Path) -> PathBuf {
    folder.join("maps").join("mp_test").join("map.ents")
}

/// Whether the message of an error holds the path of the object list.
fn names_the_object_list(error: &Error, folder: &Path) -> bool {
    let path = object_list(folder).display().to_string();
    error.to_string().contains(&path)
}

fn write_object_list(folder: &Path, content: &[u8]) {
    fs::write(object_list(folder), content).unwrap();
}

/// Pseudo-random numbers below a limit, with a fixed seed so that a failure
/// happens again.
fn random_numbers() -> impl FnMut(usize) -> usize {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    move |below| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    }
}

/// The names of the entries of a folder.
fn names(path: &Path) -> Vec<OsString> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect()
}

/// The folder holds the sample list, unchanged, and nothing else.
fn assert_only_the_sample_is_there(folder: &Path) {
    assert_eq!(names(folder), ["maps"]);
    assert_eq!(names(&folder.join("maps")), ["mp_test"]);
    assert_eq!(names(&folder.join("maps/mp_test")), ["map.ents"]);
    assert_eq!(fs::read_to_string(object_list(folder)).unwrap(), SAMPLE);
}

#[test]
fn every_object_is_returned_in_file_order_with_its_keys_and_values() {
    // Arrange
    let folder = empty_folder("in_file_order");
    write_object_list(&folder, SAMPLE.as_bytes());

    // Act
    let result = read_map_objects(&folder, "mp_test");

    // Assert
    let objects = result.unwrap();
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
    // Arrange
    let folder = empty_folder("final_line_end");
    write_object_list(&folder, format!("{SAMPLE}\n").as_bytes());

    // Act
    let result = read_map_objects(&folder, "mp_test");

    // Assert
    assert_eq!(result.unwrap().len(), 3);
}

#[test]
fn a_map_name_that_could_leave_the_folder_is_refused() {
    // Arrange
    let folder = empty_folder("map_name");
    write_object_list(&folder, SAMPLE.as_bytes());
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
        // Act
        let result = read_map_objects(&folder, name);

        // Assert
        let error = result.expect_err(name);
        assert!(
            matches!(&error, Error::MapName { map } if map == name),
            "{name:?}: {error:?}"
        );
    }
}

#[test]
fn a_missing_file_is_an_error_that_names_it() {
    // Arrange
    let folder = empty_folder("missing_file");

    // Act
    let result = read_map_objects(&folder, "mp_test");

    // Assert
    let error = result.unwrap_err();
    assert!(matches!(
        &error,
        Error::Unreadable { file, source }
            if *file == object_list(&folder) && source.kind() == ErrorKind::NotFound
    ));
    assert!(names_the_object_list(&error, &folder));
}

#[test]
fn a_file_that_is_not_text_is_an_error_that_names_it() {
    // Arrange
    let folder = empty_folder("not_text");
    write_object_list(&folder, b"{\n\"classname\" \"\xff\"\n}\n");

    // Act
    let result = read_map_objects(&folder, "mp_test");

    // Assert
    let error = result.unwrap_err();
    assert!(matches!(
        &error,
        Error::Unreadable { file, .. } if *file == object_list(&folder)
    ));
}

/// A cut exactly after an object cannot be detected: the format has neither a
/// count nor an end mark. Every other cut must give an error.
#[test]
fn a_file_cut_anywhere_but_between_two_objects_is_an_error() {
    // Arrange
    let folder = empty_folder("cut_file");

    for length in 0..SAMPLE.len() {
        // Arrange
        let cut = &SAMPLE[..length];
        let between_objects = cut.ends_with('}') || cut.ends_with("}\n");
        write_object_list(&folder, cut.as_bytes());

        // Act
        let result = read_map_objects(&folder, "mp_test");

        // Assert
        assert_eq!(result.is_ok(), between_objects, "cut after {length} bytes");
    }
}

#[test]
fn a_line_that_breaks_the_format_is_an_error_that_gives_its_number() {
    // Arrange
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
        // Arrange
        write_object_list(&folder, content.as_bytes());

        // Act
        let result = read_map_objects(&folder, "mp_test");

        // Assert
        let error = result.expect_err(case);
        assert!(
            matches!(
                &error,
                Error::Invalid { file, line, .. }
                    if *file == object_list(&folder) && *line == expected_line
            ),
            "{case}: {error:?}"
        );
        assert!(names_the_object_list(&error, &folder), "{case}");
    }
}

#[test]
fn an_error_never_shows_the_content_of_the_file() {
    // Arrange
    let folder = empty_folder("no_content_in_errors");
    let cases = [
        "{\nMARKER\n}\n",
        "{\n\"MARKER\" \"1\"\n\"MARKER\" \"2\"\n}\n",
        "{\n\"key\" \"MARKER\"\n",
    ];

    for content in cases {
        // Arrange
        write_object_list(&folder, content.as_bytes());

        // Act
        let result = read_map_objects(&folder, "mp_test");

        // Assert
        let error = result.unwrap_err();
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains("MARKER"), "{shown}");
    }
}

#[test]
fn random_bytes_never_crash_the_reader() {
    // Arrange
    let folder = empty_folder("random_bytes");
    let mut random = random_numbers();

    for _ in 0..1000 {
        // Arrange
        let length = random(200);
        let bytes: Vec<u8> = (0..length).map(|_| random(256) as u8).collect();
        write_object_list(&folder, &bytes);

        // Act
        let _ = read_map_objects(&folder, "mp_test");
    }
}

/// Pieces of the format reach further than plain random bytes.
#[test]
fn pieces_of_the_format_in_any_order_never_crash_the_reader() {
    // Arrange
    const PIECES: [&str; 8] = ["{", "}", "\n", "\"", " ", "\" \"", "a", "é"];
    let folder = empty_folder("random_pieces");
    let mut random = random_numbers();

    for _ in 0..1000 {
        // Arrange
        let length = random(200);
        let pieces: String = (0..length).map(|_| PIECES[random(PIECES.len())]).collect();
        write_object_list(&folder, pieces.as_bytes());

        // Act
        let _ = read_map_objects(&folder, "mp_test");
    }
}

#[test]
fn a_good_list_with_a_wrong_byte_never_crashes_the_reader() {
    // Arrange
    let folder = empty_folder("wrong_byte");
    let mut random = random_numbers();

    for _ in 0..1000 {
        // Arrange
        let mut damaged = SAMPLE.as_bytes().to_vec();
        let position = random(damaged.len());
        damaged[position] = random(256) as u8;
        write_object_list(&folder, &damaged);

        // Act
        let _ = read_map_objects(&folder, "mp_test");
    }
}

#[test]
fn reading_a_list_leaves_the_folder_as_it_was() {
    // Arrange
    let folder = empty_folder("nothing_written");
    write_object_list(&folder, SAMPLE.as_bytes());

    // Act
    let result = read_map_objects(&folder, "mp_test");

    // Assert
    result.unwrap();
    assert_only_the_sample_is_there(&folder);
}

#[test]
fn a_failed_read_leaves_the_folder_as_it_was() {
    // Arrange
    let folder = empty_folder("nothing_written_on_failure");
    write_object_list(&folder, SAMPLE.as_bytes());

    // Act
    let result = read_map_objects(&folder, "mp_absent");

    // Assert
    result.unwrap_err();
    assert_only_the_sample_is_there(&folder);
}
