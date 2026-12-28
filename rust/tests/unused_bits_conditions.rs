//! Tests of `--resolve-open unused-bits:reject` (undefined 6) on packets
//! with conditional entries: a packet is refused only where some way of
//! including its entries -- each IncludeCondition holding or failing --
//! may leave a bit no entry occupies. An entry under an IncludeCondition
//! placed by a location at exactly the bit it would take anyway, after
//! the entry before it, with nothing after it, leaves no such bit whether
//! the condition holds or fails, and is not refused: the shapes of the
//! conformance suite's interaction-commands-09, -19, -23, -27 and -37,
//! which tcs-xtce refused before (known fault 21). Gaps that a
//! condition's holding, or its failing, does leave are still refused.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, mission, try_compile_with, Options};

/// The readings every document here is read with besides `unused-bits`,
/// which keeps its default, reject: a FixedValueEntry isn't checked when
/// decoding (undefined 10), a command whose meta-command has a base but
/// whose container names no BaseContainer sends its own entries alone
/// (contradictory 25), and an argument given no value is sent as zero
/// (undefined 37).
const READINGS: &str = "fixed-value-check:ignore,\
                        command-container-base:no-extend,\
                        argument-no-value:zero";

/// [`READINGS`], with an entry placed back over bits already placed
/// overwriting them (undefined 8), which a location from the container's
/// start under a condition may do, for the documents that leave a gap.
const GAP_READINGS: &str = "fixed-value-check:ignore,\
                            command-container-base:no-extend,\
                            argument-no-value:zero,overlap:overwrite";

/// A document of meta-commands, with the argument types U8, an unsigned
/// byte; AG, an aggregate of one U8 member m; and AT, an array of two U8;
/// the parameters P, an unsigned byte, and H, an unsigned byte that is
/// a1 unless given; and the command container Hdr, of H alone.
///
/// # Arguments
///
/// * `commands` - The MetaCommands' XML.
///
/// # Returns
///
/// The document.
fn doc(commands: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ParameterTypeSet>
                 <IntegerParameterType name="P8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType>
                 <IntegerParameterType name="H8" signed="false"
                     initialValue="161">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType>
               </ParameterTypeSet>
               <ParameterSet>
                 <Parameter name="P" parameterTypeRef="P8"/>
                 <Parameter name="H" parameterTypeRef="H8"/>
               </ParameterSet>
               <ArgumentTypeSet>
                 <IntegerArgumentType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerArgumentType>
                 <AggregateArgumentType name="AG"><MemberList>
                   <Member name="m" typeRef="U8"/></MemberList>
                 </AggregateArgumentType>
                 <ArrayArgumentType name="AT" arrayTypeRef="U8">
                   <DimensionList><Dimension>
                     <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
                     <EndingIndex><FixedValue>1</FixedValue></EndingIndex>
                   </Dimension></DimensionList>
                 </ArrayArgumentType>
               </ArgumentTypeSet>
               <MetaCommandSet>{commands}</MetaCommandSet>
               <CommandContainerSet>
                 <CommandContainer name="Hdr"><EntryList>
                   <ParameterRefEntry parameterRef="H"/>
                 </EntryList></CommandContainer>
               </CommandContainerSet>"#
        ),
    )
}

/// The ArgumentList of the argument K, an unsigned byte that is 0 unless
/// given, and of others, each an argument of a type that is 0 unless
/// given; an AT has no initialValue, which an entry of part of it would
/// leave open (undefined 66), and is sent as zero unless given.
///
/// # Arguments
///
/// * `others` - Each other argument's name and type: U8, AG or AT.
///
/// # Returns
///
/// The ArgumentList's XML.
fn args(others: &[(&str, &str)]) -> String {
    let mut out = String::from(
        r#"<ArgumentList><Argument name="K" argumentTypeRef="U8"
             initialValue="0"/>"#,
    );
    for (name, ty) in others {
        let initial = match *ty {
            "AG" => r#" initialValue="{&quot;m&quot;: 0}""#,
            "AT" => "",
            _ => r#" initialValue="0""#,
        };
        out += &format!(
            r#"<Argument name="{name}" argumentTypeRef="{ty}"{initial}/>"#
        );
    }
    out + "</ArgumentList>"
}

/// An entry placed from its container's start, under the condition that
/// K is a value.
///
/// # Arguments
///
/// * `element` - The entry's element: ArgumentRefEntry, or
///               ArrayArgumentRefEntry for the first element of the
///               array argument named.
/// * `arg`     - The argument it holds.
/// * `at`      - Where it is placed, in bits from the container's start.
/// * `k`       - The value of K under which it is included.
///
/// # Returns
///
/// The entry's XML.
fn placed_if(element: &str, arg: &str, at: u32, k: u32) -> String {
    let subset = if element == "ArrayArgumentRefEntry" {
        r#"<DimensionList><Dimension>
             <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
             <EndingIndex><FixedValue>0</FixedValue></EndingIndex>
           </Dimension></DimensionList>"#
    } else {
        ""
    };
    format!(
        r#"<{element} argumentRef="{arg}">
             <LocationInContainerInBits referenceLocation="containerStart">
               <FixedValue>{at}</FixedValue>
             </LocationInContainerInBits>
             <IncludeCondition><Comparison value="{k}">
               <ArgumentInstanceRef argumentRef="K"/>
             </Comparison></IncludeCondition>{subset}
           </{element}>"#
    )
}

/// A meta-command with its container.
///
/// # Arguments
///
/// * `name`    - The MetaCommand's name; its container is `name` + `C`.
/// * `base`    - Its BaseMetaCommand's XML, or "" for none.
/// * `args`    - Its ArgumentList's XML, or "".
/// * `entries` - Its container's entries.
/// * `bc`      - The container its container extends, or "" for none.
///
/// # Returns
///
/// The MetaCommand's XML.
fn meta(name: &str, base: &str, args: &str, entries: &str, bc: &str) -> String {
    let bc = if bc.is_empty() {
        String::new()
    } else {
        format!(r#"<BaseContainer containerRef="{bc}"/>"#)
    };
    format!(
        r#"<MetaCommand name="{name}">{base}{args}
             <CommandContainer name="{name}C"><EntryList>{entries}
             </EntryList>{bc}</CommandContainer></MetaCommand>"#
    )
}

/// The meta-commands of the five shapes of the conformance suite's tests
/// that tcs-xtce refused before (known fault 21), each with an entry of
/// X under the condition that K is 1, placed at the bit after K, the last
/// entry before it, with nothing after it:
///
/// * S09: a FixedValueEntry 5a, K, then X, a U8 (interaction-commands-09);
/// * S19: a container extending Hdr, of K, then X, an AG
///   (interaction-commands-19);
/// * S23: a container extending Hdr, of P, K, then the first element of
///   X, an AT (interaction-commands-23);
/// * S27: a command derived from Base, whose container names no
///   BaseContainer, of K, then the first element of X, an AT
///   (interaction-commands-27);
/// * S37: a command derived from Mid, itself derived from Base, whose
///   container names no BaseContainer, of P, K, then X, a U8
///   (interaction-commands-37).
///
/// # Returns
///
/// The MetaCommands' XML.
fn suite_shapes() -> String {
    let op = r#"<ArgumentList><Argument name="op" argumentTypeRef="U8"/>
                </ArgumentList>"#;
    let assign = |base: &str, arg: &str, v: u32| {
        format!(
            r#"<BaseMetaCommand metaCommandRef="{base}">
                 <ArgumentAssignmentList><ArgumentAssignment
                   argumentName="{arg}" argumentValue="{v}"/>
                 </ArgumentAssignmentList></BaseMetaCommand>"#
        )
    };
    let k = r#"<ArgumentRefEntry argumentRef="K"/>"#;
    let p = r#"<ParameterRefEntry parameterRef="P"/>"#;
    let mark = r#"<FixedValueEntry binaryValue="5a" sizeInBits="8"/>"#;
    let sub = r#"<ArgumentList><Argument name="sub" argumentTypeRef="U8"/>
                 </ArgumentList>"#;
    [
        meta(
            "S09",
            "",
            &args(&[("X", "U8")]),
            &format!("{mark}{k}{}", placed_if("ArgumentRefEntry", "X", 16, 1)),
            "",
        ),
        meta(
            "S19",
            "",
            &args(&[("X", "AG")]),
            &format!("{k}{}", placed_if("ArgumentRefEntry", "X", 16, 1)),
            "Hdr",
        ),
        meta(
            "S23",
            "",
            &args(&[("X", "AT")]),
            &format!(
                "{p}{k}{}",
                placed_if("ArrayArgumentRefEntry", "X", 24, 1)
            ),
            "Hdr",
        ),
        meta(
            "Base",
            "",
            op,
            r#"<ArgumentRefEntry argumentRef="op"/>"#,
            "",
        ),
        meta(
            "S27",
            &assign("Base", "op", 10),
            &args(&[("X", "AT")]),
            &format!("{k}{}", placed_if("ArrayArgumentRefEntry", "X", 8, 1)),
            "",
        ),
        meta(
            "Mid",
            &assign("Base", "op", 10),
            sub,
            r#"<ArgumentRefEntry argumentRef="sub"/>"#,
            "BaseC",
        ),
        meta(
            "S37",
            &assign("Mid", "sub", 11),
            &args(&[("X", "U8")]),
            &format!("{p}{k}{}", placed_if("ArgumentRefEntry", "X", 16, 1)),
            "",
        ),
    ]
    .concat()
}

/// Reads a document into the run-time codec with [`READINGS`].
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The mission.
fn runtime(text: &str) -> dynxtce::Mission {
    let r = Resolutions::parse(READINGS.split(',')).unwrap();
    dynxtce::Mission::read_from_with([("doc.xtce", text.as_bytes())], &r)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Packs a command in the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The meta-command's path.
/// * `args` - Each argument given, other than its initialValue, and its
///            value.
///
/// # Returns
///
/// The bytes, as hex.
fn pack(m: &dynxtce::Mission, name: &str, args: &[(&str, i128)]) -> String {
    let cmd = m.meta_command(m.top(), name).unwrap();
    let mut store = m.store();
    for (a, v) in args {
        store
            .set(m.argument(cmd, a).unwrap(), Datum::Int(*v))
            .unwrap();
    }
    let mut out = Buffer::with_capacity(8);
    let bytes = m
        .pack(cmd, &store, &mut out)
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}

/// Checks that a document is refused under unused-bits:reject, read with
/// [`GAP_READINGS`], and gives why.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// What the refusal says.
///
/// # Panics
///
/// If it compiles, or fails other than as unsupported.
fn refused(text: &str) -> String {
    match try_compile_with(&[text], &Options::current(GAP_READINGS)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled, but should be refused"),
    }
}

/// Checks that a refusal is unused-bits' for a gap a location may leave.
///
/// # Arguments
///
/// * `got` - The refusal.
fn says_gap(got: &str) {
    assert!(got.contains("a gap a location may leave"), "{got}");
    assert!(got.contains("--resolve-open unused-bits:reject"), "{got}");
}

#[test]
fn the_suite_shapes_are_taken_under_reject() {
    // Known fault 21: each was refused as one that may leave a gap.
    let text = doc(&suite_shapes());
    compile_with(&[&text], &Options::current(READINGS));
    let m = runtime(&text);
    // X is left out where K isn't 1, and follows K where it is.
    assert_eq!(pack(&m, "/Sat/S09", &[]), "5a00");
    assert_eq!(pack(&m, "/Sat/S09", &[("K", 1), ("X", 7)]), "5a0107");
    assert_eq!(pack(&m, "/Sat/S19", &[]), "a100");
    assert_eq!(pack(&m, "/Sat/S27", &[]), "00");
}

#[test]
fn conditions_that_fill_every_combination_are_taken() {
    // X at the bit after K when K is 1, then Y after whatever came last
    // when K is 2: each of the four combinations is K, then X, Y, both or
    // neither, with no gap.
    let y = r#"<ArgumentRefEntry argumentRef="Y"><IncludeCondition>
                 <Comparison value="2">
                   <ArgumentInstanceRef argumentRef="K"/>
                 </Comparison></IncludeCondition></ArgumentRefEntry>"#;
    let text = doc(&meta(
        "C",
        "",
        &args(&[("X", "U8"), ("Y", "U8")]),
        &format!(
            r#"<ArgumentRefEntry argumentRef="K"/>{}{y}"#,
            placed_if("ArgumentRefEntry", "X", 8, 1)
        ),
        "",
    ));
    compile_with(&[&text], &Options::current(READINGS));
    let m = runtime(&text);
    assert_eq!(pack(&m, "/Sat/C", &[]), "00");
    assert_eq!(pack(&m, "/Sat/C", &[("K", 1), ("X", 5)]), "0105");
    assert_eq!(pack(&m, "/Sat/C", &[("K", 2), ("Y", 6)]), "0206");
}

#[test]
fn a_gap_a_holding_condition_leaves_is_refused() {
    // X at bit 24 when K is 1, after K, which ends at bit 8: bits 8 to 24
    // are left over when it holds.
    let text = doc(&meta(
        "C",
        "",
        &args(&[("X", "U8")]),
        &format!(
            r#"<ArgumentRefEntry argumentRef="K"/>{}"#,
            placed_if("ArgumentRefEntry", "X", 24, 1)
        ),
        "",
    ));
    says_gap(&refused(&text));
}

#[test]
fn a_gap_a_failing_condition_leaves_is_refused() {
    // X at bit 8 when K is 1, then Y at bit 16 always: bits 8 to 16 are
    // left over when it fails.
    let y = r#"<ArgumentRefEntry argumentRef="Y">
                 <LocationInContainerInBits referenceLocation="containerStart">
                   <FixedValue>16</FixedValue>
                 </LocationInContainerInBits></ArgumentRefEntry>"#;
    let text = doc(&meta(
        "C",
        "",
        &args(&[("X", "U8"), ("Y", "U8")]),
        &format!(
            r#"<ArgumentRefEntry argumentRef="K"/>{}{y}"#,
            placed_if("ArgumentRefEntry", "X", 8, 1)
        ),
        "",
    ));
    says_gap(&refused(&text));
}

#[test]
fn a_gap_one_combination_of_conditions_leaves_is_refused() {
    // X at bit 8 when K is 1, Y at bit 16 when K is 2: where K is 2, Y
    // comes without X, and bits 8 to 16 are left over.
    let text = doc(&meta(
        "C",
        "",
        &args(&[("X", "U8"), ("Y", "U8")]),
        &format!(
            r#"<ArgumentRefEntry argumentRef="K"/>{}{}"#,
            placed_if("ArgumentRefEntry", "X", 8, 1),
            placed_if("ArgumentRefEntry", "Y", 16, 2)
        ),
        "",
    ));
    says_gap(&refused(&text));
}

/// A meta-command C of K, then X at the bit after K when K is 1, then
/// `n` more arguments, each when K is 1: 2 to the power `n + 1` ways of
/// including its conditional entries.
///
/// # Arguments
///
/// * `n` - How many arguments follow X.
///
/// # Returns
///
/// The document.
fn many_conditions(n: usize) -> String {
    let names: Vec<String> = (1..=n).map(|i| format!("Y{i}")).collect();
    let mut others = vec![("X", "U8")];
    others.extend(names.iter().map(|y| (y.as_str(), "U8")));
    let ys: String = names
        .iter()
        .map(|y| {
            format!(
                r#"<ArgumentRefEntry argumentRef="{y}"><IncludeCondition>
                     <Comparison value="1">
                       <ArgumentInstanceRef argumentRef="K"/>
                     </Comparison></IncludeCondition></ArgumentRefEntry>"#
            )
        })
        .collect();
    doc(&meta(
        "C",
        "",
        &args(&others),
        &format!(
            r#"<ArgumentRefEntry argumentRef="K"/>{}{ys}"#,
            placed_if("ArgumentRefEntry", "X", 8, 1)
        ),
        "",
    ))
}

#[test]
fn a_packet_with_4096_ways_of_including_its_entries_is_looked_through() {
    // 12 conditional entries: 4096 ways, each with no gap.
    let text = many_conditions(11);
    compile_with(&[&text], &Options::current(READINGS));
}

#[test]
fn a_packet_with_more_than_4096_ways_is_refused_saying_so() {
    // 13 conditional entries: 8192 ways, more than are looked through,
    // so X's location is taken as one that may leave a gap.
    let got = refused(&many_conditions(12));
    says_gap(&got);
    assert!(
        got.contains(
            "as tcs-xtce looks for later entries that fill such gaps only \
             in a packet with at most 4096 ways of including its \
             conditional entries, and this one has more (see Limitations \
             in the manual)"
        ),
        "{got}"
    );
}
