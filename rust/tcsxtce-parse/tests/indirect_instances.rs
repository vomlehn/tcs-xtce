//! Tests of the values a packet holds after an IndirectParameterRefEntry.
//! A parameter the entry can choose but didn't is no value of the packet
//! (Element Description, CCSDS 660.1-G-2, 4.3.4.8.8): what reads a
//! parameter after the entry reads the value the packet holds, instance 0
//! being the current value (XTCE 1.3 schema, ParameterInstanceRefType;
//! Element Description 5.3.4), and the store gives the parameter the
//! value of the packet's own entry of it. The same holds for any entry the
//! packet may leave out, such as one with an IncludeCondition. The
//! generated code's comparisons are tested in the top crate's
//! `tests/indirect_instances.rs`.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{Datum, Mission, NodeId, SetError, Store};
use tcsxtce_parse::setting::Spelling;
use xtce::{mission, runtime, try_compile_with, Options};

/// The readings that let a comparison read a value the packet may leave
/// out: instance 0 is the value decoded last, a value the packet left
/// out is absent, and an absent value is below every other.
const LAST: &str =
    "instance-zero:last,absent-compare:absent-lowest,left-out-read:absent";

/// A document of 8-bit unsigned parameters G, H, Q, V, X and Y, and
/// one-character strings R and S, which, as selectors of an
/// IndirectParameterRefEntry, can name any of them; with the containers
/// given.
///
/// # Arguments
///
/// * `containers` - The ContainerSet's content.
/// * `more`       - What follows the ContainerSet, such as a MessageSet.
///
/// # Returns
///
/// The XTCE document.
fn doc(containers: &str, more: &str) -> String {
    let params: String = ["G", "H", "Q", "V", "X", "Y"]
        .iter()
        .map(|n| format!(r#"<Parameter name="{n}" parameterTypeRef="U8"/>"#))
        .chain(["R", "S"].iter().map(|n| {
            format!(r#"<Parameter name="{n}" parameterTypeRef="Sel"/>"#)
        }))
        .collect();
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <StringParameterType name="Sel">
                <StringDataEncoding encoding="US-ASCII"><SizeInBits>
                  <Fixed><FixedValue>8</FixedValue></Fixed></SizeInBits>
                </StringDataEncoding></StringParameterType>
            </ParameterTypeSet>
            <ParameterSet>{params}</ParameterSet>
            <ContainerSet>{containers}</ContainerSet>{more}"#
        ),
        "",
    )
}

/// A document whose container P holds the entries given.
///
/// # Arguments
///
/// * `entries` - The entries' XML, in order.
///
/// # Returns
///
/// The XTCE document.
fn packet(entries: &[String]) -> String {
    doc(
        &format!(
            r#"<SequenceContainer name="P"><EntryList>{}
            </EntryList></SequenceContainer>"#,
            entries.concat()
        ),
        "",
    )
}

/// An IndirectParameterRefEntry chosen by a selector.
///
/// # Arguments
///
/// * `by` - The selector's name.
///
/// # Returns
///
/// Its XML.
fn indirect(by: &str) -> String {
    format!(
        r#"<IndirectParameterRefEntry>
          <ParameterInstance parameterRef="{by}"/>
        </IndirectParameterRefEntry>"#
    )
}

/// A ParameterRefEntry.
///
/// # Arguments
///
/// * `name` - The parameter's name.
///
/// # Returns
///
/// Its XML.
fn entry(name: &str) -> String {
    format!(r#"<ParameterRefEntry parameterRef="{name}"/>"#)
}

/// A ParameterRefEntry included where a parameter has a value.
///
/// # Arguments
///
/// * `name`     - The parameter's name.
/// * `when`     - The parameter the IncludeCondition compares.
/// * `instance` - The instance of `when` it compares.
/// * `value`    - The value `when` must have.
///
/// # Returns
///
/// Its XML.
fn entry_when(name: &str, when: &str, instance: i64, value: i64) -> String {
    format!(
        r#"<ParameterRefEntry parameterRef="{name}"><IncludeCondition>
          <Comparison parameterRef="{when}" instance="{instance}"
            value="{value}"/>
        </IncludeCondition></ParameterRefEntry>"#
    )
}

/// The entries H, S, the entry S chooses, then Y where H is 1.
///
/// # Returns
///
/// The entries' XML.
fn y_when_h() -> Vec<String> {
    vec![
        entry("H"),
        entry("S"),
        indirect("S"),
        entry_when("Y", "H", 0, 1),
    ]
}

/// Unpacks a packet of a container, or of one derived from it, and
/// commits it to a store.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The container's name.
/// * `data` - The packet.
///
/// # Returns
///
/// The container or message the packet is, and the store.
///
/// # Errors
///
/// What unpacking said, as text, where the packet can't be unpacked.
fn unpacked(
    m: &Mission,
    name: &str,
    data: &[u8],
) -> Result<(NodeId, Store), String> {
    let c = m.container(m.top(), &format!("/Sat/{name}")).unwrap();
    let mut scratch = m.scratch();
    let node = m
        .classify(c, data, &mut scratch)
        .map_err(|e| e.to_string())?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    Ok((node, store))
}

/// Gives the values of some parameters after a packet: each parameter's
/// in the store, and its entry's in the packet's container.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `name`  - The container's name.
/// * `data`  - The packet.
/// * `names` - The parameters.
///
/// # Returns
///
/// Each as `name=parameter/entry`, a value being its number or `-` for
/// none, joined by spaces.
///
/// # Errors
///
/// What unpacking said, as text, where the packet can't be unpacked.
fn values(
    m: &Mission,
    name: &str,
    data: &[u8],
    names: &[&str],
) -> Result<String, String> {
    let (node, store) = unpacked(m, name, data)?;
    let shown = |d: Option<Datum<'_>>| match d {
        Some(Datum::Int(i)) => i.to_string(),
        Some(d) => format!("{d:?}"),
        None => "-".into(),
    };
    let got: Vec<String> = names
        .iter()
        .map(|n| {
            let p = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            let e = m.entry_slots(node, n).unwrap();
            let e = store.get(e.get(0).unwrap());
            format!("{n}={}/{}", shown(store.get(p)), shown(e))
        })
        .collect();
    Ok(got.join(" "))
}

/// The entries H, S, the entry S chooses, then Q.
///
/// # Returns
///
/// The entries' XML.
fn q_after() -> Vec<String> {
    vec![entry("H"), entry("S"), indirect("S"), entry("Q")]
}

// --- the store -----------------------------------------------------------

#[test]
fn a_choice_not_taken_leaves_the_parameter_its_own_entrys_value() {
    // S names X, and the packet's Q is its own entry's, 0x21, though the
    // indirect entry could have chosen Q.
    let m = runtime(&packet(&q_after()), "");
    let got = values(&m, "P", &[1, b'X', 0x2a, 0x21], &["Q", "X"]);
    assert_eq!(got.unwrap(), "Q=33/33 X=42/42");
}

#[test]
fn the_packets_own_entry_gives_the_parameter_where_it_is_chosen_too() {
    // S names Q, 0x71, and Q's own entry after it holds 0x21, the value
    // the store gives Q, decoded last, as it does where Q isn't chosen.
    let m = runtime(&packet(&q_after()), "");
    let got = values(&m, "P", &[1, b'Q', 0x71, 0x21], &["Q"]);
    assert_eq!(got.unwrap(), "Q=33/33");
    // Where its own entry comes first, the chosen one, decoded last, is
    // instance 0 under instance-zero:last, which the tcsxtce-0 pin
    // gives, and the store keeps it (Q-328-6).
    let entries = [entry("H"), entry("Q"), entry("S"), indirect("S")];
    let m = runtime(&packet(&entries), "");
    let got = values(&m, "P", &[1, 0x21, b'Q', 0x71], &["Q"]);
    assert_eq!(got.unwrap(), "Q=113/113");
}

#[test]
fn a_parameter_a_choice_could_hold_packs_from_its_own_value() {
    // The program gives Q, which the indirect entry doesn't choose; its
    // own entry sends it.
    let m = runtime(&packet(&q_after()), "");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    let given = [
        ("H", Datum::Int(1)),
        ("S", Datum::Str("X")),
        ("X", Datum::Int(0x2a)),
        ("Q", Datum::Int(0x21)),
    ];
    for (name, d) in given {
        let s = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
        store.set(s, d).unwrap();
    }
    let mut out = Buffer::with_capacity(16);
    let got = m.pack(p, &store, &mut out).map(|b| b.to_vec());
    let want = vec![1, b'X', 0x2a, 0x21];
    assert_eq!(got.map_err(|e| m.describe(&e)), Ok(want));
}

/// Abstract container A of H and V, and C, derived from it where H is 1,
/// holding S, then the parameter S names, `copies` times.
///
/// # Arguments
///
/// * `copies` - How many copies of the chosen parameter, 1 for no
///              RepeatEntry.
///
/// # Returns
///
/// The XTCE document.
fn derived(copies: i64) -> String {
    let repeat = if copies == 1 {
        String::new()
    } else {
        format!(
            "<RepeatEntry><Count><FixedValue>{copies}</FixedValue></Count>\
             </RepeatEntry>"
        )
    };
    doc(
        &format!(
            r#"<SequenceContainer name="A" abstract="true"><EntryList>
              {}{}</EntryList></SequenceContainer>
            <SequenceContainer name="C"><EntryList>{}
              <IndirectParameterRefEntry>{repeat}
                <ParameterInstance parameterRef="S"/>
              </IndirectParameterRefEntry></EntryList>
              <BaseContainer containerRef="A"><RestrictionCriteria>
                <Comparison parameterRef="H" value="1"/>
              </RestrictionCriteria></BaseContainer>
            </SequenceContainer>"#,
            entry("H"),
            entry("V"),
            entry("S")
        ),
        "",
    )
}

#[test]
fn a_value_inheritance_fixes_is_kept_beside_a_choice_of_it() {
    // H, which C's RestrictionCriteria fix at 1, is kept, though the
    // indirect entry could choose H, once or as two copies.
    let m = runtime(&derived(1), "");
    let got = values(&m, "A", &[1, 1, b'X', 0x2a], &["H", "V"]);
    assert_eq!(got.unwrap(), "H=1/1 V=1/1");
    let m = runtime(&derived(2), "repeat-count:count-all");
    let got = values(&m, "A", &[1, 1, b'X', 0x2a, 0x2b], &["H", "V"]);
    assert_eq!(got.unwrap(), "H=1/1 V=1/1");
}

#[test]
fn a_later_choice_gives_the_parameter_where_an_earlier_is_not_taken() {
    // S and R each choose a parameter: S names X, and R names Q, whose
    // value the store gives Q though S's entry could have chosen it.
    let entries = [entry("S"), indirect("S"), entry("R"), indirect("R")];
    let m = runtime(&packet(&entries), "");
    let got = values(&m, "P", &[b'X', 5, b'Q', 9], &["Q", "X"]);
    assert_eq!(got.unwrap(), "Q=9/9 X=5/5");
}

// --- what reads a value after the entry ----------------------------------

#[test]
fn an_include_condition_reads_the_value_the_packet_holds() {
    // Y is there when H is 1. S names X, so H is the first entry's, 1;
    // where S names H, H is the chosen one, decoded last, and the store
    // gives H that value too, as instance 0 is it (Q-328-6).
    let m = runtime(&packet(&y_when_h()), LAST);
    let got = values(&m, "P", &[1, b'X', 0x2a, 7], &["Y"]);
    assert_eq!(got.unwrap(), "Y=7/7");
    let got = values(&m, "P", &[1, b'H', 2], &["H", "Y"]);
    assert_eq!(got.unwrap(), "H=2/2 Y=-/-");
    let got = values(&m, "P", &[2, b'H', 1, 7], &["H", "Y"]);
    assert_eq!(got.unwrap(), "H=1/1 Y=7/7");
}

#[test]
fn the_first_value_in_the_packet_passes_over_one_left_out() {
    // Under instance-zero:first-in-packet, H's first entry, there only
    // when G is 1, gives way to the second where it is left out.
    let flags = "instance-zero:first-in-packet,absent-compare:absent-lowest";
    let entries = [
        entry("G"),
        entry_when("H", "G", 0, 1),
        entry("H"),
        entry_when("Y", "H", 0, 5),
    ];
    let m = runtime(&packet(&entries), flags);
    let got = values(&m, "P", &[0, 5, 7], &["Y"]);
    assert_eq!(got.unwrap(), "Y=7/7");
    let got = values(&m, "P", &[1, 4, 5], &["Y"]);
    assert_eq!(got.unwrap(), "Y=-/-");
    let got = values(&m, "P", &[1, 5, 4, 7], &["Y"]);
    assert_eq!(got.unwrap(), "Y=7/7");
}

/// P of H, S and the entry S chooses, with Md, a message of P where H
/// is 2, and Mc, one where H is 1.
///
/// # Returns
///
/// The XTCE document.
fn messages() -> String {
    let message = |name: &str, h: i64| {
        format!(
            r#"<Message name="{name}"><MatchCriteria>
              <Comparison parameterRef="H" value="{h}"/></MatchCriteria>
              <ContainerRef containerRef="P"/></Message>"#
        )
    };
    doc(
        &format!(
            r#"<SequenceContainer name="P"><EntryList>{}{}{}
            </EntryList></SequenceContainer>"#,
            entry("H"),
            entry("S"),
            indirect("S")
        ),
        &format!(
            r#"<MessageSet name="Messages">{}{}</MessageSet>"#,
            message("Md", 2),
            message("Mc", 1)
        ),
    )
}

#[test]
fn a_message_matches_on_the_value_the_packet_holds() {
    let flags = format!("{LAST},message-container:with-base");
    let m = runtime(&messages(), &flags);
    let path = |data: &[u8]| {
        let (node, _) = unpacked(&m, "P", data).unwrap();
        m.path_of_node(node).to_string()
    };
    assert_eq!(path(&[1, b'X', 0x2a]), "/Sat/Mc");
    assert_eq!(path(&[1, b'H', 2]), "/Sat/Md");
}

#[test]
fn a_value_stood_in_for_needs_no_absent_reading() {
    // absent-compare:reject refuses only a comparison whose every value
    // may be absent; Y's condition reads H's first entry where the chosen
    // one is left out.
    let flags = "instance-zero:last,absent-compare:reject";
    let m = runtime(&packet(&y_when_h()), flags);
    let got = values(&m, "P", &[1, b'X', 0x2a, 7], &["Y"]);
    assert_eq!(got.unwrap(), "Y=7/7");
}

/// Compiles a document under some readings, expecting a refusal.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The refusal.
fn refused(text: &str, flags: &'static str) -> String {
    let opts = Options {
        resolve: vec![flags],
        ..Options::default()
    };
    match try_compile_with(&[text], &opts) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("compiled under {flags}"),
    }
}

#[test]
fn a_size_from_a_value_that_may_be_stood_in_for_is_not_yet_supported() {
    // Binary T's size is H's value: the chosen H's if S names H, the
    // first entry's if not.
    let mut entries = vec![entry("H"), entry("S"), indirect("S")];
    entries.push(entry("T"));
    let text = packet(&entries)
        .replace(
            r#"<Parameter name="G""#,
            r#"<Parameter name="T" parameterTypeRef="Sized"/>
               <Parameter name="G""#,
        )
        .replace(
            "</ParameterTypeSet>",
            r#"<BinaryParameterType name="Sized"><BinaryDataEncoding>
                 <SizeInBits><DynamicValue><ParameterInstanceRef
                   parameterRef="H"/></DynamicValue></SizeInBits>
               </BinaryDataEncoding></BinaryParameterType>
             </ParameterTypeSet>"#,
        );
    let got = refused(&text, LAST);
    for part in [
        "it reads /Sat/H, whose value here is H if the packet holds that, \
         but an earlier value of /Sat/H where it doesn't",
        "Choosing between such values as a packet is decoded is not yet \
         supported, except in a comparison, though the document is valid",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
}

#[test]
fn counting_back_over_a_value_that_may_be_left_out_is_not_yet_supported() {
    let mut entries = vec![entry("H"), entry("S"), indirect("S")];
    entries.push(entry_when("Y", "H", -1, 1));
    let flags = "instance-zero:last,absent-compare:absent-lowest,\
                 instance-past:from-latest";
    let got = refused(&packet(&entries), flags);
    for part in [
        "instance -1 of /Sat/H, counted back over H",
        "Counting values back over such an entry as a packet is decoded is \
         not yet supported, though the document is valid",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
}

// --- a parameter the packet holds twice ------------------------------------

/// Unpacks a packet of P and gives one parameter's value in the store.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
/// * `name` - The parameter's name.
///
/// # Returns
///
/// Its value, as its number or `-` for none.
fn stored(m: &Mission, data: &[u8], name: &str) -> String {
    let (_, store) = unpacked(m, "P", data).unwrap();
    let p = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
    match store.get(p) {
        Some(Datum::Int(i)) => i.to_string(),
        Some(d) => format!("{d:?}"),
        None => "-".into(),
    }
}

#[test]
fn the_store_keeps_the_value_instance_zero_is() {
    // Q is twice in P. The store's Q is the value instance 0 is
    // (contradictory 28): the last decoded under instance-zero:last, the
    // first in the packet under instance-zero:first-in-packet.
    let entries = [entry("Q"), entry("X"), entry("Q")];
    let last = runtime(&packet(&entries), "instance-zero:last");
    assert_eq!(stored(&last, &[1, 2, 3], "Q"), "3");
    let first = runtime(&packet(&entries), "instance-zero:first-in-packet");
    assert_eq!(stored(&first, &[1, 2, 3], "Q"), "1");
}

#[test]
fn a_store_refuses_a_parameter_held_twice_under_instance_zero_reject() {
    // Nothing reads Q's instance 0, so the document is read under the
    // default reading, but committing a packet that holds two values of
    // Q fails, naming Q's slot, and leaves the store as it was (the
    // user, 2026-12-27).
    let entries = [entry("G"), entry("Q"), entry_when("Q", "G", 0, 1)];
    let m = runtime(&packet(&entries), "instance-zero:reject");
    let c = m.container(m.top(), "/Sat/P").unwrap();
    let q = m.parameter(m.top(), "/Sat/Q").unwrap();
    let mut store = m.store();
    let mut scratch = m.scratch();
    // One value of Q: the second entry is left out.
    m.classify(c, &[0, 5], &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(q), Some(Datum::Int(5)));
    m.classify(c, &[1, 6, 7], &mut scratch).unwrap();
    let e = store.commit(&scratch).unwrap_err();
    let SetError::HeldTwice { slot } = e else {
        panic!("{e:?}");
    };
    assert_eq!(m.path_of_slot(slot), "/Sat/Q");
    assert_eq!(store.get(q), Some(Datum::Int(5)));
    for part in [
        "the packet holds more than one value of the parameter",
        "(contradictory 28)",
        "--resolve-open instance-zero:last",
        "instance-zero:first-in-packet",
    ] {
        assert!(e.to_string().contains(part), "{part}: {e}");
    }
}

#[test]
fn the_last_value_present_stands_in_for_one_left_out() {
    // Q's last entry is there only when G is 1. Under instance-zero:last
    // the store's Q is that entry's where it is there, and the one
    // before it where it is left out; under first-in-packet, the first.
    let entries = [
        entry("G"),
        entry("Q"),
        entry("Q"),
        entry_when("Q", "G", 0, 1),
    ];
    let last = runtime(&packet(&entries), "instance-zero:last");
    assert_eq!(stored(&last, &[0, 5, 6], "Q"), "6");
    assert_eq!(stored(&last, &[1, 5, 6, 7], "Q"), "7");
    let first = runtime(&packet(&entries), "instance-zero:first-in-packet");
    assert_eq!(stored(&first, &[1, 5, 6, 7], "Q"), "5");
}

#[test]
fn the_store_follows_instance_zero_after_a_choice_too() {
    // S's entry chooses Q, and P's own entry of Q follows it (Q-328-6):
    // the store keeps the chosen value under first-in-packet, P's own
    // under last, and refuses to choose under reject. Where S names X,
    // P's own entry alone gives Q.
    let entries = [entry("S"), indirect("S"), entry("Q")];
    let text = packet(&entries);
    let first = runtime(&text, "instance-zero:first-in-packet");
    assert_eq!(stored(&first, &[b'Q', 5, 6], "Q"), "5");
    assert_eq!(stored(&first, &[b'X', 9, 6], "Q"), "6");
    let last = runtime(&text, "instance-zero:last");
    assert_eq!(stored(&last, &[b'Q', 5, 6], "Q"), "6");
    assert_eq!(stored(&last, &[b'X', 9, 6], "Q"), "6");
    let reject = runtime(&text, "instance-zero:reject");
    assert_eq!(stored(&reject, &[b'X', 9, 6], "Q"), "6");
    let c = reject.container(reject.top(), "/Sat/P").unwrap();
    let mut scratch = reject.scratch();
    reject.classify(c, &[b'Q', 5, 6], &mut scratch).unwrap();
    let e = reject.store().commit(&scratch).unwrap_err();
    assert!(matches!(e, SetError::HeldTwice { .. }), "{e:?}");
}
