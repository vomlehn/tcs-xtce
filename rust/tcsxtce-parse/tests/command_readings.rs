//! Tests of the command containers that XTCE leaves open or that tcs-xtce
//! once refused: a CommandContainer that extends a container other than
//! its BaseMetaCommand's (contradictory 80), one private to another
//! meta-command (contradictory 23, undefined 73), NextContainer on one
//! (contradictory 18), checks and transforms in a command's base
//! containers (undefined 81), and checks in a container a command
//! includes, which are built as telemetry's are. Each reading's refusal
//! under `--resolve-open`'s `reject` names its issue, and the run-time
//! codec runs those that are built.

mod xtce;

use tcsxtce_parse::dynxtce::{numbered, Mission};
use tcsxtce_parse::resolve::Resolutions;
use xtce::{
    assert_reject_only, assert_rejected, mission, resolved, round_trip,
    runtime, Options, U8_ARG,
};

/// Makes a document of commands, with the 8-bit argument type U8.
///
/// # Arguments
///
/// * `commands` - The MetaCommandSet's content.
///
/// # Returns
///
/// The XTCE document.
fn commands(commands: &str) -> String {
    mission(
        "",
        &format!("{U8_ARG}<MetaCommandSet>{commands}</MetaCommandSet>"),
    )
}

/// An abstract meta-command, with an argument and a container holding it.
///
/// # Arguments
///
/// * `name`  - Its name; its container is `name` + `C`, its argument
///             `name` + `A`.
/// * `extra` - More of its container: a BinaryEncoding first, or a
///             BaseContainer last; nothing for none.
///
/// # Returns
///
/// Its XML.
fn abstract_command(name: &str, extra: &str) -> String {
    let (first, last) = if extra.starts_with("<Base") {
        ("", extra)
    } else {
        (extra, "")
    };
    format!(
        r#"<MetaCommand name="{name}" abstract="true"><ArgumentList>
          <Argument name="{name}A" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="{name}C">{first}<EntryList>
          <ArgumentRefEntry argumentRef="{name}A"/></EntryList>{last}
          </CommandContainer></MetaCommand>"#
    )
}

// --- L25a: a base other than the BaseMetaCommand's ----------------------

/// Base, abstract, of argument BaseA; D, extending Base, of argument X,
/// whose container extends OtherC, a container of the CommandContainerSet
/// that holds the byte Mark, which its RestrictionCriteria fix at 7.
///
/// # Returns
///
/// The XTCE document.
fn shared_base() -> String {
    mission(
        "",
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="P8"
              signed="false"><IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType></ParameterTypeSet><ParameterSet>
              <Parameter name="Mark" parameterTypeRef="P8"/></ParameterSet>
            {U8_ARG}<MetaCommandSet>{}
            <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base"/>
              <ArgumentList><Argument name="X" argumentTypeRef="U8"/>
              </ArgumentList><CommandContainer name="DC"><EntryList>
              <ArgumentRefEntry argumentRef="X"/></EntryList>
              <BaseContainer containerRef="OtherC"/></CommandContainer>
            </MetaCommand></MetaCommandSet>
            <CommandContainerSet><CommandContainer name="OtherBase">
              <EntryList><ParameterRefEntry parameterRef="Mark"/>
              </EntryList></CommandContainer>
              <CommandContainer name="OtherC"><EntryList/>
              <BaseContainer containerRef="OtherBase"><RestrictionCriteria>
              <Comparison parameterRef="Mark" value="7"/>
              </RestrictionCriteria></BaseContainer></CommandContainer>
            </CommandContainerSet>"#,
            abstract_command("Base", "")
        ),
    )
}

#[test]
fn a_base_other_than_the_base_meta_commands_is_rejected_by_default() {
    // Contradictory 80: whether a container of a CommandContainerSet may
    // be named, and whether Base's container comes first too.
    assert_rejected(&shared_base(), "command-base-other:reject");
    let got = resolved(&shared_base(), "").unwrap_err();
    assert!(got.contains("(contradictory 80)"), "{got}");
}

#[test]
fn the_named_base_is_the_only_base() {
    // Under named, D is OtherC's Mark, 7, then its own X: Base's
    // container isn't there.
    let m = runtime(&shared_base(), "command-base-other:named");
    assert_eq!(round_trip(&m, "/Sat/D", true, &[7, 2]).unwrap(), [7, 2]);
}

#[test]
fn another_meta_commands_container_is_private_to_it() {
    // A meta-command's CommandContainer is private to it but for a
    // meta-command whose BaseMetaCommand names it (XTCE 1.3 schema, line
    // 2039): D, extending Base, may not extend Other's, whatever
    // command-base-other says, and the refusal names no reading, as none
    // would take it.
    let doc = commands(&format!(
        r#"{}{}
        <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base"/>
          <ArgumentList><Argument name="X" argumentTypeRef="U8"/>
          <Argument name="OtherA" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="DC"><EntryList>
          <ArgumentRefEntry argumentRef="X"/></EntryList>
          <BaseContainer containerRef="OtherC"/></CommandContainer>
        </MetaCommand>"#,
        abstract_command("Base", ""),
        abstract_command("Other", "")
    ));
    for flags in ["", "command-base-other:reject", "command-base-other:named"] {
        let got = resolved(&doc, flags).unwrap_err();
        assert!(got.contains("private to that meta-command"), "{got}");
        assert!(got.contains("line 2039"), "{got}");
        assert!(!got.contains("--resolve-open"), "{got}");
    }
}

/// I, which includes D's container, in [`shared_base`].
const INCLUDER: &str = r#"<MetaCommand name="I"><ArgumentList>
    <Argument name="Y" argumentTypeRef="U8"/></ArgumentList>
    <CommandContainer name="IC"><EntryList>
    <ArgumentRefEntry argumentRef="Y"/><ContainerRefEntry containerRef="DC"/>
    </EntryList></CommandContainer></MetaCommand>"#;

#[test]
fn an_included_container_with_another_base_is_read_alike() {
    let doc = shared_base()
        .replace("</MetaCommandSet>", &format!("{INCLUDER}</MetaCommandSet>"));
    let m = runtime(&doc, "command-base-other:named");
    assert_eq!(
        round_trip(&m, "/Sat/I", true, &[9, 7, 2]).unwrap(),
        [9, 7, 2]
    );
    let got = resolved(&doc, "").unwrap_err();
    assert!(
        got.contains("command-base-other:reject rejects it"),
        "{got}"
    );
}

/// Base, abstract, of BaseA; D, extending it with argument X, whose
/// container has no BaseContainer; and I, which includes D's container.
///
/// # Returns
///
/// The XTCE document.
fn unbased_included() -> String {
    commands(&format!(
        r#"{}<MetaCommand name="D" abstract="true">
          <BaseMetaCommand metaCommandRef="Base"/>
          <ArgumentList><Argument name="X" argumentTypeRef="U8"/>
          </ArgumentList><CommandContainer name="DC"><EntryList>
          <ArgumentRefEntry argumentRef="X"/></EntryList></CommandContainer>
        </MetaCommand>{INCLUDER}"#,
        abstract_command("Base", "")
    ))
}

#[test]
fn an_included_container_without_a_base_container_is_read_as_its_own() {
    // Contradictory 25: D's container is its own entries alone, by this
    // version's defaults, which used to refuse it, and tcs-xtce 0's; as
    // Yamcs reads it, under --match-implementation
    // command-container-base:yamcs, Base's container comes before D's.
    // Y, I's own argument, has no value of its own (undefined 37).
    let current = Options::current("argument-no-value:zero").resolutions();
    let read = |r: &Resolutions| {
        Mission::read_from_with(numbered([unbased_included().as_bytes()]), r)
            .unwrap()
    };
    let m = read(&current);
    assert_eq!(round_trip(&m, "/Sat/I", true, &[9, 1]).unwrap(), [9, 1]);
    let m = runtime(&unbased_included(), "");
    assert_eq!(round_trip(&m, "/Sat/I", true, &[9, 1]).unwrap(), [9, 1]);
    let mut yamcs = current.clone();
    yamcs
        .match_implementations(["command-container-base:yamcs"])
        .unwrap();
    let m = read(&yamcs);
    assert_eq!(
        round_trip(&m, "/Sat/I", true, &[9, 1, 2]).unwrap(),
        [9, 1, 2]
    );
}

#[test]
fn an_included_container_extending_another_commands_is_refused() {
    // Undefined 73: Other's container is private to Other, so D's, with
    // no BaseMetaCommand, may not extend it (XTCE 1.3 schema, line 2039).
    let doc = commands(&format!(
        r#"{}<MetaCommand name="D" abstract="true"><ArgumentList>
          <Argument name="OtherA" argumentTypeRef="U8"/>
          <Argument name="X" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="DC"><EntryList>
          <ArgumentRefEntry argumentRef="X"/></EntryList>
          <BaseContainer containerRef="OtherC"/></CommandContainer>
        </MetaCommand>{INCLUDER}"#,
        abstract_command("Other", "")
    ));
    let got = resolved(&doc, "").unwrap_err();
    assert!(got.contains("private to that meta-command"), "{got}");
}

// --- A CommandContainerSet container extending a meta-command's ----------

/// Other, abstract, of argument OtherA; the CommandContainerSet container
/// Shared, of no entries of its own, extending Other's container; and D,
/// of arguments OtherA and X, whose container extends Shared.
///
/// # Arguments
///
/// * `other` - More of Other's container, as [`abstract_command`]'s
///             `extra`.
///
/// # Returns
///
/// The XTCE document.
fn extends_command(other: &str) -> String {
    let doc = commands(&format!(
        r#"{}<MetaCommand name="D"><ArgumentList>
          <Argument name="OtherA" argumentTypeRef="U8"/>
          <Argument name="X" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="DC"><EntryList>
          <ArgumentRefEntry argumentRef="X"/></EntryList>
          <BaseContainer containerRef="Shared"/></CommandContainer>
        </MetaCommand>"#,
        abstract_command("Other", other)
    ));
    doc.replace(
        "</MetaCommandSet>",
        r#"</MetaCommandSet><CommandContainerSet>
          <CommandContainer name="Shared"><EntryList/>
          <BaseContainer containerRef="OtherC"/></CommandContainer>
          </CommandContainerSet>"#,
    )
}

#[test]
fn a_shared_container_extending_a_commands_is_refused() {
    // Contradictory 23: the schema makes Other's container private to
    // Other (XTCE 1.3 schema, line 2039), so no CommandContainerSet
    // container may extend it, whether a command includes it once,
    // repeats it, or, through it, extends what Other's extends.
    let doc = extends_command("");
    let got = resolved(&doc, "").unwrap_err();
    assert!(got.contains("container /Sat/Shared"), "{got}");
    assert!(got.contains("private to that meta-command"), "{got}");
    assert!(!got.contains("--resolve-open"), "{got}");
    let repeated = extends_command("").replace(
        r#"<ArgumentRefEntry argumentRef="X"/></EntryList>
          <BaseContainer containerRef="Shared"/>"#,
        r#"<ArgumentRefEntry argumentRef="X"/>
          <ContainerRefEntry containerRef="Shared"><RepeatEntry><Count>
          <FixedValue>2</FixedValue></Count></RepeatEntry></ContainerRefEntry>
          </EntryList>"#,
    );
    assert!(repeated.contains("<RepeatEntry>"));
    let got = resolved(&repeated, "").unwrap_err();
    assert!(got.contains("private to that meta-command"), "{got}");
    // The options that read it are gone.
    for gone in [
        "command-container-extend:own-arguments",
        "foreign-command-container:own-arguments",
        "telemetry-command-container:reject",
    ] {
        let got = Resolutions::parse([gone]).unwrap_err().to_string();
        assert!(got.contains("no issue"), "{gone}: {got}");
    }
}

#[test]
fn telemetry_may_not_extend_a_commands_container() {
    // A telemetry container can't extend a meta-command's either.
    let doc = mission(
        r#"<ContainerSet><SequenceContainer name="T"><EntryList/>
          <BaseContainer containerRef="OtherC"/></SequenceContainer>
          </ContainerSet>"#,
        &format!(
            "{U8_ARG}<MetaCommandSet>{}</MetaCommandSet>",
            abstract_command("Other", "")
        ),
    );
    let got = resolved(&doc, "").unwrap_err();
    assert!(got.contains("private to that meta-command"), "{got}");
}

// --- L25b: NextContainer ---------------------------------------------------

#[test]
fn next_container_on_a_command_container_is_not_planned() {
    let doc = commands(
        &(abstract_command("Base", "")
            + r#"<MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base"/>
              <CommandContainer name="DC"><EntryList/>
              <BaseContainer containerRef="BaseC"><RestrictionCriteria>
              <Comparison parameterRef="BaseA" value="1"/>
              <NextContainer containerRef="BaseC"/></RestrictionCriteria>
              </BaseContainer></CommandContainer></MetaCommand>"#),
    );
    let got = resolved(&doc, "").unwrap_err();
    assert!(got.contains("(contradictory 18)"), "{got}");
    assert!(got.contains("commanding system's work"), "{got}");
    assert_reject_only(&got, "command-next-container");
}

// --- L26a: checks and transforms in a command's bases ----------------------

/// A BinaryEncoding with a sum8 Checksum held in an argument.
///
/// # Arguments
///
/// * `arg` - The argument.
///
/// # Returns
///
/// Its XML.
fn sum8(arg: &str) -> String {
    format!(
        r#"<BinaryEncoding><ErrorDetectCorrect><Checksum name="sum8"
          parameterRef="{arg}"/></ErrorDetectCorrect></BinaryEncoding>"#
    )
}

/// A BinaryEncoding of 8 bits with transform algorithms.
const TRANSFORMED: &str = r#"<BinaryEncoding><SizeInBits><FixedValue>8
    </FixedValue></SizeInBits><FromBinaryTransformAlgorithm name="Get"/>
    <ToBinaryTransformAlgorithm name="Put"/></BinaryEncoding>"#;

#[test]
fn checks_and_transforms_in_a_commands_bases_are_rejected() {
    // Undefined 81: B's container is the base of K's, which I includes.
    let flag = "command-base-check-transform:reject";
    // Transform algorithms there are built: they transform B's own
    // entries, as a base meta-command's do in a packet.
    {
        let be = sum8("S");
        let doc = commands(&format!(
            r#"{}<MetaCommand name="K" abstract="true">
              <BaseMetaCommand metaCommandRef="B"/><ArgumentList>
              <Argument name="KA" argumentTypeRef="U8"/></ArgumentList>
              <CommandContainer name="KC"><EntryList>
              <ArgumentRefEntry argumentRef="KA"/></EntryList>
              <BaseContainer containerRef="BC"/></CommandContainer>
              </MetaCommand>
              <MetaCommand name="I"><CommandContainer name="IC"><EntryList>
              <ContainerRefEntry containerRef="KC"/></EntryList>
              </CommandContainer></MetaCommand>"#,
            abstract_command("B", &be).replace(
                "</EntryList>",
                r#"<ParameterRefEntry parameterRef="S"/></EntryList>"#
            )
        ));
        let doc = with_parameters(&doc);
        let got = resolved(&doc, "").unwrap_err();
        assert!(got.contains(&format!("{flag} rejects it")), "{be}: {got}");
        assert!(got.contains("(undefined 81)"), "{got}");
    }
}

#[test]
fn a_check_in_a_base_meta_commands_container_is_rejected() {
    // Undefined 81: B's container, with a check, is the one K's extends,
    // and XTCE doesn't say whether the check covers K's entries too.
    let flag = "command-base-check-transform:reject";
    let doc = with_parameters(&commands(&format!(
        r#"{}<MetaCommand name="K"><BaseMetaCommand metaCommandRef="B"/>
          <ArgumentList><Argument name="KA" argumentTypeRef="U8"/>
          </ArgumentList>
          <CommandContainer name="KC"><EntryList>
          <ArgumentRefEntry argumentRef="KA"/>
          <ParameterRefEntry parameterRef="S"/></EntryList>
          <BaseContainer containerRef="BC"/></CommandContainer>
          </MetaCommand>"#,
        abstract_command("B", &sum8("S"))
    )));
    let got = resolved(&doc, "").unwrap_err();
    assert!(got.contains(&format!("{flag} rejects it")), "{got}");
    assert!(got.contains("(undefined 81)"), "{got}");
    // The check in K's own container covers the packet, as before.
    let own = doc.replace(&sum8("S"), "").replace(
        r#"<CommandContainer name="KC">"#,
        &format!(r#"<CommandContainer name="KC">{}"#, sum8("S")),
    );
    assert!(resolved(&own, "").is_ok(), "{:?}", resolved(&own, ""));
}

/// Adds to a document of commands the telemetry a command's containers
/// may hold: the 8-bit parameters A, S and K.
///
/// # Arguments
///
/// * `doc` - The document, as [`commands`] or [`mission`] make it.
///
/// # Returns
///
/// The document with them.
fn with_parameters(doc: &str) -> String {
    let tm = r#"<TelemetryMetaData><ParameterTypeSet>
        <IntegerParameterType name="P8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet><ParameterSet>
        <Parameter name="A" parameterTypeRef="P8"/>
        <Parameter name="S" parameterTypeRef="P8"/>
        <Parameter name="K" parameterTypeRef="P8"/></ParameterSet>
        </TelemetryMetaData><CommandMetaData>"#;
    doc.replacen("<CommandMetaData>", tm, 1)
}

/// A CommandContainerSet: Base, with a BinaryEncoding, of parameters A
/// and S, and Kid, which extends it with K.
///
/// # Arguments
///
/// * `be` - Base's BinaryEncoding.
///
/// # Returns
///
/// Its XML, to go after a MetaCommandSet.
fn shared_set(be: &str) -> String {
    format!(
        r#"<CommandContainerSet>
          <CommandContainer name="Base">{be}<EntryList>
            <ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="S"/></EntryList>
          </CommandContainer>
          <CommandContainer name="Kid"><EntryList>
            <ParameterRefEntry parameterRef="K"/></EntryList>
            <BaseContainer containerRef="Base"/></CommandContainer>
        </CommandContainerSet>"#
    )
}

/// A command document: the parameters of [`with_parameters`], the shared
/// containers of [`shared_set`], and C, of argument N, whose container
/// holds `entries` and extends `base`.
///
/// # Arguments
///
/// * `be`      - Base's BinaryEncoding.
/// * `entries` - C's container's entries.
/// * `base`    - The container C's extends; nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn shared_doc(be: &str, entries: &str, base: &str) -> String {
    let bc = if base.is_empty() {
        String::new()
    } else {
        format!(r#"<BaseContainer containerRef="{base}"/>"#)
    };
    with_parameters(&mission(
        "",
        &format!(
            r#"{U8_ARG}<MetaCommandSet><MetaCommand name="C">
              <ArgumentList><Argument name="N" argumentTypeRef="U8"/>
              </ArgumentList>
              <CommandContainer name="CC"><EntryList>{entries}</EntryList>
              {bc}</CommandContainer></MetaCommand></MetaCommandSet>{}"#,
            shared_set(be)
        ),
    ))
}

/// A RepeatEntry of N copies.
const REPEAT_N: &str = r#"<RepeatEntry><Count><DynamicValue>
    <ArgumentInstanceRef argumentRef="N"/></DynamicValue></Count>
    </RepeatEntry>"#;

#[test]
fn checks_and_transforms_in_shared_bases_are_rejected() {
    let flag = "command-base-check-transform:reject";
    for be in [sum8("S"), TRANSFORMED.to_string()] {
        let docs = [
            // Kid included, Base its base.
            shared_doc(&be, r#"<ContainerRefEntry containerRef="Kid"/>"#, ""),
            // Kid repeated.
            shared_doc(
                &be,
                &format!(
                    r#"<ArgumentRefEntry argumentRef="N"/>
                    <ContainerRefEntry containerRef="Kid">{REPEAT_N}
                    </ContainerRefEntry>"#
                ),
                "",
            ),
        ];
        for doc in docs {
            let got = resolved(&doc, "").unwrap_err();
            assert!(got.contains(&format!("{flag} rejects it")), "{got}");
        }
    }
    // C's container extending Base, which has a check: XTCE doesn't say
    // whether it covers C's own entries too.
    let doc = shared_doc(&sum8("S"), "", "Base");
    let got = resolved(&doc, "").unwrap_err();
    assert!(got.contains(&format!("{flag} rejects it")), "{got}");
}

// --- L26b: checks in a container a command includes -----------------------

#[test]
fn checks_of_an_included_container_are_made() {
    // C: N, then Base, whose sum8 of A is in S. Before, it was refused
    // as unsupported.
    let doc = shared_doc(
        &sum8("S"),
        r#"<ArgumentRefEntry argumentRef="N"/>
        <ContainerRefEntry containerRef="Base"/>"#,
        "",
    );
    let m = runtime(&doc, "");
    let good = [7, 0x12, 0x12];
    assert_eq!(round_trip(&m, "/Sat/C", true, &good).unwrap(), good);
    let e = round_trip(&m, "/Sat/C", true, &[7, 0x12, 0x13]).unwrap_err();
    assert!(e.contains("check"), "{e}");
}

#[test]
fn checks_of_a_container_included_on_a_condition_are_made_when_there() {
    let doc = shared_doc(
        &sum8("S"),
        r#"<ArgumentRefEntry argumentRef="N"/>
        <ContainerRefEntry containerRef="Base"><IncludeCondition>
        <Comparison value="1"><ArgumentInstanceRef argumentRef="N"/>
        </Comparison></IncludeCondition>
        </ContainerRefEntry>"#,
        "",
    );
    let m = runtime(&doc, "");
    let good = [1, 0x12, 0x12];
    assert_eq!(round_trip(&m, "/Sat/C", true, &good).unwrap(), good);
    assert!(round_trip(&m, "/Sat/C", true, &[1, 0x12, 0x13]).is_err());
    assert_eq!(round_trip(&m, "/Sat/C", true, &[0]).unwrap(), [0]);
}

#[test]
fn checks_of_an_included_command_container_are_made() {
    // I includes Chk's container, whose sum8 of ChkA is in S.
    let doc = with_parameters(&commands(&format!(
        r#"<MetaCommand name="Chk" abstract="true"><ArgumentList>
          <Argument name="ChkA" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="ChkC">{}<EntryList>
          <ArgumentRefEntry argumentRef="ChkA"/>
          <ParameterRefEntry parameterRef="S"/></EntryList>
          </CommandContainer></MetaCommand>
        <MetaCommand name="I"><ArgumentList>
          <Argument name="Y" argumentTypeRef="U8"/></ArgumentList>
          <CommandContainer name="IC"><EntryList>
          <ArgumentRefEntry argumentRef="Y"/>
          <ContainerRefEntry containerRef="ChkC"/></EntryList>
          </CommandContainer></MetaCommand>"#,
        sum8("S")
    )));
    let m = runtime(&doc, "");
    let good = [9, 0x21, 0x21];
    assert_eq!(round_trip(&m, "/Sat/I", true, &good).unwrap(), good);
    assert!(round_trip(&m, "/Sat/I", true, &[9, 0x21, 0x20]).is_err());
}

#[test]
fn a_check_in_a_container_a_command_repeats_is_read_as_telemetrys() {
    // Undefined 31, settled: each copy's check covers that copy. Before
    // 1.0, Base's check was left out of each copy: decoding checked
    // nothing and encoding wrote whatever S held.
    let doc = shared_doc(
        &sum8("S"),
        &format!(
            r#"<ArgumentRefEntry argumentRef="N"/>
            <ContainerRefEntry containerRef="Base">{REPEAT_N}
            </ContainerRefEntry>"#
        ),
        "",
    );
    let m = runtime(&doc, "");
    let good = [2, 1, 1, 0x12, 0x12];
    assert_eq!(round_trip(&m, "/Sat/C", true, &good).unwrap(), good);
    assert!(round_trip(&m, "/Sat/C", true, &[2, 1, 1, 0x12, 0x13]).is_err());
}

// --- Undefined 168: a condition on a parameter the command doesn't carry --

#[test]
fn an_include_condition_on_a_parameter_not_carried_is_not_yet_supported() {
    // C carries no K: the Green Book reads K's last recorded value, which
    // tcs-xtce doesn't keep yet.
    let doc = shared_doc(
        "",
        r#"<ArgumentRefEntry argumentRef="N"><IncludeCondition>
        <Comparison value="1"><ParameterInstanceRef parameterRef="K"/>
        </Comparison></IncludeCondition></ArgumentRefEntry>"#,
        "",
    );
    let got = resolved(&doc, "").unwrap_err();
    for part in [
        "entry 1, an ArgumentRefEntry: its IncludeCondition tests \
         parameter K (/Sat/K), which is not decoded before it in this \
         packet",
        "not yet supported",
        "the document is valid",
        "(undefined 168;",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    assert!(!got.contains("--resolve-open"), "{got}");
}
