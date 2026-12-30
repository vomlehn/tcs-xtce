//! Tests of `--resolve-open repeat-back-location` (undefined 177): which
//! copy of an entry with a RepeatEntry a location from its container's end
//! (`containerEnd`) or from the next entry (`nextEntry`) places, the XTCE
//! schema saying only that such a location gives the entry's end. `reject`,
//! the default, refuses such an entry whose count may be above 1, naming
//! it and the issue, and takes one whose fixed count is 1; `last-copy`,
//! which tcs-xtce 0 read and `tcsxtce-0` gives, ends the run of copies,
//! with the gaps between them, there; `first-copy` ends the first copy
//! there, the others following it. Each reading is tried on
//! `tests/mission/repeat-back-location.xtce` in the generated Rust, which
//! the Makefile generates, and in the generated C and Python and the
//! run-time codec, made here; each packet is decoded, and encoding the
//! values decoded gives it back. Refusals are tried on small documents,
//! each with one construct refused.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `repeat-back-location:last-copy`.
#[path = "mission/repeat_back_last.rs"]
mod last;

/// The mission's Rust, generated with `repeat-back-location:first-copy`.
#[path = "mission/repeat_back_first.rs"]
mod first;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{assert_rejects, compile_with, mission, try_compile_with, Options};

/// The issue's tag.
const TAG: &str = "repeat-back-location";

/// The readings of the other issues the mission reaches: the Count is the
/// number of copies (contradictory 15), encoding takes a value for each
/// copy (ambiguous 107), the gaps the locations leave go unchecked
/// (undefined 6), an entry placed from the packet's end over the
/// entries before it fails with BadPosition (undefined 8), and entries
/// that run past their container's size fail with BadSize (incomplete
/// 36).
const OTHERS: &str = "repeat-count:count-all,repeat-encode:each-copy,\
                      unused-bits:unchecked,overlap:runtime-error,\
                      size-overrun:runtime-error";

/// The reading that ends the run of copies at the location.
const LAST: &str = "repeat-back-location:last-copy";

/// The reading that ends the first copy at the location.
const FIRST: &str = "repeat-back-location:first-copy";

/// The mission's containers, each with the packet it decodes under
/// `last-copy` and under `first-copy`, holding H = 0x11, R = [0xa1, 0xa2],
/// T = 0x77, C = [0xc1, 0xc2], N = 2 and D = [0xd1, 0xd2] as each
/// container has them.
const PACKETS: [(&str, &[u8], &[u8]); 6] = [
    // R ends 2 bytes before the end of 8: its copies with the byte
    // between them at bytes 3 to 5, or its first copy at byte 5 and the
    // second at byte 7.
    (
        "EndBox",
        &[0x11, 0, 0, 0xa1, 0, 0xa2, 0, 0],
        &[0x11, 0, 0, 0, 0, 0xa1, 0, 0xa2],
    ),
    // R ends 2 bytes before the end of a packet whose size varies: the
    // copies then 2 zero bytes, or the first copy then 2 bytes, holding
    // the gap and the second copy.
    (
        "EndTail",
        &[0x11, 0xa1, 0, 0xa2, 0, 0],
        &[0x11, 0xa1, 0, 0xa2],
    ),
    // R ends 2 bytes before T, at byte 7: the copies at bytes 2 to 4, or
    // the first copy at byte 4 and the second at byte 6.
    (
        "NextBack",
        &[0x11, 0, 0xa1, 0, 0xa2, 0, 0, 0x77],
        &[0x11, 0, 0, 0, 0xa1, 0, 0xa2, 0x77],
    ),
    // R ends 3 bytes before T, which follows it: 3 bytes after the
    // second copy, or 3 after the first, which hold the gap and the
    // second copy.
    (
        "NextGap",
        &[0x11, 0xa1, 0, 0xa2, 0, 0, 0, 0x77],
        &[0x11, 0xa1, 0, 0xa2, 0, 0x77],
    ),
    // Cell's copies end a byte before the end of 4: at bytes 1 and 2, or
    // the first at byte 2.
    ("CellBox", &[0, 0xc1, 0xc2, 0], &[0, 0, 0xc1, 0xc2]),
    // N copies of D end 2 bytes before the end of 6: at bytes 2 and 3, or
    // the first at byte 3.
    (
        "DynBox",
        &[2, 0, 0xd1, 0xd2, 0, 0],
        &[2, 0, 0, 0xd1, 0xd2, 0],
    ),
];

/// The values each container's packet holds, as the tests print them.
const VALUES: [&str; 6] = [
    "17 161 162",
    "17 161 162",
    "17 161 162 119",
    "17 161 162 119",
    "193 194",
    "209 210",
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(
        top().join("tests/mission/repeat-back-location.xtce"),
    )
    .unwrap()
}

/// Gives the options that read the mission with one of the issue's
/// readings, with this version's defaults for every issue the mission
/// doesn't reach.
///
/// # Arguments
///
/// * `reading` - The issue's reading, as `tag:reading`.
///
/// # Returns
///
/// The options.
fn reading(reading: &'static str) -> Options {
    Options {
        resolve: vec![OTHERS, reading],
        current: true,
        ..Options::default()
    }
}

/// Gives each packet of the mission under a reading.
///
/// # Arguments
///
/// * `first` - Whether the reading is `first-copy`, rather than
///             `last-copy`.
///
/// # Returns
///
/// Each container's name and its packet, in the order of [`PACKETS`].
fn packets(first: bool) -> Vec<(&'static str, &'static [u8])> {
    PACKETS
        .iter()
        .map(|(n, l, f)| (*n, if first { *f } else { *l }))
        .collect()
}

#[test]
fn reject_refuses_each_repeated_entry_located_back() {
    let got = match try_compile_with(&[&doc()], &reading("")) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but repeat-back-location:reject refuses it"),
    };
    for (entry, from) in [
        ("EndBox: entry 2, a ParameterRefEntry of R", "containerEnd"),
        ("EndTail: entry 2, a ParameterRefEntry of R", "containerEnd"),
        ("NextBack: entry 2, a ParameterRefEntry of R", "nextEntry"),
        ("NextGap: entry 2, a ParameterRefEntry of R", "nextEntry"),
        (
            "CellBox: entry 1, a ContainerRefEntry of Cell",
            "containerEnd",
        ),
        ("DynBox: entry 2, a ParameterRefEntry of D", "containerEnd"),
    ] {
        let want = format!(
            "container /Back/{entry} has a RepeatEntry and is located back \
             from the "
        );
        assert!(got.contains(&want), "{want}: {got}");
        assert!(got.contains(&format!("({from})")), "{from}: {got}");
    }
    assert!(got.contains("(undefined 177)"), "{got}");
    assert!(got.contains(&format!("{TAG}:reject rejects it")), "{got}");
    assert!(got.contains("last-copy, first-copy"), "{got}");
}

/// A document whose packet P holds H, then R, an unsigned byte, with a
/// location and a RepeatEntry, then what `after` gives.
///
/// # Arguments
///
/// * `size`  - P's SizeInBits; 0 for none, a packet whose size varies.
/// * `from`  - R's referenceLocation.
/// * `place` - What R's LocationInContainerInBits holds.
/// * `count` - What R's RepeatEntry's Count holds.
/// * `after` - The entries after R.
///
/// # Returns
///
/// The document.
fn one(size: i64, from: &str, place: &str, count: &str, after: &str) -> String {
    let be = if size == 0 {
        String::new()
    } else {
        format!(
            "<BinaryEncoding><SizeInBits><FixedValue>{size}</FixedValue>\
             </SizeInBits></BinaryEncoding>"
        )
    };
    mission(
        &format!(
            r#"<ParameterTypeSet>
                 <IntegerParameterType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType>
                 <StringParameterType name="Text"><StringDataEncoding>
                   <Variable maxSizeInBits="64">
                   <TerminationChar>00</TerminationChar></Variable>
                 </StringDataEncoding></StringParameterType>
               </ParameterTypeSet>
               <ParameterSet>
                 <Parameter name="H" parameterTypeRef="U8"/>
                 <Parameter name="N" parameterTypeRef="U8"/>
                 <Parameter name="R" parameterTypeRef="U8"/>
                 <Parameter name="S" parameterTypeRef="Text"/>
                 <Parameter name="T" parameterTypeRef="U8"/>
               </ParameterSet>
               <ContainerSet><SequenceContainer name="P">{be}<EntryList>
                 <ParameterRefEntry parameterRef="H"/>
                 <ParameterRefEntry parameterRef="R">
                   <LocationInContainerInBits referenceLocation="{from}">
                     {place}</LocationInContainerInBits>
                   <RepeatEntry><Count>{count}</Count></RepeatEntry>
                 </ParameterRefEntry>{after}
               </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// A FixedValue.
///
/// # Arguments
///
/// * `n` - Its value.
///
/// # Returns
///
/// Its XML.
fn fixed(n: i64) -> String {
    format!("<FixedValue>{n}</FixedValue>")
}

/// A DynamicValue of N.
const BY_N: &str = r#"<DynamicValue><ParameterInstanceRef parameterRef="N"/>
    </DynamicValue>"#;

#[test]
fn reject_refuses_a_fixed_count_above_one_from_the_end() {
    let bad = one(32, "containerEnd", &fixed(0), &fixed(2), "");
    let fine = one(32, "containerEnd", &fixed(0), &fixed(1), "");
    assert_rejects(&bad, &fine, "repeat-back-location:reject");
}

#[test]
fn reject_refuses_a_fixed_count_above_one_from_the_next_entry() {
    let t = r#"<ParameterRefEntry parameterRef="T"/>"#;
    let bad = one(0, "nextEntry", &fixed(8), &fixed(2), t);
    let fine = one(0, "nextEntry", &fixed(8), &fixed(1), t);
    assert_rejects(&bad, &fine, "repeat-back-location:reject");
}

#[test]
fn reject_refuses_a_count_a_value_gives() {
    let n = r#"<ParameterRefEntry parameterRef="N"/>"#;
    let text = one(40, "containerEnd", &fixed(0), BY_N, "")
        .replace(r#"<ParameterRefEntry parameterRef="H"/>"#, n);
    let got = xtce::resolved(&text, "repeat-back-location:reject");
    let got = got.unwrap_err();
    assert!(
        got.contains("ParameterRefEntry of R has a RepeatEntry"),
        "{got}"
    );
}

#[test]
fn reject_refuses_a_repeated_segment_from_the_end() {
    let text = mission(
        r#"<ParameterTypeSet><IntegerParameterType name="U8" signed="false">
             <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="S" parameterTypeRef="U8"/>
           </ParameterSet>
           <ContainerSet><SequenceContainer name="P"><BinaryEncoding>
             <SizeInBits><FixedValue>16</FixedValue></SizeInBits>
             </BinaryEncoding><EntryList>
             <ParameterSegmentRefEntry parameterRef="S" sizeInBits="4">
               <LocationInContainerInBits referenceLocation="containerEnd">
                 <FixedValue>0</FixedValue></LocationInContainerInBits>
               <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
               </RepeatEntry></ParameterSegmentRefEntry>
           </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    );
    let got = xtce::resolved(&text, "repeat-back-location:reject");
    let got = got.unwrap_err();
    assert!(
        got.contains("a ParameterSegmentRefEntry of S has a RepeatEntry"),
        "{got}"
    );
}

#[test]
fn reject_refuses_a_repeated_argument_from_the_end() {
    let text = mission(
        "",
        &format!(
            r#"{}<MetaCommandSet>{}</MetaCommandSet>"#,
            xtce::U8_ARG,
            xtce::command(
                "Go",
                r#"<Argument name="A" argumentTypeRef="U8"/>"#,
                r#"<ArgumentRefEntry argumentRef="A">
                     <LocationInContainerInBits
                       referenceLocation="containerEnd">
                       <FixedValue>0</FixedValue>
                     </LocationInContainerInBits>
                     <RepeatEntry><Count><FixedValue>2</FixedValue>
                     </Count></RepeatEntry></ArgumentRefEntry>"#,
            )
        ),
    );
    let got = xtce::resolved(&text, "repeat-back-location:reject");
    let got = got.unwrap_err();
    assert!(
        got.contains("an ArgumentRefEntry has a RepeatEntry and is located"),
        "{got}"
    );
}

#[test]
fn tcs_xtce_0_read_the_run_of_copies_back_from_the_location() {
    let pinned = Options {
        resolve: vec![OTHERS, "repeat-back-location:tcsxtce-0"],
        current: true,
        ..Options::default()
    };
    let old = compile_with(&[&doc()], &pinned);
    let new = compile_with(&[&doc()], &reading(LAST));
    let old = python::emit(&old, "repeat-back-location.xtce").unwrap();
    let new = python::emit(&new, "repeat-back-location.xtce").unwrap();
    // Only the header comment's list of readings differs.
    let body = |s: &str| {
        s.lines()
            .filter(|l| !l.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(body(&old), body(&new));
}

#[test]
fn the_generated_rust_places_the_copies_as_each_reading_says() {
    let [b, t, nb, ng, cb, db] = PACKETS.map(|p| p.1);
    let p = last::EndBox::decode(b).unwrap();
    assert_eq!((p.h, p.r_.as_slice()), (0x11, &[0xa1, 0xa2][..]));
    assert_eq!(p.to_bytes().unwrap(), b);
    let p = last::EndTail::decode(t).unwrap();
    assert_eq!((p.h, p.r_.as_slice()), (0x11, &[0xa1, 0xa2][..]));
    assert_eq!(p.to_bytes().unwrap(), t);
    let p = last::NextBack::decode(nb).unwrap();
    assert_eq!((p.r_.as_slice(), p.t), (&[0xa1, 0xa2][..], 0x77));
    assert_eq!(p.to_bytes().unwrap(), nb);
    let p = last::NextGap::decode(ng).unwrap();
    assert_eq!((p.r_.as_slice(), p.t), (&[0xa1, 0xa2][..], 0x77));
    assert_eq!(p.to_bytes().unwrap(), ng);
    let p = last::CellBox::decode(cb).unwrap();
    assert_eq!((p.cell[0].c, p.cell[1].c), (0xc1, 0xc2));
    assert_eq!(p.to_bytes().unwrap(), cb);
    let p = last::DynBox::decode(db).unwrap();
    assert_eq!(p.d, [0xd1, 0xd2]);
    assert_eq!(p.to_bytes().unwrap(), db);

    let [b, t, nb, ng, cb, db] = PACKETS.map(|p| p.2);
    let p = first::EndBox::decode(b).unwrap();
    assert_eq!((p.h, p.r_.as_slice()), (0x11, &[0xa1, 0xa2][..]));
    assert_eq!(p.to_bytes().unwrap(), b);
    let p = first::EndTail::decode(t).unwrap();
    assert_eq!((p.h, p.r_.as_slice()), (0x11, &[0xa1, 0xa2][..]));
    assert_eq!(p.to_bytes().unwrap(), t);
    let p = first::NextBack::decode(nb).unwrap();
    assert_eq!((p.r_.as_slice(), p.t), (&[0xa1, 0xa2][..], 0x77));
    assert_eq!(p.to_bytes().unwrap(), nb);
    let p = first::NextGap::decode(ng).unwrap();
    assert_eq!((p.r_.as_slice(), p.t), (&[0xa1, 0xa2][..], 0x77));
    assert_eq!(p.to_bytes().unwrap(), ng);
    let p = first::CellBox::decode(cb).unwrap();
    assert_eq!((p.cell[0].c, p.cell[1].c), (0xc1, 0xc2));
    assert_eq!(p.to_bytes().unwrap(), cb);
    let p = first::DynBox::decode(db).unwrap();
    assert_eq!(p.d, [0xd1, 0xd2]);
    assert_eq!(p.to_bytes().unwrap(), db);
}

/// The Python that decodes each packet, prints its values and checks that
/// encoding them gives the packet back.
const SCRIPT: &str = r#"import sat
def show(name, hex, values):
    data = bytes.fromhex(hex)
    p = getattr(sat, name).decode(data)
    print(" ".join(str(v) for v in values(p)))
    assert p.to_bytes() == data, name
"#;

#[test]
fn the_generated_python_places_the_copies_as_each_reading_says() {
    let fields = [
        "[p.h] + list(p.r_)",
        "[p.h] + list(p.r_)",
        "[p.h] + list(p.r_) + [p.t]",
        "[p.h] + list(p.r_) + [p.t]",
        "[x.c for x in p.cell]",
        "list(p.d)",
    ];
    for (flags, first) in [(LAST, false), (FIRST, true)] {
        let mut script = SCRIPT.to_string();
        for ((name, bytes), f) in packets(first).iter().zip(fields) {
            let hex: String =
                bytes.iter().map(|b| format!("{b:02x}")).collect();
            script += &format!("show({name:?}, {hex:?}, lambda p: {f})\n");
        }
        let m = compile_with(&[&doc()], &reading(flags));
        let code = python::emit(&m, "repeat-back-location.xtce").unwrap();
        let Some(out) = run_python(&code, &script) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), VALUES, "{flags}");
    }
}

/// The C that decodes each packet, prints its values and checks that
/// encoding them gives the packet back, for the `main` of [`run_c`].
///
/// # Arguments
///
/// * `first` - Whether the packets are `first-copy`'s.
///
/// # Returns
///
/// The C.
fn c_main(first: bool) -> String {
    let fields = [
        ("%u %u %u\\n", "p.h, p.r_.data[0], p.r_.data[1]"),
        ("%u %u %u\\n", "p.h, p.r_.data[0], p.r_.data[1]"),
        ("%u %u %u %u\\n", "p.h, p.r_.data[0], p.r_.data[1], p.t"),
        ("%u %u %u %u\\n", "p.h, p.r_.data[0], p.r_.data[1], p.t"),
        ("%u %u\\n", "p.cell.data[0].c, p.cell.data[1].c"),
        ("%u %u\\n", "p.d.data[0], p.d.data[1]"),
    ];
    let mut body = String::new();
    for ((name, bytes), (format, args)) in packets(first).iter().zip(fields) {
        let data: Vec<String> = bytes.iter().map(|b| b.to_string()).collect();
        let args = args.replace("p.", "(unsigned)p.");
        body += &format!(
            "\t{{\n\
             \t\tstatic const uint8_t data[] = {{{}}};\n\
             \t\tuint8_t buf[16];\n\
             \t\tsize_t len = 0;\n\
             \t\tsat_{name} p;\n\
             \t\tif (sat_{name}_decode(&p, data, sizeof data, NULL) != 0)\n\
             \t\t\treturn 1;\n\
             \t\tprintf(\"{format}\", {args});\n\
             \t\tif (sat_{name}_encode(&p, buf, sizeof buf, &len, NULL) \
             != 0)\n\
             \t\t\treturn 2;\n\
             \t\tif (len != sizeof data || memcmp(buf, data, len) != 0)\n\
             \t\t\treturn 3;\n\
             \t}}\n",
            data.join(", ")
        );
    }
    format!(
        "#include <string.h>\n\nint main(void)\n{{\n{body}\treturn 0;\n}}\n"
    )
}

#[test]
fn the_generated_c_places_the_copies_as_each_reading_says() {
    for (flags, first) in [(LAST, false), (FIRST, true)] {
        let m = compile_with(&[&doc()], &reading(flags));
        let code =
            c::emit(&m, "repeat-back-location.xtce", Some("sat_")).unwrap();
        let Some(out) = run_c(&code, &c_main(first)) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), VALUES, "{flags}");
    }
}

/// The entries of each container that the run-time codec's test reads,
/// as `Mission::entry` names them.
const ENTRIES: [&[&str]; 6] = [
    &["H", "R[0]", "R[1]"],
    &["H", "R[0]", "R[1]"],
    &["H", "R[0]", "R[1]", "T"],
    &["H", "R[0]", "R[1]", "T"],
    &["Cell[0].C", "Cell[1].C"],
    &["D[0]", "D[1]"],
];

#[test]
fn the_run_time_codec_places_the_copies_as_each_reading_says() {
    for (flags, first) in [(LAST, false), (FIRST, true)] {
        let r = Resolutions::parse([OTHERS, flags]).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("repeat-back-location.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        for (((name, bytes), entries), want) in
            packets(first).iter().zip(ENTRIES).zip(VALUES)
        {
            let node = m.container(m.top(), &format!("/Back/{name}")).unwrap();
            let mut scratch = m.scratch();
            m.unpack(node, bytes, &mut scratch)
                .unwrap_or_else(|e| panic!("{flags} {name}: {e}"));
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            let got: Vec<String> = entries
                .iter()
                .map(|e| {
                    let slot = m.entry(node, e).unwrap();
                    match store.get(slot).unwrap() {
                        Datum::Int(v) => v.to_string(),
                        d => format!("{d:?}"),
                    }
                })
                .collect();
            assert_eq!(got.join(" "), want, "{flags} {name}");
            let mut buf = Buffer::with_capacity(16);
            let back = m.pack(node, &store, &mut buf).unwrap().to_vec();
            assert_eq!(back, *bytes, "{flags} {name}");
        }
    }
}

/// Reads a document under `first-copy`, expecting a refusal.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// Why it is refused, as the command line words it.
///
/// # Panics
///
/// If it is read, or refused otherwise than as unsupported.
fn refused_first(text: &str) -> String {
    match try_compile_with(&[text], &Options::resolving(FIRST)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but first-copy should refuse it"),
    }
}

#[test]
fn first_copy_refuses_copies_that_would_lie_over_the_next_entry() {
    // The second copy, a byte after the first, takes 8 bits, more than the
    // 4 between the first and T.
    let t = r#"<ParameterRefEntry parameterRef="T"/>"#;
    let got = refused_first(&one(0, "nextEntry", &fixed(4), &fixed(2), t));
    assert!(
        got.contains(
            "located 4 bits before the next entry, whose copies after the \
             first take 8 bits"
        ),
        "{got}"
    );
    assert!(got.contains("--resolve-open repeat-back-location:last-copy"));
}

#[test]
fn first_copy_refuses_a_count_a_value_gives_from_the_next_entry() {
    let n = r#"<ParameterRefEntry parameterRef="N"/>"#;
    let t = r#"<ParameterRefEntry parameterRef="T"/>"#;
    let text = one(0, "nextEntry", &fixed(16), BY_N, t)
        .replace(r#"<ParameterRefEntry parameterRef="H"/>"#, n);
    let got = refused_first(&text);
    assert!(got.contains("doesn't support yet"), "{got}");
    assert!(got.contains("(undefined 177)"), "{got}");
}

#[test]
fn first_copy_refuses_copies_that_would_end_after_the_packet() {
    // From the end of a packet whose size varies, the second copy takes 8
    // bits, more than the 0 after the first.
    let got = refused_first(&one(0, "containerEnd", &fixed(0), &fixed(2), ""));
    assert!(
        got.contains(
            "located 0 bits from the end of a packet whose size varies, \
             whose copies after the first take 8 bits"
        ),
        "{got}"
    );
}

#[test]
fn first_copy_refuses_a_distance_a_value_gives_from_a_packets_end() {
    let n = r#"<ParameterRefEntry parameterRef="N"/>"#;
    let text = one(0, "containerEnd", BY_N, &fixed(2), "")
        .replace(r#"<ParameterRefEntry parameterRef="H"/>"#, n);
    let got = refused_first(&text);
    assert!(
        got.contains("whose distance from the end, count of copies or gap"),
        "{got}"
    );
}

#[test]
fn first_copy_refuses_copies_whose_size_varies() {
    // A terminated string's size only decoding it tells.
    let text = one(64, "containerEnd", &fixed(0), &fixed(2), "")
        .replace(r#"parameterRef="R">"#, r#"parameterRef="S">"#);
    let got = refused_first(&text);
    assert!(got.contains("whose copies' size varies"), "{got}");
}

#[test]
fn first_copy_refuses_copies_after_the_end_of_a_container_of_fixed_size() {
    // In 32 bits, H, then R's first copy in the last byte: the second
    // would be after the container, as for any entry that is.
    let text = one(32, "containerEnd", &fixed(0), &fixed(2), "");
    match try_compile_with(&[&text], &Options::resolving(FIRST)) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(
                m.contains(
                    "its entries take 40 bits in every packet, and its \
                     SizeInBits is 32"
                ),
                "{m}"
            );
        }
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but the copies end after the container"),
    }
    // Under last-copy the run ends with the container.
    compile_with(&[&text], &Options::resolving(LAST));
}
