//! Checks the points where tcs-xtce follows the *XTCE Element
//! Description* (CCSDS 660.1-G-2), and the `--resolve-open` resolutions and
//! `--match-implementation` departures that read them as the schema or
//! Yamcs does, through the run-time codec.

mod xtce;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Datum, Error, Mission, Resolutions};
use tcsxtce_parse::setting::Spelling;

/// Reads a mission from its document, with resolutions.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// The mission.
fn read(text: &str, flags: &str) -> Mission {
    // tcs-xtce 0's defaults, which these tests were written for.
    let r = Resolutions::parse(xtce::given(["all:tcsxtce-0", flags])).unwrap();
    let m = Mission::read_from_with(numbered([text.as_bytes()]), &r).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    m
}

/// Gives why a mission can't be read, with resolutions.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// The error's message, or "" if it can be read.
fn refusal(text: &str, flags: &str) -> String {
    // tcs-xtce 0's defaults, which these tests were written for.
    let r = Resolutions::parse(xtce::given(["all:tcsxtce-0", flags])).unwrap();
    match Mission::read_from_with(numbered([text.as_bytes()]), &r) {
        Ok(m) => m.unsupported().join("\n"),
        Err(e) => e.render(Spelling::CommandLine),
    }
}

/// Builds a document with one telemetry container, P.
///
/// # Arguments
///
/// * `types`   - The ParameterTypeSet's content.
/// * `params`  - The ParameterSet's content.
/// * `entries` - P's EntryList content.
///
/// # Returns
///
/// The document.
fn container(types: &str, params: &str, entries: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData>
           <ParameterTypeSet>{types}</ParameterTypeSet>
           <ParameterSet>{params}</ParameterSet>
           <ContainerSet><SequenceContainer name="P"><EntryList>
             {entries}
           </EntryList></SequenceContainer></ContainerSet>
         </TelemetryMetaData></SpaceSystem>"#
    )
}

/// Decodes a packet of P and gives the values of some parameters.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `data`  - The packet.
/// * `names` - The parameters' names, in /Sat.
///
/// # Returns
///
/// Their values, as text.
fn decoded(m: &Mission, data: &[u8], names: &[&str]) -> Vec<String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    names
        .iter()
        .map(|n| {
            let x = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            format!("{:?}", store.get(x).unwrap())
        })
        .collect()
}

/// The types of `base_type_inheritance`: I, 16 bits; C, from I, giving
/// signed and an 8-bit encoding; E, with label A; F, from E, adding B.
const BASE_TYPES: &str = r#"
    <IntegerParameterType name="I" signed="false">
      <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
    <IntegerParameterType name="C" baseType="I" signed="true">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
    <EnumeratedParameterType name="E">
      <IntegerDataEncoding sizeInBits="8"/>
      <EnumerationList><Enumeration value="1" label="A"/></EnumerationList>
    </EnumeratedParameterType>
    <EnumeratedParameterType name="F" baseType="E">
      <EnumerationList><Enumeration value="2" label="B"/></EnumerationList>
    </EnumeratedParameterType>"#;

#[test]
fn base_type_inheritance() {
    let doc = container(
        BASE_TYPES,
        r#"<Parameter name="X" parameterTypeRef="C"/>
           <Parameter name="Y" parameterTypeRef="F"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>
           <ParameterRefEntry parameterRef="Y"/>"#,
    );
    // C's own signed, an attribute, which the schema lets it redefine,
    // with no warning; I's encoding, an element, which the Element
    // Description's Table 4-1 doesn't let it change, with a warning, its
    // 16 bits unsigned; and F has both labels (contradictory 9).
    let m = read(&doc, "");
    assert_eq!(
        decoded(&m, &[0xff, 0xff, 0x01], &["X", "Y"]),
        [
            format!("{:?}", Datum::Int(0xffff)),
            format!("{:?}", Datum::Enum(1)),
        ]
    );
    assert_eq!(m.warnings().len(), 1, "{:?}", m.warnings());
    assert!(
        m.warnings()[0].contains("data encoding"),
        "{:?}",
        m.warnings()
    );
    // The point is settled: its old readings are gone.
    for gone in ["base-type-merge:replace-or-merge", "base-type-merge:reject"] {
        let e = Resolutions::parse([gone]).unwrap_err().to_string();
        assert!(
            e.contains("base-type-merge is a departure from XTCE"),
            "{e}"
        );
    }
    // As Yamcs reads it: C's own 8 bits, unsigned, and F only B.
    let mut r = Resolutions::parse(xtce::given(["all:tcsxtce-0", ""])).unwrap();
    r.match_implementations(["base-type-merge:yamcs"]).unwrap();
    let m = Mission::read_from_with(numbered([doc.as_bytes()]), &r).unwrap();
    assert_eq!(
        decoded(&m, &[0xff, 0x02], &["X", "Y"]),
        [
            format!("{:?}", Datum::Int(0xff)),
            format!("{:?}", Datum::Enum(2)),
        ]
    );
    assert!(m.warnings().is_empty());
}

#[test]
fn base_type_calibrators_and_missing_encodings() {
    let doc = container(
        r#"<IntegerParameterType name="I" signed="false">
             <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           <IntegerParameterType name="C" baseType="I">
             <IntegerDataEncoding sizeInBits="16"><DefaultCalibrator>
               <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
               </PolynomialCalibrator></DefaultCalibrator>
             </IntegerDataEncoding></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="C"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
    );
    // The calibrator is C's, the 8 bits I's.
    let m = read(&doc, "");
    assert_eq!(
        decoded(&m, &[0x03], &["X"]),
        [format!("{:?}", Datum::Int(6))]
    );
    // A type may not give an encoding its base type hasn't got.
    let bare = container(
        r#"<IntegerParameterType name="I"/>
           <IntegerParameterType name="C" baseType="I">
             <IntegerDataEncoding/></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="C"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
    );
    assert!(
        refusal(&bare, "").contains("its base type has none"),
        "{}",
        refusal(&bare, "")
    );
}

/// Gives the alarm level of the one parameter of a decoded packet of P.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// Its level, as text.
fn level(m: &Mission, data: &[u8]) -> String {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).unwrap();
    let mut levels = Vec::new();
    m.alarms(&scratch, |_, _, l| levels.push(format!("{l:?}")))
        .unwrap();
    assert_eq!(levels.len(), 1);
    levels.remove(0)
}

#[test]
fn inclusive_alarm_bounds() {
    // The Element Description's example (4.3.2.3.7.2.1): "the normal
    // range is -5 < x < 5; the warning range is -20 < x <= -5 and
    // 5 <= x < 20; the critical range is x <= -20 and x >= 20".
    let doc = container(
        r#"<FloatParameterType name="F">
             <FloatDataEncoding sizeInBits="32"/>
             <DefaultAlarm><StaticAlarmRanges>
               <WarningRange minInclusive="-5" maxInclusive="5"/>
               <CriticalRange minInclusive="-20" maxInclusive="20"/>
             </StaticAlarmRanges></DefaultAlarm></FloatParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="F"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
    );
    // Each value, its level, and its level as Yamcs reads it.
    let cases: [(f32, &str, &str); 6] = [
        (4.5, "Some(Normal)", "Some(Normal)"),
        (5.0, "Some(Warning)", "Some(Normal)"),
        (-5.0, "Some(Warning)", "Some(Normal)"),
        (19.5, "Some(Warning)", "Some(Warning)"),
        (20.0, "Some(Critical)", "Some(Warning)"),
        (-20.0, "Some(Critical)", "Some(Warning)"),
    ];
    let gb = read(&doc, "");
    let mut r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    r.match_implementations(["alarm-bounds:yamcs"]).unwrap();
    let yamcs = Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .expect("the document, as Yamcs reads it");
    for (x, want, want_yamcs) in cases {
        assert_eq!(level(&gb, &x.to_be_bytes()), want, "{x}");
        assert_eq!(level(&yamcs, &x.to_be_bytes()), want_yamcs, "{x}");
    }
}

/// Builds a document of command metadata.
///
/// # Arguments
///
/// * `tc` - The CommandMetaData's content.
///
/// # Returns
///
/// The document.
fn commands(tc: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><CommandMetaData>{tc}</CommandMetaData>
           </SpaceSystem>"#
    )
}

/// Encodes a meta-command with no arguments to set.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The meta-command's path.
///
/// # Returns
///
/// Its bytes.
fn packed(m: &Mission, name: &str) -> Vec<u8> {
    let c = m.meta_command(m.top(), name).unwrap();
    let mut out = Buffer::with_capacity(64);
    m.pack(c, &m.store(), &mut out).unwrap().to_vec()
}

/// U8, an 8-bit argument type, and Cmd, an abstract meta-command placing
/// Op of it.
const CMD: &str = r#"<ArgumentTypeSet>
      <IntegerArgumentType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Cmd" abstract="true">
        <ArgumentList><Argument name="Op" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="CmdC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/></EntryList></CommandContainer>
      </MetaCommand>"#;

#[test]
fn a_command_container_without_a_base_container() {
    // Ping derives from Cmd and assigns Op 1, but its container has no
    // BaseContainer: it is "only inherited if the BaseContainer is
    // explicitly set" (Element Description, 4.4.5.2.3.4).
    let doc = commands(&format!(
        r#"{CMD}
      <MetaCommand name="Ping">
        <BaseMetaCommand metaCommandRef="Cmd"><ArgumentAssignmentList>
          <ArgumentAssignment argumentName="Op" argumentValue="1"/>
        </ArgumentAssignmentList></BaseMetaCommand>
        <CommandContainer name="PingC"><EntryList>
          <FixedValueEntry binaryValue="AA" sizeInBits="8"/>
        </EntryList></CommandContainer>
      </MetaCommand>
    </MetaCommandSet>"#
    ));
    assert_eq!(packed(&read(&doc, ""), "/Sat/Ping"), [0xaa]);
    // As Yamcs reads it, Ping still extends Cmd's container.
    let mut r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    r.match_implementations(["command-container-base:yamcs"])
        .unwrap();
    let m = Mission::read_from_with(numbered([doc.as_bytes()]), &r).unwrap();
    assert_eq!(packed(&m, "/Sat/Ping"), [0x01, 0xaa]);
}

#[test]
fn restriction_criteria_in_commanding_fix_their_values() {
    // "In CommandMetaData, RestrictionCriteria are assertions. The system
    // processes the expressions to determine which values will make the
    // expressions true." (Element Description, 4.4.5.2.4.8)
    let doc = String::from(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData><ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           </ParameterTypeSet><ParameterSet>
             <Parameter name="K" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet><SequenceContainer name="Head"><EntryList>
             <ParameterRefEntry parameterRef="K"/></EntryList>
           </SequenceContainer></ContainerSet></TelemetryMetaData>
           <CommandMetaData><MetaCommandSet><MetaCommand name="C">
             <CommandContainer name="CC"><EntryList>
               <FixedValueEntry binaryValue="AA" sizeInBits="8"/></EntryList>
               <BaseContainer containerRef="Head"><RestrictionCriteria>
                 <Comparison parameterRef="K" value="3"/>
               </RestrictionCriteria></BaseContainer></CommandContainer>
           </MetaCommand></MetaCommandSet></CommandMetaData>
         </SpaceSystem>"#,
    );
    assert_eq!(packed(&read(&doc, ""), "/Sat/C"), [0x03, 0xaa]);
}

#[test]
fn a_base_containers_size_sizes_the_packet() {
    // Table 4-19: Kid gets Hdr's 32 bits, for the whole packet.
    let doc = |abstract_: &str| {
        format!(
            r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
                 name="Sat"><TelemetryMetaData><ParameterTypeSet>
                 <IntegerParameterType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType></ParameterTypeSet><ParameterSet>
                 <Parameter name="I" parameterTypeRef="U8"/>
                 <Parameter name="X" parameterTypeRef="U8"/></ParameterSet>
               <ContainerSet>
                 <SequenceContainer name="Hdr" abstract="{abstract_}">
                   <BinaryEncoding><SizeInBits><FixedValue>32</FixedValue>
                   </SizeInBits></BinaryEncoding><EntryList>
                   <ParameterRefEntry parameterRef="I"/></EntryList>
                 </SequenceContainer>
                 <SequenceContainer name="Kid"><EntryList>
                   <ParameterRefEntry parameterRef="X"/></EntryList>
                   <BaseContainer containerRef="Hdr"><RestrictionCriteria>
                     <Comparison parameterRef="I" value="1"/>
                   </RestrictionCriteria></BaseContainer>
                 </SequenceContainer></ContainerSet></TelemetryMetaData>
             </SpaceSystem>"#
        )
    };
    let m = read(&doc("true"), "");
    let hdr = m.container(m.top(), "/Sat/Hdr").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(hdr, &[0x01, 0xaa, 0, 0], &mut scratch).unwrap();
    assert_eq!(m.path_of_node(got), "/Sat/Kid");
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let kid = m.container(m.top(), "/Sat/Kid").unwrap();
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(kid, &store, &mut out).unwrap(), &[0x01, 0xaa, 0, 0]);
    assert!(refusal(&doc("false"), "")
        .contains("a SizeInBits on a concrete container"));
}

/// A mission whose root Sat has parameter X, of type U8, and whose
/// SpaceSystem Sub has container P, holding the parameter `ref_` names.
///
/// # Arguments
///
/// * `ref_` - The ParameterRefEntry's parameterRef.
///
/// # Returns
///
/// The document.
fn nested(ref_: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData><ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
           </ParameterTypeSet><ParameterSet>
             <Parameter name="X" parameterTypeRef="U8"/></ParameterSet>
           </TelemetryMetaData>
           <SpaceSystem name="Sub"><TelemetryMetaData><ContainerSet>
             <SequenceContainer name="P"><EntryList>
               <ParameterRefEntry parameterRef="{ref_}"/></EntryList>
             </SequenceContainer></ContainerSet></TelemetryMetaData>
             <SpaceSystem name="Deep"/>
           </SpaceSystem></SpaceSystem>"#
    )
}

#[test]
fn names_and_paths() {
    // An unqualified name is searched upward (Element Description,
    // 3.3.1 a), or, as the schema says, only where it is used.
    assert_eq!(refusal(&nested("X"), ""), "");
    assert!(refusal(&nested("X"), "name-scope:local")
        .contains("unresolved parameter reference 'X' in /Sat/Sub"));
    // Under path-scope:exact, which tcs-xtce 0 took, a path names exactly
    // what it points to (3.3.1 b): from /Sat/Sub, ../X is /Sat/X, and
    // Sat/X would be /Sat/Sub/Sat/X.
    assert_eq!(refusal(&nested("../X"), ""), "");
    assert!(refusal(&nested("Sat/X"), "path-scope:exact")
        .contains("unresolved parameter reference 'Sat/X'"));
    // By default, path-scope:upward, Sat/X is looked for from /Sat and
    // from the top too, as Yamcs does, which finds /Sat/X (undefined 91).
    for flags in ["name-scope:upward", "name-scope:upward,path-scope:upward"] {
        let r = Resolutions::parse([flags]).unwrap();
        let m =
            Mission::read_from_with(numbered([nested("Sat/X").as_bytes()]), &r);
        assert_eq!(m.map(|m| m.unsupported().join("\n")).unwrap(), "");
    }
    let r =
        Resolutions::parse(["name-scope:upward,path-scope:upward"]).unwrap();
    // At run time too, a relative path is looked for upward with it.
    let m = Mission::read_from_with(numbered([nested("X").as_bytes()]), &r)
        .unwrap();
    let sub = m.space_system(m.top(), "Sat/Sub").unwrap();
    assert!(m.parameter(sub, "Sat/X").is_ok());
    let exact = Mission::read_from_with(
        numbered([nested("X").as_bytes()]),
        &Resolutions::parse(["name-scope:upward,path-scope:exact"]).unwrap(),
    )
    .unwrap();
    let sub = exact.space_system(exact.top(), "Sat/Sub").unwrap();
    let e = exact.parameter(sub, "Sat/X").unwrap_err();
    assert_eq!(e.reason, None, "{e}");
    // By default, path-scope:upward, the run time looks upward too.
    let default = Mission::read_from_with(
        numbered([nested("X").as_bytes()]),
        &Resolutions::parse(["name-scope:upward"]).unwrap(),
    )
    .unwrap();
    let sub = default.space_system(default.top(), "Sat/Sub").unwrap();
    assert!(default.parameter(sub, "Sat/X").is_ok());
    // Under path-scope:reject the run time refuses it, as the readings
    // differ on it, and takes one found from the base.
    let reject = Mission::read_from_with(
        numbered([nested("X").as_bytes()]),
        &Resolutions::parse(["name-scope:upward,path-scope:reject"]).unwrap(),
    )
    .unwrap();
    let sub = reject.space_system(reject.top(), "Sat/Sub").unwrap();
    let e = reject
        .parameter(sub, "Sat/X")
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(
        e.contains("--resolve-open path-scope:reject rejects it"),
        "{e}"
    );
    assert!(e.contains("it names /Sat/X"), "{e}");
    assert!(reject.parameter(sub, "../X").is_ok());
}

#[test]
fn run_time_names_follow_name_scope() {
    // An unqualified name looked up at run time is looked for where the
    // mission's --resolve-open name-scope says, as the documents' own
    // references are (contradictory 29). Each mission is read from a
    // document whose own reference is a path, so it reads under every
    // reading.
    let read = |flags: &str| {
        let r = Resolutions::parse(xtce::given([flags])).unwrap();
        let m =
            Mission::read_from_with(numbered([nested("../X").as_bytes()]), &r)
                .unwrap_or_else(|e| panic!("{flags}: {e}"));
        assert_eq!(m.unsupported().join("\n"), "", "{flags}");
        m
    };
    // upward finds X in /Sat from /Sat/Sub/Deep.
    let m = read("name-scope:upward");
    let deep = m.space_system(m.top(), "Sat/Sub/Deep").unwrap();
    assert!(m.parameter(deep, "X").is_ok());
    // reject, the default, refuses it, naming the flag; one in the base
    // is still found.
    let m = read("");
    let deep = m.space_system(m.top(), "Sat/Sub/Deep").unwrap();
    let e = m.parameter(deep, "X").unwrap_err();
    let reason = e.reason.clone().unwrap_or_default();
    assert!(
        reason.contains("--resolve-open name-scope:reject rejects it"),
        "{e}"
    );
    assert!(reason.contains("it names /Sat/X in an enclosing"), "{e}");
    assert!(reason.contains("contradictory 29"), "{e}");
    let sat = m.space_system(m.top(), "Sat").unwrap();
    assert!(m.parameter(sat, "X").is_ok());
    // local doesn't look above the base.
    let m = read("name-scope:local");
    let deep = m.space_system(m.top(), "Sat/Sub/Deep").unwrap();
    let e = m.parameter(deep, "X").unwrap_err();
    assert_eq!(e.reason, None, "{e}");
    assert_eq!(e.tried, ["/Sat/Sub/Deep/X"], "{e}");
}

/// A mission in which a relative path from /Sat/A/B, `ref_`, may name
/// parameters of several SpaceSystems: /Sat/A/A/X, of 16 bits, and
/// /Sat/A/X and /Sat/X/Y, of 8 bits; its container P, in /Sat, holds
/// what `ref_` names through B's container Q.
///
/// # Arguments
///
/// * `ref_` - Q's ParameterRefEntry's parameterRef.
///
/// # Returns
///
/// The document.
fn paths(ref_: &str) -> String {
    let u = |name: &str, bits: u32| {
        format!(
            r#"<IntegerParameterType name="{name}" signed="false">
               <IntegerDataEncoding sizeInBits="{bits}"/>
               </IntegerParameterType>"#
        )
    };
    let set = |ty: &str, params: &str| {
        format!(
            r#"<TelemetryMetaData><ParameterTypeSet>{ty}</ParameterTypeSet>
               <ParameterSet>{params}</ParameterSet></TelemetryMetaData>"#
        )
    };
    let x = r#"<Parameter name="X" parameterTypeRef="T"/>"#;
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
             name="Sat"><TelemetryMetaData><ContainerSet>
             <SequenceContainer name="P"><EntryList>
               <ContainerRefEntry containerRef="A/B/Q"/></EntryList>
             </SequenceContainer></ContainerSet></TelemetryMetaData>
           <SpaceSystem name="X">{}</SpaceSystem>
           <SpaceSystem name="A">{}
             <SpaceSystem name="A">{}</SpaceSystem>
             <SpaceSystem name="B"><TelemetryMetaData><ContainerSet>
               <SequenceContainer name="Q"><EntryList>
                 <ParameterRefEntry parameterRef="{ref_}"/></EntryList>
               </SequenceContainer></ContainerSet></TelemetryMetaData>
             </SpaceSystem></SpaceSystem></SpaceSystem>"#,
        set(&u("T", 8), r#"<Parameter name="Y" parameterTypeRef="T"/>"#),
        set(&u("T", 8), x),
        set(&u("T", 16), x),
    )
}

/// Reads a mission of [`paths`] and gives which parameter a packet of P
/// sets.
///
/// # Arguments
///
/// * `ref_`  - The relative path.
/// * `flags` - A `--resolve-open` value on top of this version's
///             defaults.
///
/// # Returns
///
/// The parameter's path, or why the mission can't be read.
fn path_names(ref_: &str, flags: &str) -> String {
    // The two bytes unpacked are more than an 8-bit X takes.
    let trailing = "trailing-data:ignore-trailing";
    let r = Resolutions::parse(xtce::given([flags, trailing])).unwrap();
    let m =
        match Mission::read_from_with(numbered([paths(ref_).as_bytes()]), &r) {
            Ok(m) => m,
            Err(e) => return e.render(Spelling::CommandLine),
        };
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &[0x12, 0x34], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    ["/Sat/A/A/X", "/Sat/A/X", "/Sat/X/Y"]
        .into_iter()
        .filter(|n| {
            let x = m.parameter(m.top(), n).unwrap();
            store.get(x).is_some()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn relative_paths_are_searched_as_path_scope_says() {
    // From /Sat/A/B, A/X names /Sat/A/B/A/X, which isn't there; looked
    // for upward, the default, it is /Sat/A/A/X from /Sat/A, the
    // nearest, before /Sat/A/X from /Sat (undefined 91).
    for flags in ["", "path-scope:upward"] {
        // Found one SpaceSystem up, the nearest of two that name it.
        assert_eq!(path_names("A/X", flags), "/Sat/A/A/X", "{flags}");
        // Found two up, from /Sat: /Sat/A/X/Y isn't there.
        assert_eq!(path_names("X/Y", flags), "/Sat/X/Y", "{flags}");
        // Found only from the top of the tree, above every root.
        assert_eq!(path_names("Sat/X/Y", flags), "/Sat/X/Y", "{flags}");
    }
    // Under reject, each found only so is refused, naming what relaxes it.
    let reject = path_names("A/X", "path-scope:reject");
    assert!(
        reject.contains("--resolve-open path-scope:reject rejects it")
            && reject.contains("from /Sat/A/B it names nothing")
            && reject.contains("SpaceSystem /Sat/A, which encloses it")
            && reject.contains("it names /Sat/A/A/X")
            && reject.contains("upward, exact")
            && reject.contains("path-scope:tcsxtce-0 or all:tcsxtce-0"),
        "{reject}"
    );
    assert!(path_names("X/Y", "path-scope:reject")
        .contains("from SpaceSystem /Sat, which encloses it"));
    assert!(path_names("Sat/X/Y", "path-scope:reject")
        .contains("from the top of the tree, which encloses it"));
    // Under exact, as tcs-xtce 0 read it, it names only what it points
    // to from /Sat/A/B, nothing, the ordinary error.
    for flags in ["path-scope:exact", "path-scope:tcsxtce-0"] {
        let got = path_names("A/X", flags);
        assert!(
            got.contains("unresolved parameter reference 'A/X' in /Sat/A/B")
                && !got.contains("path-scope"),
            "{flags}: {got}"
        );
    }
    // A path found from its own SpaceSystem is the same under every
    // reading, so reject takes it; one found nowhere names nothing, and
    // is refused as an unresolved reference.
    for flags in ["", "path-scope:exact", "path-scope:reject"] {
        assert_eq!(path_names("../A/X", flags), "/Sat/A/A/X", "{flags}");
        assert_eq!(path_names("../../X/Y", flags), "/Sat/X/Y", "{flags}");
        let got = path_names("Z/X", flags);
        assert!(
            got.contains("unresolved parameter reference 'Z/X'")
                && !got.contains("path-scope"),
            "{flags}: {got}"
        );
    }
}

/// An 8-bit unsigned parameter type, U8.
const U8: &str = r#"<IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

/// Decodes a packet of P and encodes it again.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet, perhaps with bytes after it.
///
/// # Returns
///
/// The bytes encoding gives.
fn again(m: &Mission, data: &[u8]) -> Vec<u8> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Buffer::with_capacity(64);
    m.pack(p, &store, &mut out).unwrap().to_vec()
}

#[test]
fn repeat_counts() {
    // XTCE 1.3: a Count of 2 is two entries, though the Element
    // Description (5.3.3) says the entry and two repeats, three
    // (contradictory 15).
    let doc = |count: &str| {
        container(
            U8,
            r#"<Parameter name="N" parameterTypeRef="U8"/>
               <Parameter name="X" parameterTypeRef="U8"/>"#,
            &format!(
                r#"<ParameterRefEntry parameterRef="N"/>
                   <ParameterRefEntry parameterRef="X"><RepeatEntry>
                   <Count>{count}</Count></RepeatEntry></ParameterRefEntry>"#
            ),
        )
    };
    let fixed = doc("<FixedValue>2</FixedValue>");
    let data = [1, 2, 3, 4];
    assert_eq!(again(&read(&fixed, ""), &data), [1, 2, 3]);
    let dynamic =
        doc(r#"<DynamicValue><ParameterInstanceRef parameterRef="N"/>
           </DynamicValue>"#);
    assert_eq!(again(&read(&dynamic, ""), &[2, 7, 8, 9]), [2, 7, 8]);
    // A Count of 0 isn't positive.
    let zero = doc("<FixedValue>0</FixedValue>");
    assert!(refusal(&zero, "").contains("is not positive"));
}

#[test]
fn repeated_segments_count_as_other_repeats() {
    // A repeated segment's Count is read as any other RepeatEntry's.
    let doc = |count: i64| {
        container(
            U8,
            r#"<Parameter name="X" parameterTypeRef="U8"/>"#,
            &format!(
                r#"<ParameterSegmentRefEntry parameterRef="X"
                   sizeInBits="4"><RepeatEntry><Count>
                   <FixedValue>{count}</FixedValue></Count></RepeatEntry>
                   </ParameterSegmentRefEntry>"#
            ),
        )
    };
    assert_eq!(again(&read(&doc(2), ""), &[0xab]), [0xab]);
    // A Count of 1 is one segment, half of X.
    assert_ne!(again(&read(&doc(1), ""), &[0xab]), [0xab]);
}

#[test]
fn the_default_range_form() {
    // Outside, the schema's default, whatever the Element Description's
    // 4.3.2.3.7.6 says (contradictory 33).
    let doc = container(
        &U8.replace(
            "</IntegerParameterType>",
            r#"<DefaultAlarm><StaticAlarmRanges>
                 <WarningRange minInclusive="0" maxInclusive="10"/>
               </StaticAlarmRanges></DefaultAlarm></IntegerParameterType>"#,
        ),
        r#"<Parameter name="X" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
    );
    let outside = read(&doc, "");
    assert_eq!(level(&outside, &[5]), "Some(Normal)");
    assert_eq!(level(&outside, &[20]), "Some(Warning)");
}

#[test]
fn instance_zero() {
    // N twice, then D of N bytes: the last N, as the Element Description
    // (3.4.4) says, or the first, as the schema says.
    let doc = container(
        &format!(
            r#"{U8}<BinaryParameterType name="B"><BinaryDataEncoding>
               <SizeInBits><DynamicValue>
                 <ParameterInstanceRef parameterRef="N"/>
                 <LinearAdjustment slope="8"/></DynamicValue></SizeInBits>
               </BinaryDataEncoding></BinaryParameterType>"#
        ),
        r#"<Parameter name="N" parameterTypeRef="U8"/>
           <Parameter name="D" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="N"/>
           <ParameterRefEntry parameterRef="N"/>
           <ParameterRefEntry parameterRef="D"/>"#,
    );
    let data = [1, 2, 0xaa, 0xbb];
    assert_eq!(again(&read(&doc, ""), &data), data);
    let first = read(&doc, "instance-zero:first-in-packet");
    assert_eq!(again(&first, &data), [1, 2, 0xaa]);
}

/// A document whose packet P holds N twice, then D, binary data of as
/// many bytes as an instance of N says.
///
/// # Arguments
///
/// * `instance` - The instance of N D's size is from.
///
/// # Returns
///
/// The document.
fn sized_by_instance(instance: i64) -> String {
    container(
        &format!(
            r#"{U8}<BinaryParameterType name="B"><BinaryDataEncoding>
               <SizeInBits><DynamicValue>
                 <ParameterInstanceRef parameterRef="N"
                   instance="{instance}"/>
                 <LinearAdjustment slope="8"/></DynamicValue></SizeInBits>
               </BinaryDataEncoding></BinaryParameterType>"#
        ),
        r#"<Parameter name="N" parameterTypeRef="U8"/>
           <Parameter name="D" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="N"/>
           <ParameterRefEntry parameterRef="N"/>
           <ParameterRefEntry parameterRef="D"/>"#,
    )
}

#[test]
fn instance_past() {
    // Undefined 90: instance -1 of N, the N before the last in the packet
    // under from-latest, as tcs-xtce 0 read it, and the N before instance
    // 0 under from-instance-zero; reject refuses it only where the two
    // differ, which they don't under instance-zero:last.
    let doc = sized_by_instance(-1);
    let data = [1, 2, 0xaa, 0xbb];
    for flags in [
        "instance-past:from-latest",
        "instance-past:from-latest,instance-zero:first-in-packet",
        "instance-past:from-latest,instance-zero:reject",
        "instance-past:reject",
        "instance-past:from-instance-zero",
    ] {
        assert_eq!(refusal(&doc, flags), "", "{flags}");
        assert_eq!(again(&read(&doc, flags), &data), [1, 2, 0xaa], "{flags}");
    }
    // Where instance 0 is the first N, nothing comes before it; where
    // instance-zero refuses instance 0, it has no place to count from.
    for zero in ["first-in-packet", "reject"] {
        let got = refusal(
            &doc,
            &format!("instance-past:reject,instance-zero:{zero}"),
        );
        assert!(got.contains("instance-past:reject rejects it"), "{got}");
        assert!(got.contains("(undefined 90)"), "{got}");
        assert!(got.contains("from-latest"), "{got}");
    }
    let got = refusal(
        &doc,
        "instance-past:from-instance-zero,instance-zero:first-in-packet",
    );
    assert!(got.contains("none comes 1 before it"), "{got}");
    assert!(
        got.contains("instance-past:from-latest counts back"),
        "{got}"
    );
    let got = refusal(
        &doc,
        "instance-past:from-instance-zero,instance-zero:reject",
    );
    assert!(got.contains("instance-zero:reject rejects it"), "{got}");
    // This version's defaults refuse it.
    match Mission::read_from_with(
        numbered([doc.as_bytes()]),
        &Resolutions::default(),
    ) {
        Err(Error::Unsupported(m)) => {
            assert!(m.contains("instance-past:reject"), "{m}")
        }
        other => panic!("by default {other:?}"),
    }
    // With N once, neither reading finds an N before it, so reject
    // doesn't apply, and the packet's lack of one is refused.
    let once = doc.replacen(r#"<ParameterRefEntry parameterRef="N"/>"#, "", 1);
    for flags in [
        "instance-past:reject,instance-zero:first-in-packet",
        "instance-past:from-latest",
    ] {
        let got = refusal(&once, flags);
        assert!(got.contains("which the packet holds 1 time"), "{got}");
        assert!(!got.contains("rejects it"), "{got}");
    }
    // The most negative instance is refused, not overflowed, under every
    // reading.
    for flags in [
        "instance-past:reject",
        "instance-past:from-latest",
        "instance-past:from-instance-zero",
        "instance-past:from-instance-zero,instance-zero:first-in-packet",
    ] {
        let got = refusal(&sized_by_instance(i64::MIN), flags);
        assert!(got.contains("which the packet holds 2 times"), "{got}");
    }
    // A positive instance, a value yet to come, is refused under every
    // reading.
    for flags in [
        "instance-past:reject",
        "instance-past:from-latest",
        "instance-past:from-instance-zero",
    ] {
        let got = refusal(&sized_by_instance(1), flags);
        assert!(got.contains("a value yet to come"), "{flags}: {got}");
    }
}

#[test]
fn dynamic_container_matching_is_read() {
    // Main includes abstract Abs, from which CA derives: the Element
    // Description (4.3.4.8.5.2) includes CA if its criteria match, as
    // tcs-xtce does with no option (contradictory 22).
    let doc = container(
        U8,
        r#"<Parameter name="X" parameterTypeRef="U8"/>
           <Parameter name="Id" parameterTypeRef="U8"/>"#,
        r#"<ContainerRefEntry containerRef="Abs"/>"#,
    )
    .replace(
        "</ContainerSet>",
        r#"<SequenceContainer name="Abs" abstract="true"><EntryList>
             <ParameterRefEntry parameterRef="X"/></EntryList>
           </SequenceContainer>
           <SequenceContainer name="CA"><EntryList>
             <ParameterRefEntry parameterRef="Id"/></EntryList>
             <BaseContainer containerRef="Abs"><RestrictionCriteria>
               <Comparison parameterRef="X" value="1"/>
             </RestrictionCriteria></BaseContainer></SequenceContainer>
           </ContainerSet>"#,
    );
    let got = refusal(&doc, "");
    assert!(got.is_empty(), "{got}");
}

/// Reads [`rounded_doc`] with resolutions, and with
/// `calibrator-inverse:invert`, as its tests pack C from its engineering
/// value, through its calibrator inverted (undefined 158).
///
/// # Arguments
///
/// * `signed` - C's type's signed attribute.
/// * `flags`  - A `--resolve-open` value, or "" for none.
///
/// # Returns
///
/// The mission.
fn read_rounded(signed: &str, flags: &str) -> Mission {
    let invert = "calibrator-inverse:invert";
    let all = if flags.is_empty() {
        invert.to_string()
    } else {
        format!("{flags},{invert}")
    };
    read(&rounded_doc(signed), &all)
}

/// A mission whose container P holds C, an 8-bit integer calibrated as
/// half its raw value, of an engineering type signed or not, then F, a
/// float on an 8-bit signed integer encoding with no calibrator.
///
/// # Arguments
///
/// * `signed` - C's type's signed attribute.
///
/// # Returns
///
/// The document.
fn rounded_doc(signed: &str) -> String {
    container(
        &format!(
            r#"<IntegerParameterType name="CT" signed="{signed}"
                 sizeInBits="8"><IntegerDataEncoding sizeInBits="8"
                 encoding="twosComplement"><DefaultCalibrator>
                 <PolynomialCalibrator><Term coefficient="0.5" exponent="1"/>
                 </PolynomialCalibrator></DefaultCalibrator>
               </IntegerDataEncoding></IntegerParameterType>
               <FloatParameterType name="FT"><IntegerDataEncoding
                 sizeInBits="8" encoding="twosComplement"/>
               </FloatParameterType>"#
        ),
        r#"<Parameter name="C" parameterTypeRef="CT"/>
           <Parameter name="F" parameterTypeRef="FT"/>"#,
        r#"<ParameterRefEntry parameterRef="C"/>
           <ParameterRefEntry parameterRef="F"/>"#,
    )
}

/// Decodes C from a raw value, as text.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `raw` - C's raw byte.
///
/// # Returns
///
/// C's value, or the error.
fn decoded_c(m: &Mission, raw: u8) -> String {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    if let Err(e) = m.unpack(p, &[raw, 0], &mut scratch) {
        return format!("{e}");
    }
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let c = m.parameter(m.top(), "/Sat/C").unwrap();
    format!("{:?}", store.get(c).unwrap())
}

/// Encodes P with C and F set, giving their bytes.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `c` - C's value.
/// * `f` - F's value.
///
/// # Returns
///
/// The bytes, or the error.
fn encoded(m: &Mission, c: i128, f: f64) -> String {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    store
        .set(m.parameter(m.top(), "/Sat/C").unwrap(), Datum::Int(c))
        .unwrap();
    store
        .set(m.parameter(m.top(), "/Sat/F").unwrap(), Datum::Float(f))
        .unwrap();
    let mut out = Buffer::with_capacity(16);
    match m.pack(p, &store, &mut out) {
        Ok(b) => format!("{b:02x?}"),
        Err(e) => format!("{e}"),
    }
}

#[test]
fn rounding() {
    // As Yamcs does: a calibrated value half up, Math.round, and a float
    // into an integer encoding without a calibrator towards zero; or half
    // away from zero everywhere.
    let yamcs = read_rounded("true", "");
    let away = read_rounded("true", "calibrated-rounding:half-away");
    let int = |v: i128| format!("{:?}", Datum::Int(v));
    // Raw 5 is 2.5; raw -5 is -2.5; raw -1 is -0.5.
    assert_eq!(decoded_c(&yamcs, 5), int(3));
    assert_eq!(decoded_c(&away, 5), int(3));
    assert_eq!(decoded_c(&yamcs, 0xfb), int(-2));
    assert_eq!(decoded_c(&away, 0xfb), int(-3));
    assert_eq!(decoded_c(&yamcs, 0xff), int(0));
    assert_eq!(decoded_c(&away, 0xff), int(-1));
    // Encoding C through the inverse calibrator, 2 * value, is exact; F,
    // 2.5 and -2.5, is truncated or rounded.
    assert_eq!(encoded(&yamcs, 3, 2.5), "[06, 02]");
    assert_eq!(encoded(&away, 3, 2.5), "[06, 03]");
    assert_eq!(encoded(&yamcs, 3, -2.5), "[06, fe]");
    assert_eq!(encoded(&away, 3, -2.5), "[06, fd]");
    // A calibrated value of an unsigned type that rounds below 0 is out
    // of range under either rounding, where Yamcs makes it 0: raw -7 is
    // -3.5.  One that rounds to 0, raw -1, -0.5 under half up, is 0.
    let yamcs = read_rounded("false", "");
    let away = read_rounded("false", "calibrated-rounding:half-away");
    for m in [&yamcs, &away] {
        let got = decoded_c(m, 0xf9);
        assert!(got.contains("outside its valid range"), "{got}");
    }
    assert_eq!(decoded_c(&yamcs, 0xff), int(0));
}

#[test]
fn rounding_half_even_and_toward_zero() {
    // Half to even, IEEE 754's default, and towards zero, as C casts a
    // float to an integer, everywhere: calibrated or not.
    let even = read_rounded("true", "calibrated-rounding:half-even");
    let zero = read_rounded("true", "calibrated-rounding:toward-zero");
    let int = |v: i128| format!("{:?}", Datum::Int(v));
    // Raw 5 is 2.5; raw 7 is 3.5; raw -5 is -2.5; raw -1 is -0.5; raw -7
    // is -3.5.
    for (raw, e, z) in [
        (5, 2, 2),
        (7, 4, 3),
        (0xfb, -2, -2),
        (0xff, 0, 0),
        (0xf9, -4, -3),
    ] {
        assert_eq!(decoded_c(&even, raw), int(e), "half-even, {raw:#x}");
        assert_eq!(decoded_c(&zero, raw), int(z), "toward-zero, {raw:#x}");
    }
    // F, a float in an integer encoding without a calibrator.
    for (f, e, z) in [
        (2.5, "[06, 02]", "[06, 02]"),
        (3.5, "[06, 04]", "[06, 03]"),
        (-2.5, "[06, fe]", "[06, fe]"),
        (-3.5, "[06, fc]", "[06, fd]"),
        (2.7, "[06, 03]", "[06, 02]"),
    ] {
        assert_eq!(encoded(&even, 3, f), e, "half-even, {f}");
        assert_eq!(encoded(&zero, 3, f), z, "toward-zero, {f}");
    }
}

/// Encodes a lone value of FT, outside any container.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `f` - The value.
///
/// # Returns
///
/// The byte it encodes to.
fn lone_f(m: &Mission, f: f64) -> u8 {
    let ft = m.parameter_type(m.top(), "/Sat/FT").unwrap();
    let mut space = m.value_space(&ft);
    let mut out = [0u8; 1];
    m.encode(&ft, &[Datum::Float(f)], &mut space, &mut out)
        .unwrap();
    out[0]
}

#[test]
fn rounding_is_each_missions_own() {
    let yamcs = read_rounded("true", "");
    let away = read_rounded("true", "calibrated-rounding:half-away");
    // A lone value is rounded as its mission says, whatever was packed
    // last.
    for _ in 0..2 {
        assert_eq!(encoded(&away, 3, 2.5), "[06, 03]");
        assert_eq!(lone_f(&yamcs, 2.5), 0x02);
        assert_eq!(encoded(&yamcs, 3, 2.5), "[06, 02]");
        assert_eq!(lone_f(&away, 2.5), 0x03);
    }
    // Threads packing both missions at once each get their mission's.
    std::thread::scope(|s| {
        for i in 0..4 {
            let (yamcs, away) = (&yamcs, &away);
            s.spawn(move || {
                for k in 0..200 {
                    if (i + k) % 2 == 0 {
                        assert_eq!(encoded(yamcs, 3, -2.5), "[06, fe]");
                    } else {
                        assert_eq!(encoded(away, 3, -2.5), "[06, fd]");
                    }
                }
            });
        }
    });
}

/// Asserts that an issue's `reject` rejects a document, naming the issue
/// and the pins that take tcs-xtce 0's reading, and takes another; that
/// this version's defaults reject the first too; and that the pins take
/// it.
///
/// # Arguments
///
/// * `bad`    - A document the issue's readings differ on.
/// * `fine`   - One they agree on.
/// * `reject` - The issue's `reject`, as `issue:reject`.
fn assert_rejects(bad: &str, fine: &str, reject: &str) {
    let got = refusal(bad, reject);
    assert!(got.contains(&format!("{reject} rejects it")), "{got}");
    assert_eq!(refusal(fine, reject), "", "{reject}");
    let tag = reject.strip_suffix(":reject").unwrap();
    let pins = format!("{tag}:tcsxtce-0 or all:tcsxtce-0");
    assert!(got.contains(&pins), "{got}");
    match Mission::read_from_with(
        numbered([bad.as_bytes()]),
        &Resolutions::default(),
    ) {
        Err(Error::Unsupported(_)) => {}
        other => panic!("{tag}: by default {other:?}"),
    }
    assert_eq!(refusal(bad, &format!("{tag}:tcsxtce-0")), "", "{tag}");
    assert_eq!(refusal(bad, ""), "", "{tag}");
}

#[test]
fn reject_takes_only_documents_the_readings_agree_on() {
    // A derived meta-command's CommandContainer without a BaseContainer
    // (contradictory 25).
    let ping = commands(&format!(
        r#"{CMD}
      <MetaCommand name="Ping">
        <BaseMetaCommand metaCommandRef="Cmd"><ArgumentAssignmentList>
          <ArgumentAssignment argumentName="Op" argumentValue="1"/>
        </ArgumentAssignmentList></BaseMetaCommand>
        <CommandContainer name="PingC"><EntryList>
          <FixedValueEntry binaryValue="AA" sizeInBits="8"/>
        </EntryList></CommandContainer>
      </MetaCommand>
    </MetaCommandSet>"#
    ));
    // It is its own entries alone (contradictory 25), taken by this
    // version's defaults, which used to refuse it.
    // A FixedValueEntry's check when decoding (undefined 10), and how a
    // repeated value is encoded (ambiguous 107), are other points.
    let taken = |text: &str| {
        let others = ["fixed-value-check:ignore", "repeat-encode:each-copy"];
        Mission::read_from_with(
            numbered([text.as_bytes()]),
            &Resolutions::parse(others).unwrap(),
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    };
    assert_eq!(taken(&ping), Ok(()));
    // A name found only in an enclosing SpaceSystem (contradictory 29).
    assert_rejects(&nested("X"), &nested("../X"), "name-scope:reject");
    // Any RepeatEntry (contradictory 15).
    let entries = |more: &str| {
        container(
            U8,
            r#"<Parameter name="N" parameterTypeRef="U8"/>"#,
            &format!(r#"<ParameterRefEntry parameterRef="N">{more}"#),
        )
    };
    // Its Count is the number of entries (contradictory 15), taken by
    // this version's defaults, which used to refuse it.
    assert_eq!(
        taken(&entries(
            "<RepeatEntry><Count><FixedValue>2</FixedValue></Count>\
             </RepeatEntry></ParameterRefEntry>",
        )),
        Ok(())
    );
    // Instance 0 of a value the packet holds twice (contradictory 28).
    let sized = |ns: &str| {
        container(
            &format!(
                r#"{U8}<BinaryParameterType name="B"><BinaryDataEncoding>
                   <SizeInBits><DynamicValue>
                     <ParameterInstanceRef parameterRef="N"/>
                     <LinearAdjustment slope="8"/></DynamicValue>
                   </SizeInBits></BinaryDataEncoding>
                   </BinaryParameterType>"#
            ),
            r#"<Parameter name="N" parameterTypeRef="U8"/>
               <Parameter name="D" parameterTypeRef="B"/>"#,
            &format!(r#"{ns}<ParameterRefEntry parameterRef="D"/>"#),
        )
    };
    let n = r#"<ParameterRefEntry parameterRef="N"/>"#;
    assert_rejects(
        &sized(&format!("{n}{n}")),
        &sized(n),
        "instance-zero:reject",
    );
    // A negative instance (undefined 90): see instance_past, as the
    // readings agree under tcs-xtce 0's instance-zero:last.
}
