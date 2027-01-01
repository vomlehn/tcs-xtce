//! Tests of which copy of an entry with a RepeatEntry a location from its
//! container's end (`containerEnd`) or from the next entry (`nextEntry`)
//! places (undefined 177). The Element Description treats a repeated
//! entry as a single unit, placed by its location after it is repeated
//! (660.1-G-2, 5.3.5, p. 5-8), and the XTCE 1.3 schema says such a
//! location gives the entry's end, so the run of copies, with the gaps
//! between them, ends there, with no option. It is tried on
//! `tests/mission/repeat-back-location.xtce` in the generated Rust, which
//! the Makefile generates, and in the generated C and Python and the
//! run-time codec, made here; each packet is decoded, and encoding the
//! values decoded gives it back.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust.
#[path = "mission/repeat_back_location.rs"]
mod last;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{compile_with, mission, Options};

/// The readings of the other issues the mission reaches: the Count is the
/// number of copies (contradictory 15), encoding takes a value for each
/// copy (ambiguous 107), the gaps the locations leave go unchecked
/// (undefined 6), an entry placed from the packet's end over the
/// entries before it fails with BadPosition (undefined 8), and entries
/// that run past their container's size fail with BadSize (incomplete
/// 36); and, for the tests' own documents, a string's size counts its
/// terminator (undefined 12) and an argument no one sets is sent as zero
/// (undefined 37).
const OTHERS: &str = "repeat-count:count-all,repeat-encode:each-copy,\
                      unused-bits:unchecked,overlap:runtime-error,\
                      size-overrun:runtime-error,\
                      string-size-includes:counted-in,\
                      argument-no-value:zero";

/// The mission's containers, each with the packet it decodes, holding H
/// = 0x11, R = [0xa1, 0xa2], T = 0x77, C = [0xc1, 0xc2], N = 2 and D =
/// [0xd1, 0xd2] as each container has them.
const PACKETS: [(&str, &[u8]); 5] = [
    // R ends 2 bytes before the end of 8: its copies with the byte
    // between them at bytes 3 to 5.
    ("EndBox", &[0x11, 0, 0, 0xa1, 0, 0xa2, 0, 0]),
    // R ends 2 bytes before the end of a packet whose size varies: the
    // copies then 2 zero bytes.
    ("EndTail", &[0x11, 0xa1, 0, 0xa2, 0, 0]),
    // R ends 2 bytes before T, at byte 7: the copies at bytes 2 to 4.
    ("NextBack", &[0x11, 0, 0xa1, 0, 0xa2, 0, 0, 0x77]),
    // Cell's copies end a byte before the end of 4: at bytes 1 and 2.
    ("CellBox", &[0, 0xc1, 0xc2, 0]),
    // N copies of D end 2 bytes before the end of 6: at bytes 2 and 3.
    ("DynBox", &[2, 0, 0xd1, 0xd2, 0, 0]),
];

/// The values each container's packet holds, as the tests print them.
const VALUES: [&str; 5] = [
    "17 161 162",
    "17 161 162",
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

/// Gives the options that read the mission with the readings of the other
/// issues it reaches, and this version's defaults for every issue it
/// doesn't.
///
/// # Returns
///
/// The options.
fn options() -> Options {
    Options {
        resolve: vec![OTHERS],
        current: true,
        ..Options::default()
    }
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
fn the_run_of_copies_ends_at_the_location_with_no_option() {
    // A fixed count, from the end and from the next entry; a count a
    // value gives; a repeated segment; and a repeated argument: each is
    // read with no option.
    let t = r#"<ParameterRefEntry parameterRef="T">
        <LocationInContainerInBits referenceLocation="containerStart">
        <FixedValue>48</FixedValue></LocationInContainerInBits>
        </ParameterRefEntry>"#;
    let n = r#"<ParameterRefEntry parameterRef="N"/>"#;
    let segment = mission(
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
    let argument = mission(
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
    for text in [
        one(32, "containerEnd", &fixed(0), &fixed(2), ""),
        one(0, "nextEntry", &fixed(8), &fixed(2), t),
        one(40, "containerEnd", &fixed(0), BY_N, "")
            .replace(r#"<ParameterRefEntry parameterRef="H"/>"#, n),
        segment,
        argument,
    ] {
        compile_with(&[&text], &options());
    }
    // The point has no option now.
    let e = Resolutions::parse(["repeat-back-location:reject"]).unwrap_err();
    let m = e.to_string();
    assert!(m.contains("no issue 'repeat-back-location'"), "{m}");
}

#[test]
fn a_run_of_copies_placed_from_the_end_fits_its_container() {
    // In 32 bits, H, then R's copies in the last two bytes.
    let text = one(32, "containerEnd", &fixed(0), &fixed(2), "");
    compile_with(&[&text], &options());
}

#[test]
fn the_generated_rust_places_the_run_of_copies() {
    let [b, t, nb, cb, db] = PACKETS.map(|p| p.1);
    let p = last::EndBox::decode(b).unwrap();
    assert_eq!((p.h, p.r_.as_slice()), (0x11, &[0xa1, 0xa2][..]));
    assert_eq!(p.to_bytes().unwrap(), b);
    let p = last::EndTail::decode(t).unwrap();
    assert_eq!((p.h, p.r_.as_slice()), (0x11, &[0xa1, 0xa2][..]));
    assert_eq!(p.to_bytes().unwrap(), t);
    let p = last::NextBack::decode(nb).unwrap();
    assert_eq!((p.r_.as_slice(), p.t), (&[0xa1, 0xa2][..], 0x77));
    assert_eq!(p.to_bytes().unwrap(), nb);
    let p = last::CellBox::decode(cb).unwrap();
    assert_eq!((p.cell[0].c, p.cell[1].c), (0xc1, 0xc2));
    assert_eq!(p.to_bytes().unwrap(), cb);
    let p = last::DynBox::decode(db).unwrap();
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
fn the_generated_python_places_the_run_of_copies() {
    let fields = [
        "[p.h] + list(p.r_)",
        "[p.h] + list(p.r_)",
        "[p.h] + list(p.r_) + [p.t]",
        "[x.c for x in p.cell]",
        "list(p.d)",
    ];
    let mut script = SCRIPT.to_string();
    for ((name, bytes), f) in PACKETS.iter().zip(fields) {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        script += &format!("show({name:?}, {hex:?}, lambda p: {f})\n");
    }
    let m = compile_with(&[&doc()], &options());
    let code = python::emit(&m, "repeat-back-location.xtce").unwrap();
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), VALUES);
}

/// The C that decodes each packet, prints its values and checks that
/// encoding them gives the packet back, for the `main` of [`run_c`].
///
/// # Returns
///
/// The C.
fn c_main() -> String {
    let fields = [
        ("%u %u %u\\n", "p.h, p.r_.data[0], p.r_.data[1]"),
        ("%u %u %u\\n", "p.h, p.r_.data[0], p.r_.data[1]"),
        ("%u %u %u %u\\n", "p.h, p.r_.data[0], p.r_.data[1], p.t"),
        ("%u %u\\n", "p.cell.data[0].c, p.cell.data[1].c"),
        ("%u %u\\n", "p.d.data[0], p.d.data[1]"),
    ];
    let mut body = String::new();
    for ((name, bytes), (format, args)) in PACKETS.iter().zip(fields) {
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
fn the_generated_c_places_the_run_of_copies() {
    let m = compile_with(&[&doc()], &options());
    let code = c::emit(&m, "repeat-back-location.xtce", Some("sat_")).unwrap();
    let Some(out) = run_c(&code, &c_main()) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), VALUES);
}

/// The entries of each container that the run-time codec's test reads,
/// as `Mission::entry` names them.
const ENTRIES: [&[&str]; 5] = [
    &["H", "R[0]", "R[1]"],
    &["H", "R[0]", "R[1]"],
    &["H", "R[0]", "R[1]", "T"],
    &["Cell[0].C", "Cell[1].C"],
    &["D[0]", "D[1]"],
];

#[test]
fn the_run_time_codec_places_the_run_of_copies() {
    let r = Resolutions::parse([OTHERS]).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("repeat-back-location.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    for (((name, bytes), entries), want) in
        PACKETS.iter().zip(ENTRIES).zip(VALUES)
    {
        let node = m.container(m.top(), &format!("/Back/{name}")).unwrap();
        let mut scratch = m.scratch();
        m.unpack(node, bytes, &mut scratch)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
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
        assert_eq!(got.join(" "), want, "{name}");
        let mut buf = Buffer::with_capacity(16);
        let back = m.pack(node, &store, &mut buf).unwrap().to_vec();
        assert_eq!(back, *bytes, "{name}");
    }
}
