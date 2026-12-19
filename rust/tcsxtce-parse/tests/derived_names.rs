//! Tests that the run-time codec reports algorithm outputs and fields'
//! validity by the XTCE names the document gives, not by the identifiers
//! generated code gives them. The two differ where a name is reserved in
//! generated code (w, r, value, len) or isn't in snake case (seqCount, W),
//! and an application that looks an output up by its XTCE name found
//! nothing when the identifier was reported instead. The mission is
//! `tests/mission/derived-names.xtce`, which the C and Python tests read
//! too.

use tcsxtce_parse::dynxtce::Mission;

/// Reads `tests/mission/derived-names.xtce` and unpacks a packet of its P
/// whose X is 1.
///
/// # Returns
///
/// The mission and the scratch unpacked into.
fn unpacked() -> (Mission, tcsxtce_parse::dynxtce::Scratch) {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission/derived-names.xtce");
    let doc = std::fs::read(path).unwrap();
    // Every issue rejected, as it is by default.
    let m =
        Mission::read_from([doc.as_slice()]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(m.unsupported(), Vec::<String>::new());
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &[1, 7, 9], &mut scratch).unwrap();
    (m, scratch)
}

#[test]
fn algorithm_outputs_are_reported_by_their_xtce_names() {
    let (m, scratch) = unpacked();
    let mut got = Vec::new();
    m.derived(&scratch, |n, d| got.push((n.to_string(), d)))
        .unwrap();
    let want = [("w", 2.0), ("r", 3.0), ("seqCount", 4.0), ("value", 5.0)];
    let want: Vec<(String, Option<f64>)> = want
        .into_iter()
        .chain([("W", 6.0)])
        .map(|(n, x)| (n.to_string(), Some(x)))
        .collect();
    assert_eq!(got, want);
}

#[test]
fn validity_is_reported_by_the_fields_xtce_names() {
    let (m, scratch) = unpacked();
    let mut got = Vec::new();
    m.validity(&scratch, |n, v| got.push((n.to_string(), v)))
        .unwrap();
    assert_eq!(
        got,
        [
            ("len".to_string(), Some(true)),
            ("upTime".to_string(), Some(true))
        ]
    );
}
