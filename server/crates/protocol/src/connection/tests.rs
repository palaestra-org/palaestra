use proptest::prelude::*;

use super::*;

/// Every message a client sends, with its bytes written by hand and
/// invented values.
fn client_examples() -> Vec<(&'static [u8], ClientMessage<'static>)> {
    vec![
        (b"\xff\xff\xff\xffconnectReq", ClientMessage::ConnectReq),
        (
            b"\xff\xff\xff\xffconnectGTSReq",
            ClientMessage::ConnectGtsReq,
        ),
        (b"\xff\xff\xff\xffmoddl_list", ClientMessage::ModListReq),
        (
            b"\xff\xff\xff\xffgetchallenge abcde dGlja2V0 1234",
            ClientMessage::GetChallenge {
                unknown1: Private(b"abcde"),
                ticket: Private(b"dGlja2V0"),
                unknown2: Private(b"1234"),
            },
        ),
        (
            b"\xff\xff\xff\xffconnect \"\\password\\sesame\\name\\tester\\invited\\\"",
            ClientMessage::Connect(KeyValues(vec![
                (b"password", b"sesame"),
                (b"name", b"tester"),
                (b"invited", b""),
            ])),
        ),
        (
            // qport 1234, piece 2 of 6.
            b"\xff\xff\xff\xffstats\x00\x34\x12\x02\x06abc",
            ClientMessage::Stats(StatsPiece {
                qport: 0x1234,
                number: 2,
                count: 6,
                data: Private(b"abc"),
            }),
        ),
    ]
}

/// The same for a server.
fn server_examples() -> Vec<(&'static [u8], ServerMessage<'static>)> {
    vec![
        (
            b"\xff\xff\xff\xffconnectRes \"mp_example\" \"ex\" 5 6 7 8",
            ServerMessage::ConnectRes {
                map: "mp_example",
                game_mode: "ex",
                unknown: [5, 6, 7, 8],
            },
        ),
        (
            b"\xff\xff\xff\xffconnectGTSRes\x0a\x11\x22",
            ServerMessage::ConnectGtsRes {
                unknown: Private(b"\x0a\x11\x22"),
            },
        ),
        (
            // A content that starts like the end of a name.
            b"\xff\xff\xff\xffconnectGTSResab_",
            ServerMessage::ConnectGtsRes {
                unknown: Private(b"ab_"),
            },
        ),
        (
            b"\xff\xff\xff\xffmoddl_list_r \"\" \"\" 0 0",
            ServerMessage::ModListRes,
        ),
        (
            b"\xff\xff\xff\xffchallengeResponse 424242\n",
            ServerMessage::ChallengeResponse { challenge: 424_242 },
        ),
        (
            b"\xff\xff\xff\xffconnectResponse \"\"",
            ServerMessage::ConnectResponse,
        ),
        (
            b"\xff\xff\xff\xffstatresponse 62",
            ServerMessage::StatResponse { missing: 62 },
        ),
    ]
}

#[test]
fn each_client_message_is_read() {
    for (bytes, message) in client_examples() {
        // Act
        let read = ClientMessage::read(bytes);

        // Assert
        assert_eq!(read, Ok(message));
    }
}

#[test]
fn each_client_message_is_written() {
    for (bytes, message) in client_examples() {
        // Act
        let written = message.to_bytes();

        // Assert
        assert_eq!(written, bytes);
    }
}

#[test]
fn each_server_message_is_read() {
    for (bytes, message) in server_examples() {
        // Act
        let read = ServerMessage::read(bytes);

        // Assert
        assert_eq!(read, Ok(message));
    }
}

#[test]
fn each_server_message_is_written() {
    for (bytes, message) in server_examples() {
        // Act
        let written = message.to_bytes();

        // Assert
        assert_eq!(written, bytes);
    }
}

#[test]
fn a_content_that_does_not_fit_its_name_is_refused() {
    let cases: [(&[u8], &str); 7] = [
        (b"connectReq x", "connectReq"),
        (b"getchallenge abcde dGlja2V0", "getchallenge"),
        (b"connect \"\\name\"", "connect"),
        (b"connect \"name\\tester\"", "connect"),
        (b"connect \\name\\tester", "connect"),
        (b"connect \"\\name\\tester", "connect"),
        (b"stats\x01\x34\x12\x02\x06", "stats"),
    ];
    for (content, name) in cases {
        // Arrange
        let datagram = [&PREFIX[..], content].concat();

        // Act
        let result = ClientMessage::read(&datagram);

        // Assert
        assert_eq!(
            result,
            Err(ConnectionError::Malformed(name)),
            "{}",
            content.escape_ascii()
        );
    }
}

#[test]
fn a_server_content_that_does_not_fit_its_name_is_refused() {
    let cases: [(&[u8], &str); 5] = [
        (b"connectRes \"a\" \"b\" 1 2 3 4 5", "connectRes"),
        (b"moddl_list_r \"x\" \"\" 0 0", "moddl_list_r"),
        (b"connectResponse \"x\"", "connectResponse"),
        (b"challengeResponse 424242", "challengeResponse"),
        (b"statresponse all", "statresponse"),
    ];
    for (content, name) in cases {
        // Arrange
        let datagram = [&PREFIX[..], content].concat();

        // Act
        let result = ServerMessage::read(&datagram);

        // Assert
        assert_eq!(
            result,
            Err(ConnectionError::Malformed(name)),
            "{}",
            content.escape_ascii()
        );
    }
}

#[test]
fn a_datagram_without_the_prefix_is_refused() {
    // Act
    let result = ClientMessage::read(b"connectReq");

    // Assert
    assert_eq!(result, Err(ConnectionError::NoPrefix));
}

#[test]
fn a_message_of_the_server_sent_by_a_client_is_refused() {
    // Act
    let result = ClientMessage::read(b"\xff\xff\xff\xffconnectResponse \"\"");

    // Assert
    assert_eq!(result, Err(ConnectionError::UnknownName));
}

#[test]
fn a_list_longer_than_the_limit_is_refused() {
    // Arrange
    let list = "\\k\\v".repeat(MAX_PAIRS + 1);
    let datagram = [&PREFIX[..], format!("connect \"{list}\"").as_bytes()].concat();

    // Act
    let result = ClientMessage::read(&datagram);

    // Assert
    assert_eq!(result, Err(ConnectionError::Malformed("connect")));
}

#[test]
fn a_list_of_25_pairs_is_read_whole() {
    // Arrange
    let datagram = b"\xff\xff\xff\xffconnect \"\
        \\a\\1\\b\\2\\c\\3\\d\\4\\e\\5\\f\\6\\g\\7\\h\\8\\i\\9\
        \\j\\10\\k\\11\\l\\12\\m\\13\\n\\14\\o\\15\\p\\16\\q\\17\
        \\r\\18\\s\\19\\t\\20\\u\\21\\v\\22\\w\\23\\x\\24\\y\\25\"";
    let pairs: [(&[u8], &[u8]); 25] = [
        (b"a", b"1"),
        (b"b", b"2"),
        (b"c", b"3"),
        (b"d", b"4"),
        (b"e", b"5"),
        (b"f", b"6"),
        (b"g", b"7"),
        (b"h", b"8"),
        (b"i", b"9"),
        (b"j", b"10"),
        (b"k", b"11"),
        (b"l", b"12"),
        (b"m", b"13"),
        (b"n", b"14"),
        (b"o", b"15"),
        (b"p", b"16"),
        (b"q", b"17"),
        (b"r", b"18"),
        (b"s", b"19"),
        (b"t", b"20"),
        (b"u", b"21"),
        (b"v", b"22"),
        (b"w", b"23"),
        (b"x", b"24"),
        (b"y", b"25"),
    ];

    // Act
    let read = ClientMessage::read(datagram);

    // Assert
    let list = KeyValues(pairs.to_vec());
    assert_eq!(read, Ok(ClientMessage::Connect(list)));
}

#[test]
fn a_repeated_key_gives_its_first_value() {
    // Arrange
    let list = KeyValues(vec![(b"name", b"first"), (b"name", b"second")]);

    // Act
    let value = list.get("name");

    // Assert
    assert_eq!(value, Some(Private(b"first")));
}

#[test]
fn a_missing_key_gives_no_value() {
    // Arrange
    let list = KeyValues(vec![(b"name", b"tester")]);

    // Act
    let value = list.get("password");

    // Assert
    assert_eq!(value, None);
}

#[test]
fn printing_a_message_shows_no_private_value() {
    // Arrange
    let private = [
        "abcde",
        "dGlja2V0",
        "1234",
        "sesame",
        "tester",
        "abc",
        "\x0a\x11\x22",
        "ab_",
    ];
    let client = client_examples().into_iter();
    let server = server_examples().into_iter();

    // Act
    let printed: Vec<String> = client
        .map(|(_, message)| format!("{message:?}"))
        .chain(server.map(|(_, message)| format!("{message:?}")))
        .collect();

    // Assert
    for printed in printed {
        for value in private {
            // As text, and as the list of bytes that `Debug` would print.
            let bytes = format!("{:?}", value.as_bytes());
            let bytes = bytes.trim_matches(['[', ']']);
            assert!(!printed.contains(value), "{printed}");
            assert!(!printed.contains(bytes), "{printed}");
        }
    }
}

/// Names of both directions, so that generated cases reach every reader.
const NAMES: [&str; 12] = [
    "connectReq",
    "connectRes",
    "connectGTSReq",
    "connectGTSRes",
    "moddl_list",
    "moddl_list_r",
    "getchallenge",
    "challengeResponse",
    "connect",
    "connectResponse",
    "stats",
    "statresponse",
];

/// A known name, then bytes that are often the separators of a content.
fn datagrams() -> impl Strategy<Value = Vec<u8>> {
    let byte = prop_oneof![
        any::<u8>(),
        prop::sample::select(b" \"\\\n\x000123456789".to_vec()),
    ];
    (
        prop::sample::select(NAMES.to_vec()),
        prop::collection::vec(byte, 0..300),
    )
        .prop_map(|(name, content)| [&PREFIX[..], name.as_bytes(), &content].concat())
}

/// A value without the characters that separate values.
fn word(length: std::ops::Range<usize>) -> impl Strategy<Value = Vec<u8>> {
    let byte = any::<u8>().prop_filter("a separator", |byte| !b" \\\"".contains(byte));
    prop::collection::vec(byte, length)
}

proptest! {
    #[test]
    fn any_client_message_survives_being_written_and_read(
        words in [word(1..20), word(1..20), word(1..20)],
        pairs in prop::collection::vec((word(0..20), word(0..20)), 1..=MAX_PAIRS),
        qport in any::<u16>(),
        (number, count) in any::<(u8, u8)>(),
        data in prop::collection::vec(any::<u8>(), 0..1_300),
    ) {
        // Arrange
        let [unknown1, ticket, unknown2] = &words;
        let list = pairs.iter().map(|(key, value)| (&key[..], &value[..]));
        for message in [
            ClientMessage::GetChallenge {
                unknown1: Private(unknown1),
                ticket: Private(ticket),
                unknown2: Private(unknown2),
            },
            ClientMessage::Connect(KeyValues(list.collect())),
            ClientMessage::Stats(StatsPiece {
                qport,
                number,
                count,
                data: Private(&data),
            }),
        ] {
            // Act
            let written = message.to_bytes();
            let read = ClientMessage::read(&written);

            // Assert
            prop_assert_eq!(read, Ok(message));
        }
    }

    #[test]
    fn any_server_message_survives_being_written_and_read(
        content in prop::collection::vec(any::<u8>(), 0..300),
        map in "[a-z_0-9]{0,20}",
        game_mode in "[a-z]{0,8}",
        unknown in any::<[u32; 4]>(),
        challenge in any::<i32>(),
        missing in any::<u64>(),
    ) {
        // Arrange
        for message in [
            ServerMessage::ConnectRes {
                map: &map,
                game_mode: &game_mode,
                unknown,
            },
            ServerMessage::ConnectGtsRes {
                unknown: Private(&content),
            },
            ServerMessage::ChallengeResponse { challenge },
            ServerMessage::StatResponse { missing },
        ] {
            // Act
            let written = message.to_bytes();
            let read = ServerMessage::read(&written);

            // Assert
            prop_assert_eq!(read, Ok(message));
        }
    }

    // E01-REQ-08
    #[test]
    fn a_known_name_with_any_content_never_panics(datagram in datagrams()) {
        // Act
        let _ = ClientMessage::read(&datagram);
        let _ = ServerMessage::read(&datagram);
    }

    #[test]
    fn random_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 0..2_000)) {
        // Act
        let _ = ClientMessage::read(&bytes);
        let _ = ServerMessage::read(&bytes);
    }

    #[test]
    fn a_truncated_message_never_panics(length in 0..100_usize) {
        // Act
        for (bytes, _) in client_examples() {
            let _ = ClientMessage::read(&bytes[..length.min(bytes.len())]);
        }
        for (bytes, _) in server_examples() {
            let _ = ServerMessage::read(&bytes[..length.min(bytes.len())]);
        }
    }
}
