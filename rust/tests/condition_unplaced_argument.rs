//! Tests of a command entry's IncludeCondition that compares, by
//! ArgumentInstanceRef, an argument no entry of the command places
//! (undefined 171, `--resolve-open condition-unplaced-argument`), on
//! `tests/mission/unplaced-argument.xtce` and documents made here:
//! refused by default; under `argument-value`, a comparison of the value
//! the program gives the argument when the command is built, decoding
//! such a command failing with Undecodable, in the run-time codec and in
//! the generated Rust, C and Python; and under `--match-implementation
//! condition-unplaced-argument:yamcs`, the condition of an
//! ArgumentRefEntry or a FixedValueEntry left out, as Yamcs never reads
//! it. The Makefile generates the Rust; the C and the Python are
//! generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `argument-value`.
#[path = "mission/unplaced_argument.rs"]
mod unpl;

use support::{run_c, run_python, top, unhex};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{command, compile_with, mission, try_compile_with, Options};

/// The point's tag.
const TAG: &str = "condition-unplaced-argument";

/// The readings the mission is read with: argument-value, and
/// [`OTHERS`].
const GIVEN: &str = "condition-unplaced-argument:argument-value,\
                     argument-no-value:zero,fixed-value-check:ignore,\
                     forward-condition:given-value,\
                     base-assignments:optional";

/// The other readings the mission needs, for the default of the point
/// and for Yamcs's reading: an argument the program gives no value sent
/// as zero (undefined 37), a fixed value's bits not checked when
/// decoding (undefined 10), a condition on an argument whose entry comes
/// later compared with the value the program gives it (contradictory
/// 79, for Tail), and a derived meta-command that assigns only some of
/// its base's arguments.
const OTHERS: &str = "argument-no-value:zero,fixed-value-check:ignore,\
                      forward-condition:given-value,\
                      base-assignments:optional";

/// [`OTHERS`], but with contradictory 79's default, which refuses a
/// condition on an argument whose entry comes later.
const OTHERS_NO_FORWARD: &str = "argument-no-value:zero,\
                                 fixed-value-check:ignore,\
                                 base-assignments:optional";

/// [`GIVEN`], but with contradictory 79's default, as
/// [`OTHERS_NO_FORWARD`].
const GIVEN_NO_FORWARD: &str = "condition-unplaced-argument:argument-value,\
                                argument-no-value:zero,\
                                fixed-value-check:ignore,\
                                base-assignments:optional";

/// The value of `--match-implementation` that reads the point as Yamcs
/// does.
const YAMCS: &str = "condition-unplaced-argument:yamcs";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/unplaced-argument.xtce"))
        .unwrap()
}

/// Reads the mission into the run-time codec.
///
/// # Arguments
///
/// * `flags`    - The readings, as `issue:resolution` separated by
///                commas.
/// * `matching` - The departures copied, as `--match-implementation`
///                gives them; empty for none.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &str, matching: &str) -> dynxtce::Mission {
    let mut r = Resolutions::parse(flags.split(',')).unwrap();
    if !matching.is_empty() {
        r.match_implementations([matching]).unwrap();
    }
    dynxtce::Mission::read_from_with(
        [("unplaced-argument.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Packs a command in the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The meta-command's path.
/// * `args` - Each argument given and its value.
///
/// # Returns
///
/// The bytes, as hex, or `error` and the kind of the error.
fn pack(m: &dynxtce::Mission, name: &str, args: &[(&str, i128)]) -> String {
    let cmd = m.meta_command(m.top(), name).unwrap();
    let mut store = m.store();
    for (a, v) in args {
        store
            .set(m.argument(cmd, a).unwrap(), Datum::Int(*v))
            .unwrap();
    }
    let mut out = Buffer::with_capacity(4);
    match m.pack(cmd, &store, &mut out) {
        Ok(b) => b.iter().map(|x| format!("{x:02x}")).collect(),
        Err(dynxtce::RunError::Packet(e)) => format!("error {}", e.kind()),
        Err(e) => panic!("{name}: {e}"),
    }
}

/// Unpacks a command in the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `name`  - The meta-command's path.
/// * `bytes` - The packet, as hex.
///
/// # Returns
///
/// `ok`, or `error`, the kind of the error and its message.
fn unpack(m: &dynxtce::Mission, name: &str, bytes: &str) -> String {
    let cmd = m.meta_command(m.top(), name).unwrap();
    let mut scratch = m.scratch();
    match m.unpack(cmd, &unhex(bytes), &mut scratch) {
        Ok(_) => "ok".into(),
        Err(e @ dynxtce::RunError::Packet(_)) => {
            let dynxtce::RunError::Packet(p) = &e else {
                unreachable!("a Packet error")
            };
            format!("error {}: {}", p.kind(), m.describe(&e))
        }
        Err(e) => panic!("{name}: {e}"),
    }
}

/// Reads a document, which must be refused as unsupported.
///
/// # Arguments
///
/// * `text` - The document.
/// * `opts` - How to read it.
///
/// # Returns
///
/// Why, as the command line words it.
///
/// # Panics
///
/// If it is read, or refused otherwise than as unsupported.
fn refused(text: &str, opts: &Options) -> String {
    match try_compile_with(&[text], opts) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but should be refused"),
    }
}

/// The options of Yamcs's reading.
///
/// # Returns
///
/// This version's defaults, with [`OTHERS`] and [`YAMCS`].
fn yamcs() -> Options {
    Options {
        resolve: vec![OTHERS],
        matching: vec![YAMCS],
        current: true,
        ..Options::default()
    }
}

/// A document of a parameter `Q`, of one meta-command `C`, of 8-bit
/// arguments `k` and `v`, and of what `more` adds to its MetaCommandSet.
///
/// # Arguments
///
/// * `entries` - C's entries.
/// * `more`    - More meta-commands; nothing for none.
///
/// # Returns
///
/// The document.
fn command_doc(entries: &str, more: &str) -> String {
    mission(
        r#"<ParameterTypeSet><IntegerParameterType name="P8"
             signed="false"><IntegerDataEncoding sizeInBits="8"/>
           </IntegerParameterType></ParameterTypeSet>
           <ParameterSet><Parameter name="Q" parameterTypeRef="P8"/>
           </ParameterSet>"#,
        &format!(
            r#"<ArgumentTypeSet>
                 <IntegerArgumentType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerArgumentType>
               </ArgumentTypeSet>
               <MetaCommandSet>{}{more}</MetaCommandSet>"#,
            command(
                "C",
                r#"<Argument name="k" argumentTypeRef="U8"/>
                   <Argument name="v" argumentTypeRef="U8"/>"#,
                entries,
            )
        ),
    )
}

/// An IncludeCondition comparing argument `k` with 1.
const K_IS_ONE: &str = r#"<IncludeCondition><Comparison value="1">
    <ArgumentInstanceRef argumentRef="k"/></Comparison></IncludeCondition>"#;

#[test]
fn the_default_refuses_it_naming_the_point() {
    let got = refused(&doc(), &Options::current(OTHERS));
    for part in [
        "meta-command /Un/Set: entry 1, an ArgumentRefEntry: its \
         IncludeCondition compares argument 'Mode', which no entry of the \
         command places",
        "(undefined 171)",
        "--resolve-open condition-unplaced-argument:reject rejects it",
        "its other resolution, argument-value",
        "--match-implementation condition-unplaced-argument:yamcs",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    assert!(!got.contains("not decoded before it"), "{got}");
    // tcs-xtce 0 refused it as unsupported, which the pin still does.
    let pinned = refused(
        &doc(),
        &Options::current(
            "condition-unplaced-argument:tcsxtce-0,\
             argument-no-value:zero,fixed-value-check:ignore",
        ),
    );
    assert!(pinned.contains("(undefined 171)"), "{pinned}");
}

#[test]
fn a_condition_on_a_placed_argument_is_read_as_before() {
    // Plain's condition compares Count, which its first entry places.
    for (flags, matching) in [(GIVEN, ""), (OTHERS, YAMCS)] {
        let m = runtime(flags, matching);
        assert_eq!(
            pack(&m, "/Un/Plain", &[("Count", 3), ("Value", 9)]),
            "0309"
        );
        assert_eq!(unpack(&m, "/Un/Plain", "0309"), "ok");
        assert_eq!(pack(&m, "/Un/Plain", &[("Count", 1)]), "01");
    }
}

#[test]
fn the_run_time_codec_builds_with_the_value_given_but_does_not_decode() {
    let m = runtime(GIVEN, "");
    let set = "/Un/Set";
    assert_eq!(pack(&m, set, &[("Mode", 2), ("Payload", 7)]), "07");
    assert_eq!(pack(&m, set, &[("Mode", 1)]), "");
    assert_eq!(
        pack(&m, set, &[("Mode", 1), ("Payload", 7)]),
        "error Excluded"
    );
    let got = unpack(&m, set, "07");
    assert!(got.starts_with("error Undecodable: /Un/Set"), "{got}");
    assert!(got.contains("Mode == 2"), "{got}");
    assert!(got.contains("condition-unplaced-argument:argument-value"));
    let mark = "/Un/Mark";
    assert_eq!(pack(&m, mark, &[("Mode", 1), ("Level", 5)]), "aa05");
    assert_eq!(pack(&m, mark, &[("Mode", 2)]), "");
    // With no value given, Mode is sent as zero would be: the condition
    // compares zero (argument-no-value:zero).
    assert_eq!(pack(&m, mark, &[]), "");
    let got = unpack(&m, mark, "aa05");
    assert!(got.starts_with("error Undecodable: /Un/Mark"), "{got}");
}

#[test]
fn the_generated_rust_builds_with_the_value_given_but_does_not_decode() {
    let p = unpl::Set {
        payload: Some(7),
        mode: 2,
    };
    assert_eq!(p.to_bytes().unwrap(), unhex("07"));
    let p = unpl::Set {
        payload: None,
        mode: 1,
    };
    assert_eq!(p.to_bytes().unwrap(), unhex(""));
    let p = unpl::Set {
        payload: Some(7),
        mode: 1,
    };
    assert_eq!(p.to_bytes().unwrap_err().kind(), "Excluded");
    let e = unpl::Set::decode(&unhex("07")).unwrap_err();
    assert_eq!(e.kind(), "Undecodable");
    assert_eq!(e.names(), ("/Un/Set", "/Un/Set#Mode == 2"));
    let p = unpl::Mark {
        mode: 1,
        level: Some(5),
    };
    assert_eq!(p.to_bytes().unwrap(), unhex("aa05"));
    let p = unpl::Mark {
        mode: 2,
        level: None,
    };
    assert_eq!(p.to_bytes().unwrap(), unhex(""));
    assert_eq!(
        unpl::Mark::decode(&unhex("aa05")).unwrap_err().kind(),
        "Undecodable"
    );
}

#[test]
fn the_generated_python_builds_with_the_value_given_but_does_not_decode() {
    let script = r#"import sat
pk = sat.pk
def attempt(f):
    try:
        return f()
    except pk.PacketError as e:
        return "error " + e.kind
print(attempt(lambda: sat.Set(payload=7, mode=2).to_bytes().hex()))
print(attempt(lambda: sat.Set(mode=1).to_bytes().hex()))
print(attempt(lambda: sat.Set(payload=7, mode=1).to_bytes().hex()))
print(attempt(lambda: sat.Set.decode(bytes.fromhex("07"))))
print(attempt(lambda: sat.Mark(mode=1, level=5).to_bytes().hex()))
print(attempt(lambda: sat.Mark.decode(bytes.fromhex("aa05"))))
print(attempt(lambda: sat.GateOn(pay=7).to_bytes().hex()))
print(attempt(lambda: sat.GateOn.decode(bytes.fromhex("07"))))
print(attempt(lambda: sat.Tail(hk=1, hv=9).to_bytes().hex()))
print(attempt(lambda: sat.Tail(hk=0).to_bytes().hex()))
print(attempt(lambda: sat.Tail.decode(bytes.fromhex("0901"))))
"#;
    let m = compile_with(&[&doc()], &Options::current(GIVEN));
    let code = python::emit(&m, "unplaced-argument.xtce").unwrap();
    let Some(out) = run_python(&code, script) else {
        return;
    };
    let want = [
        "07",
        "",
        "error Excluded",
        "error Undecodable",
        "aa05",
        "error Undecodable",
        "07",
        "error Undecodable",
        "0901",
        "00",
        "error Undecodable",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

#[test]
fn the_generated_c_builds_with_the_value_given_but_does_not_decode() {
    let m = compile_with(&[&doc()], &Options::current(GIVEN));
    let code = c::emit(&m, "unplaced-argument.xtce", Some("sat_")).unwrap();
    let main = r#"
static void set(int mode, int payload)
{
	sat_Set p = {0};
	uint8_t buf[8];
	size_t len = 0;
	xtce_pk_error err;
	p.mode = (uint8_t)mode;
	p.has_payload = payload >= 0;
	p.payload = (uint8_t)(payload >= 0 ? payload : 0);
	int rc = sat_Set_encode(&p, buf, sizeof buf, &len, &err);
	printf("%s", xtce_pk_error_kind(rc));
	for (size_t i = 0; i < len; i++)
		printf(" %02x", buf[i]);
	printf("\n");
}

int main(void)
{
	static const uint8_t sent[] = {7};
	sat_Set back;
	xtce_pk_error err;
	set(2, 7);
	set(1, -1);
	set(1, 7);
	printf("%s\n", xtce_pk_error_kind(sat_Set_decode(&back, sent,
		sizeof sent, &err)));
	sat_GateOn on = {0};
	sat_GateOn on_back;
	uint8_t buf[8];
	size_t len = 0;
	on.has_pay = 1;
	on.pay = 7;
	printf("%s", xtce_pk_error_kind(sat_GateOn_encode(&on, buf,
		sizeof buf, &len, &err)));
	for (size_t i = 0; i < len; i++)
		printf(" %02x", buf[i]);
	printf("\n");
	printf("%s\n", xtce_pk_error_kind(sat_GateOn_decode(&on_back, sent,
		sizeof sent, &err)));
	sat_Tail tail = {0};
	tail.hk = 1;
	tail.has_hv = 1;
	tail.hv = 9;
	printf("%s", xtce_pk_error_kind(sat_Tail_encode(&tail, buf,
		sizeof buf, &len, &err)));
	for (size_t i = 0; i < len; i++)
		printf(" %02x", buf[i]);
	printf("\n");
	return 0;
}
"#;
    let Some(out) = run_c(&code, main) else {
        return;
    };
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            "Ok 07",
            "Ok",
            "Excluded",
            "Undecodable",
            "Ok 07",
            "Undecodable",
            "Ok 09 01"
        ]
    );
}

#[test]
fn yamcs_leaves_the_condition_out_and_warns() {
    let m = compile_with(&[&doc()], &yamcs());
    let w = &m.warnings;
    let entries = [
        ("meta-command /Un/Set: entry 1, an ArgumentRefEntry", "Mode"),
        ("meta-command /Un/Mark: entry 1, a FixedValueEntry", "Mode"),
        (
            "meta-command /Un/Mark: entry 2, an ArgumentRefEntry",
            "Mode",
        ),
        ("meta-command /Un/Gate: entry 1, an ArgumentRefEntry", "Sel"),
        ("meta-command /Un/Head: entry 1, an ArgumentRefEntry", "Hk"),
    ];
    assert_eq!(w.len(), entries.len(), "{w:?}");
    for (w, (entry, arg)) in w.iter().zip(entries) {
        assert!(w.starts_with(entry), "{w}");
        assert!(w.contains(&format!("compares argument '{arg}'")), "{w}");
        assert!(w.contains(&format!("--match-implementation {YAMCS}")));
        assert!(w.contains("(undefined 171)"), "{w}");
    }
    let rt = runtime(OTHERS, YAMCS);
    // Each entry is always there, and the command decodes.
    assert_eq!(pack(&rt, "/Un/Set", &[("Payload", 7)]), "07");
    assert_eq!(unpack(&rt, "/Un/Set", "07"), "ok");
    assert_eq!(pack(&rt, "/Un/Mark", &[("Level", 5)]), "aa05");
    assert_eq!(unpack(&rt, "/Un/Mark", "aa05"), "ok");
    let code = python::emit(&m, "unplaced-argument.xtce").unwrap();
    let script = r#"import sat
print(sat.Set(payload=7).to_bytes().hex())
print(sat.Mark.decode(bytes.fromhex("aa05")).level)
"#;
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out.lines().collect::<Vec<_>>(), ["07", "5"]);
    }
}

#[test]
fn yamcs_refuses_the_condition_of_other_entries() {
    // Yamcs reads the IncludeCondition of a ParameterRefEntry in a
    // command, which it doesn't leave out.
    let entries = format!(
        r#"<ParameterRefEntry parameterRef="Q">{K_IS_ONE}</ParameterRefEntry>"#
    );
    let got = refused(&command_doc(&entries, ""), &yamcs());
    for part in [
        "entry 1, a ParameterRefEntry: its IncludeCondition compares \
         argument 'k', which no entry of the command places",
        "leaves out only the condition of an ArgumentRefEntry or a \
         FixedValueEntry",
        "--resolve-open condition-unplaced-argument:argument-value",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
}

#[test]
fn the_point_and_yamcs_cannot_both_be_given() {
    let mut r =
        Resolutions::parse(["condition-unplaced-argument:reject"]).unwrap();
    let e = r.match_implementations([YAMCS]).unwrap_err();
    assert!(e.to_string().contains("too: give it to one of them"), "{e}");
    let mut r = Resolutions::default();
    r.match_implementations([YAMCS]).unwrap();
    assert_eq!(r.departs(TAG), Some("include-entry"));
}

#[test]
fn an_argument_placed_after_the_condition_is_no_part_of_it() {
    // k's entry comes after the condition: contradictory 79's
    // forward-condition, not this point, under every reading of it.
    let entries = format!(
        r#"<ArgumentRefEntry argumentRef="v">{K_IS_ONE}</ArgumentRefEntry>
           <ArgumentRefEntry argumentRef="k"/>"#
    );
    let text = command_doc(&entries, "");
    let mut yamcs = yamcs();
    yamcs.resolve = vec![OTHERS_NO_FORWARD];
    for opts in [
        Options::current(OTHERS_NO_FORWARD),
        Options::current(GIVEN_NO_FORWARD),
        yamcs,
    ] {
        let got = refused(&text, &opts);
        assert!(got.contains("(contradictory 79)"), "{got}");
        assert!(!got.contains("undefined 171"), "{got}");
    }
}

/// A meta-command D, derived from C, that assigns C's argument k the
/// value `k`, and lays out nothing of its own.
///
/// # Arguments
///
/// * `k` - The value assigned.
///
/// # Returns
///
/// The meta-command, as XML.
fn assigning(k: u8) -> String {
    format!(
        r#"<MetaCommand name="D{k}"><BaseMetaCommand metaCommandRef="C">
        <ArgumentAssignmentList><ArgumentAssignment argumentName="k"
        argumentValue="{k}"/></ArgumentAssignmentList></BaseMetaCommand>
        <CommandContainer name="DC{k}"><EntryList/>
        <BaseContainer containerRef="CC"/></CommandContainer>
        </MetaCommand>"#
    )
}

#[test]
fn argument_value_compares_the_value_an_assignment_gives() {
    // D1 and D0 assign k, which C's condition compares and no entry
    // places: the condition compares the value assigned, and decoding
    // still fails, as the packet never holds k.
    let entries = format!(
        r#"<ArgumentRefEntry argumentRef="v">{K_IS_ONE}</ArgumentRefEntry>"#
    );
    let r = Resolutions::parse(GIVEN.split(',')).unwrap();
    let read = |k: u8| {
        let text = command_doc(&entries, &assigning(k));
        dynxtce::Mission::read_from_with([("d.xtce", text.as_bytes())], &r)
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let m = read(1);
    assert_eq!(pack(&m, "/Sat/D1", &[("v", 9)]), "09");
    // The error names C, whose condition compares k.
    let got = unpack(&m, "/Sat/D1", "09");
    assert!(got.starts_with("error Undecodable: /Sat/C"), "{got}");
    let m = read(0);
    assert_eq!(pack(&m, "/Sat/D0", &[]), "");
    assert_eq!(pack(&m, "/Sat/D0", &[("v", 9)]), "error Excluded");
    let got = unpack(&m, "/Sat/D0", "");
    assert!(got.starts_with("error Undecodable: /Sat/C"), "{got}");
}

#[test]
fn siblings_assigning_such_an_argument_are_undefined_36() {
    // No entry holds k, so nothing in a packet tells D1 from D0: which
    // one a packet of C is stays undefined 36's, refused by default.
    let entries = format!(
        r#"<ArgumentRefEntry argumentRef="v">{K_IS_ONE}</ArgumentRefEntry>"#
    );
    let more = format!("{}{}", assigning(1), assigning(0));
    let got = refused(&command_doc(&entries, &more), &Options::current(GIVEN));
    assert!(got.contains("(undefined 36)"), "{got}");
}

#[test]
fn an_assigned_argument_no_entry_places_is_fixed_in_the_mission() {
    // GateOn assigns Sel, which Gate's condition compares and no entry
    // places.
    let m = runtime(GIVEN, "");
    assert_eq!(pack(&m, "/Un/GateOn", &[("Pay", 7)]), "07");
    assert_eq!(pack(&m, "/Un/GateOn", &[]), "00");
    // The error names Gate, whose condition compares Sel.
    let got = unpack(&m, "/Un/GateOn", "07");
    assert!(got.starts_with("error Undecodable: /Un/Gate "), "{got}");
    assert!(got.contains("/Un/Gate#Sel == 1"), "{got}");
    // The generated Rust has no field Sel.
    let p = unpl::GateOn { pay: Some(7) };
    assert_eq!(p.to_bytes().unwrap(), unhex("07"));
    let e = unpl::GateOn::decode(&unhex("07")).unwrap_err();
    assert_eq!(e.kind(), "Undecodable");
}

/// A meta-command D, derived from C, that places C's argument k in an
/// entry of its own, as `entry` lays it out.
///
/// # Arguments
///
/// * `entry` - D's entries.
///
/// # Returns
///
/// The meta-command, as XML.
fn placing(entry: &str) -> String {
    format!(
        r#"<MetaCommand name="D"><BaseMetaCommand metaCommandRef="C"/>
        <CommandContainer name="DC"><EntryList>{entry}</EntryList>
        <BaseContainer containerRef="CC"/></CommandContainer>
        </MetaCommand>"#
    )
}

#[test]
fn a_derived_command_placing_such_an_argument_is_contradictory_79() {
    // C alone is undefined 171's; D, judged by its own packet, places k
    // after C's condition.
    let entries = format!(
        r#"<ArgumentRefEntry argumentRef="v">{K_IS_ONE}</ArgumentRefEntry>"#
    );
    let text = command_doc(
        &entries,
        &placing(r#"<ArgumentRefEntry argumentRef="k"/>"#),
    );
    let got = refused(&text, &Options::current(GIVEN_NO_FORWARD));
    for part in [
        "meta-command /Sat/D: it places argument 'k', which an \
         IncludeCondition of a base meta-command compares, after the \
         condition",
        "(contradictory 79)",
        "--resolve-open forward-condition:reject rejects it",
        "given-value",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    let r = Resolutions::parse(GIVEN.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with([("d.xtce", text.as_bytes())], &r)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pack(&m, "/Sat/C", &[("k", 1), ("v", 9)]), "09");
    assert_eq!(pack(&m, "/Sat/D", &[("k", 1), ("v", 9)]), "0901");
    assert_eq!(pack(&m, "/Sat/D", &[("k", 0)]), "00");
    assert_eq!(pack(&m, "/Sat/D", &[("k", 0), ("v", 9)]), "error Excluded");
    let got = unpack(&m, "/Sat/D", "0901");
    assert!(got.starts_with("error "), "{got}");
}

#[test]
fn given_value_refuses_a_derived_entry_that_is_repeated() {
    // D's entry for k is repeated: given-value compares the value given
    // only where the entry holds the argument whole and once.
    let entries = format!(
        r#"<ArgumentRefEntry argumentRef="v">{K_IS_ONE}</ArgumentRefEntry>"#
    );
    let repeated = r#"<ArgumentRefEntry argumentRef="k"><RepeatEntry>
        <Count><FixedValue>2</FixedValue></Count></RepeatEntry>
        </ArgumentRefEntry>"#;
    let text = command_doc(&entries, &placing(repeated));
    let opts = Options {
        resolve: vec![GIVEN, "repeat-count:count-all,repeat-encode:each-copy"],
        current: true,
        ..Options::default()
    };
    let got = refused(&text, &opts);
    for part in [
        "meta-command /Sat/D: it places argument 'k', which an \
         IncludeCondition of a base meta-command compares",
        "(contradictory 79)",
        "holds it whole and once",
        "give 'k' such an entry",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
}

#[test]
fn the_mission_judges_tail_by_its_own_packet() {
    let m = runtime(GIVEN, "");
    assert_eq!(pack(&m, "/Un/Head", &[("Hk", 1), ("Hv", 9)]), "09");
    assert_eq!(pack(&m, "/Un/Tail", &[("Hk", 1), ("Hv", 9)]), "0901");
    assert_eq!(pack(&m, "/Un/Tail", &[("Hk", 0)]), "00");
    let p = unpl::Tail { hv: Some(9), hk: 1 };
    assert_eq!(p.to_bytes().unwrap(), unhex("0901"));
    let p = unpl::Tail { hv: None, hk: 0 };
    assert_eq!(p.to_bytes().unwrap(), unhex("00"));
}

#[test]
fn a_derived_command_inherits_the_value_given() {
    // D extends C and places only w after it: the program gives D's k too.
    let more = r#"<MetaCommand name="D">
        <BaseMetaCommand metaCommandRef="C"/>
        <ArgumentList><Argument name="w" argumentTypeRef="U8"/>
        </ArgumentList>
        <CommandContainer name="DC"><EntryList><ArgumentRefEntry
        argumentRef="w"/></EntryList>
        <BaseContainer containerRef="CC"/></CommandContainer>
        </MetaCommand>"#;
    let entries = format!(
        r#"<ArgumentRefEntry argumentRef="v">{K_IS_ONE}</ArgumentRefEntry>"#
    );
    let text = command_doc(&entries, more);
    let mut r = Resolutions::parse(GIVEN.split(',')).unwrap();
    r.set("base-assignments", "optional").unwrap();
    let m = dynxtce::Mission::read_from_with([("d.xtce", text.as_bytes())], &r)
        .unwrap_or_else(|e| panic!("{e}"));
    let d = "/Sat/D";
    assert_eq!(pack(&m, d, &[("k", 1), ("v", 9), ("w", 4)]), "0904");
    assert_eq!(pack(&m, d, &[("k", 0), ("w", 4)]), "04");
    let cmd = m.meta_command(m.top(), d).unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(cmd, &unhex("0904"), &mut scratch);
    assert!(
        matches!(&got, Err(dynxtce::RunError::Packet(p))
            if p.kind() == "Undecodable"),
        "{got:?}"
    );
}

#[test]
fn a_discrete_lookup_on_such_an_argument_is_no_part_of_it() {
    // A size from a DiscreteLookup that compares k, which no entry
    // places, is refused as before under every reading of the point,
    // which covers IncludeConditions only.
    let tc = format!(
        r#"<ArgumentTypeSet>
             <IntegerArgumentType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
             </IntegerArgumentType>
             <BinaryArgumentType name="B"><BinaryDataEncoding><SizeInBits>
               <DiscreteLookupList defaultValue="16">
                 <DiscreteLookup value="8"><Comparison value="1">
                   <ArgumentInstanceRef argumentRef="k"/></Comparison>
                 </DiscreteLookup>
               </DiscreteLookupList>
             </SizeInBits></BinaryDataEncoding></BinaryArgumentType>
           </ArgumentTypeSet>
           <MetaCommandSet>{}</MetaCommandSet>"#,
        command(
            "C",
            r#"<Argument name="k" argumentTypeRef="U8"/>
               <Argument name="v" argumentTypeRef="B"/>"#,
            r#"<ArgumentRefEntry argumentRef="v"/>"#,
        )
    );
    let text = mission("", &tc);
    for opts in [Options::current(OTHERS), Options::current(GIVEN), yamcs()] {
        let got = refused(&text, &opts);
        assert!(
            got.contains("criterion on /Sat/C#k, which is not decoded"),
            "{got}"
        );
        assert!(!got.contains("undefined 171"), "{got}");
    }
}
