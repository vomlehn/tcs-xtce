//! Tests of reading documents in UTF-16, which XML 1.0 (section 4.3.3
//! and Appendix F) requires every reader to accept, as well as UTF-8:
//! with a byte order mark, without one when the XML declaration names
//! UTF-16BE or UTF-16LE, and refusing an encoding declaration that
//! disagrees with the bytes, an encoding other than these two, an odd
//! number of bytes and an unpaired surrogate.

mod demo;

use std::path::PathBuf;
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::compile::Compiler;
use tcsxtce_parse::digest::digest;
use tcsxtce_parse::dynxtce::Mission;
use tcsxtce_parse::xml::declared_bytes;
use tcsxtce_parse::{dump_mission, Document};

/// The XML declaration of the demo mission, which every document here
/// replaces.
const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";

/// Gives the demo mission with another XML declaration, padded with
/// spaces inside the declaration so that every version's text is the
/// same length, and every element is at the same offset in each.
///
/// # Arguments
///
/// * `encoding` - The name the declaration gives the encoding, or
///                `None` for a declaration without one.
///
/// # Returns
///
/// The document's text.
fn demo(encoding: Option<&str>) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/demo.xtce");
    let text = std::fs::read_to_string(path).unwrap();
    let decl = match encoding {
        Some(e) => format!("<?xml version=\"1.0\" encoding=\"{e}\""),
        None => "<?xml version=\"1.0\"".to_string(),
    };
    // As long as the longest, encoding="UTF-16LE", and its "?>".
    let width = "<?xml version=\"1.0\" encoding=\"UTF-16LE\"".len();
    let decl = format!("{decl:width$}?>");
    assert!(text.starts_with(DECLARATION));
    text.replacen(DECLARATION, &decl, 1)
}

/// Encodes text as UTF-16.
///
/// # Arguments
///
/// * `text` - The text.
/// * `big`  - Whether to encode it big endian, rather than little.
/// * `mark` - Whether to put a byte order mark first.
///
/// # Returns
///
/// The bytes.
fn utf16(text: &str, big: bool, mark: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let units = mark.then_some(0xFEFF).into_iter();
    for u in units.chain(text.encode_utf16()) {
        out.extend_from_slice(&if big {
            u.to_be_bytes()
        } else {
            u.to_le_bytes()
        });
    }
    out
}

/// Reads and compiles a mission from one document.
///
/// # Arguments
///
/// * `bytes` - The document's bytes.
///
/// # Returns
///
/// The compiled mission as canonical text, as `--dump-model` writes it,
/// with the digest of the mission the run-time codec reads.
fn mission(bytes: &[u8]) -> (String, [u8; tcsxtce_parse::digest::DIGEST_SIZE]) {
    let doc = Document::from_bytes(bytes).unwrap_or_else(|e| panic!("{e}"));
    let mut c = Compiler::new(vec![&doc.root], false).unwrap();
    c.resolve = demo::resolutions();
    let m = Mission::read_from_with(numbered([bytes]), &demo::resolutions())
        .unwrap_or_else(|e| panic!("{e}"));
    (dump_mission(&mut c, false), m.digest())
}

/// Checks that two missions, as [`mission`] gives them, are the same,
/// showing where they first differ if they aren't.
///
/// # Arguments
///
/// * `got`  - The mission read.
/// * `want` - The mission expected.
/// * `what` - What was read, for the message.
fn same(
    got: &(String, [u8; tcsxtce_parse::digest::DIGEST_SIZE]),
    want: &(String, [u8; tcsxtce_parse::digest::DIGEST_SIZE]),
    what: &str,
) {
    assert!(got.0.starts_with("Mission {\n"), "{what}: {}", got.0);
    let (g, w) = (&got.0, &want.0);
    if let Some(i) = g.bytes().zip(w.bytes()).position(|(a, b)| a != b) {
        let from = i.saturating_sub(200);
        panic!(
            "{what}: the missions differ at byte {i}:\n got: {}\nwant: {}",
            &g[from..(i + 200).min(g.len())],
            &w[from..(i + 200).min(w.len())]
        );
    }
    assert_eq!(g.len(), w.len(), "{what}");
    assert_eq!(got.1, want.1, "{what}: the digests differ");
}

/// Reads a document that must be refused.
///
/// # Arguments
///
/// * `bytes` - The document's bytes.
///
/// # Returns
///
/// The error's message, line and column.
fn refused(bytes: &[u8]) -> (String, usize, usize) {
    match Document::from_bytes(bytes) {
        Ok(_) => panic!("read a document that should have been refused"),
        Err(e) => (e.message, e.line, e.column),
    }
}

/// UTF-16 of either byte order, after a byte order mark, with a
/// declaration of UTF-16 or none, reads as the same mission as the
/// UTF-8 document, with the same digest.
#[test]
fn utf16_with_a_byte_order_mark_reads_as_utf8_does() {
    for (utf8, decl) in [
        (demo(Some("UTF-8")), Some("UTF-16")),
        (demo(Some("UTF-8")), Some("utf-16")),
        (demo(None), None),
    ] {
        let want = mission(utf8.as_bytes());
        let want_digest = digest(utf8.as_bytes()).unwrap();
        let text = demo(decl);
        for big in [false, true] {
            let bytes = utf16(&text, big, true);
            let got = mission(&bytes);
            // The declarations differ, and so does nothing else.
            same(&got, &want, &format!("{decl:?}, big endian {big}"));
            assert_eq!(digest(&bytes).unwrap(), want_digest);
        }
    }
}

/// UTF-16 without a byte order mark reads when its declaration names
/// UTF-16BE or UTF-16LE, as Appendix F reads it.
#[test]
fn utf16_without_a_mark_reads_by_its_declaration() {
    let utf8 = demo(Some("UTF-8"));
    let want = mission(utf8.as_bytes());
    let want_digest = digest(utf8.as_bytes()).unwrap();
    for (name, big) in [("UTF-16LE", false), ("UTF-16BE", true)] {
        let bytes = utf16(&demo(Some(name)), big, false);
        let got = mission(&bytes);
        same(&got, &want, name);
        assert_eq!(digest(&bytes).unwrap(), want_digest);
    }
}

/// An encoding declaration that disagrees with the bytes is refused at
/// the declaration's encoding, naming both.
#[test]
fn a_declaration_that_disagrees_is_refused() {
    let cases: [(Vec<u8>, &str, &str); 7] = [
        (utf16(&demo(Some("UTF-8")), false, true), "UTF-8", "UTF-16"),
        (utf16(&demo(Some("UTF-8")), true, true), "UTF-8", "UTF-16"),
        (demo(Some("UTF-16")).into_bytes(), "UTF-16", "UTF-8"),
        (
            utf16(&demo(Some("UTF-16BE")), false, false),
            "UTF-16BE",
            "little endian",
        ),
        (
            utf16(&demo(Some("UTF-16")), false, false),
            "UTF-16",
            "byte order mark",
        ),
        (
            utf16(&demo(Some("UTF-16LE")), false, true),
            "UTF-16LE",
            "byte order mark FF FE",
        ),
        (
            utf16(&demo(Some("UTF-16LE")), true, true),
            "UTF-16LE",
            "byte order mark FE FF",
        ),
    ];
    for (bytes, declared, found) in cases {
        let (message, line, column) = refused(&bytes);
        let gives = format!("encoding=\"{declared}\"");
        assert!(message.contains(&gives), "{message}");
        assert!(message.contains(found), "{message}");
        // Just inside encoding=", in characters.
        assert_eq!((line, column), (1, 31), "{message}");
    }
}

/// UTF-16 without a byte order mark and without an encoding declaration
/// is refused, as Appendix F reads it only by its declaration.
#[test]
fn utf16_without_a_mark_or_a_declaration_is_refused() {
    let bytes = utf16(&demo(None), false, false);
    let (message, line, column) = refused(&bytes);
    assert!(message.contains("Appendix F"), "{message}");
    assert!(message.contains("encoding=\"UTF-16LE\""), "{message}");
    assert_eq!((line, column), (1, 1));
}

/// An encoding other than UTF-8 and UTF-16 is refused as one tcs-xtce
/// doesn't read, by its declaration or by its first bytes.
#[test]
fn another_encoding_is_refused() {
    let latin = demo(Some("ISO-8859-1"));
    let (message, line, column) = refused(latin.as_bytes());
    assert!(
        message
            .contains("encoding=\"ISO-8859-1\", which tcs-xtce doesn't read"),
        "{message}"
    );
    assert_eq!((line, column), (1, 31));
    let mut utf32 = vec![0xFF, 0xFE, 0, 0];
    for c in demo(None).chars() {
        utf32.extend_from_slice(&(c as u32).to_le_bytes());
    }
    let (message, _, _) = refused(&utf32);
    assert!(message.contains("UTF-32"), "{message}");
}

/// UTF-16 with an odd number of bytes is refused at its end.
#[test]
fn an_odd_number_of_bytes_is_refused() {
    let mut bytes = utf16("<?xml version='1.0'?>\n<A>é</A>", false, true);
    bytes.push(b'\n');
    let (message, line, column) = refused(&bytes);
    assert!(message.contains("odd number of bytes, 63"), "{message}");
    assert_eq!((line, column), (2, 9));
}

/// An unpaired surrogate is refused where it is, a high one without a
/// low one after it and a low one without a high one before it.
#[test]
fn an_unpaired_surrogate_is_refused() {
    for (big, lone, after) in [
        (false, 0xD800, 0x41),
        (true, 0xD800, 0x41),
        (false, 0xDC00, 0x41),
    ] {
        let mut bytes = utf16("<?xml version='1.0'?>\n<A>é", big, true);
        let offset = bytes.len();
        for u in [lone, after] {
            bytes.extend_from_slice(&if big {
                u16::to_be_bytes(u)
            } else {
                u16::to_le_bytes(u)
            });
        }
        bytes.extend_from_slice(&utf16("</A>", big, false));
        let (message, line, column) = refused(&bytes);
        assert!(
            message.contains(&format!(
                "code unit 0x{lone:04X}, at byte offset {offset}"
            )),
            "{message}"
        );
        assert!(message.contains("without its partner"), "{message}");
        assert_eq!((line, column), (2, 5), "{message}");
    }
}

/// Columns count characters, in UTF-16 and UTF-8 alike, not bytes or
/// code units.
#[test]
fn columns_count_characters() {
    let text = "<?xml version='1.0'?>\n<!-- é𝄞 -- -->\n<SpaceSystem/>";
    for bytes in [text.as_bytes().to_vec(), utf16(text, true, true)] {
        let (message, line, column) = refused(&bytes);
        assert!(message.contains("comment holds"), "{message}");
        assert_eq!((line, column), (2, 9), "{message}");
    }
}

/// A byte that isn't UTF-8 is refused where it is, its offset counting
/// a UTF-8 byte order mark before it.
#[test]
fn a_byte_that_is_not_utf8_is_refused() {
    let (message, line, column) = refused(b"\xEF\xBB\xBF<A>\xC3(</A>");
    assert!(
        message.contains("byte 0xC3, at byte offset 6 of the document"),
        "{message}"
    );
    assert_eq!((line, column), (1, 4));
}

/// Text already decoded, such as a Python `str`, is encoded as its
/// declaration names, so that it reads as the same mission whatever
/// the declaration names, and an encoding tcs-xtce doesn't read is
/// still refused.
#[test]
fn decoded_text_is_encoded_as_declared() {
    let want = mission(demo(Some("UTF-8")).as_bytes());
    for (name, first) in [
        (Some("UTF-8"), &b"<?xml"[..]),
        (None, b"<?xml"),
        (Some("UTF-16"), b"\xFF\xFE<\0"),
        (Some("UTF-16LE"), b"<\0?\0"),
        (Some("UTF-16BE"), b"\0<\0?"),
    ] {
        let text = demo(name);
        let bytes = declared_bytes(&text);
        assert!(bytes.starts_with(first), "{name:?}");
        same(&mission(&bytes), &want, &format!("{name:?}"));
    }
    let latin = demo(Some("ISO-8859-1"));
    let (message, _, _) = refused(&declared_bytes(&latin));
    assert!(message.contains("ISO-8859-1"), "{message}");
}
