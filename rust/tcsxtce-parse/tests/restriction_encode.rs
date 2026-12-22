//! Checks the readings of `--resolve-open restriction-encode` (incomplete
//! 7), what encoding does with a value a container's RestrictionCriteria
//! fix that the program leaves unset, in the run-time codec: `reject`,
//! the default, and `must-give` refuse it, and `fill-missing`, tcs-xtce
//! 0's reading, fills it in. A value set to the one fixed packs under
//! every reading, and one set to another is refused under every reading.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{
    numbered, Datum, Mission, Resolutions, RunError, Store,
};

/// A mission whose container Hk derives from Header, where Header's
/// 8-bit Apid is 5, and adds the 8-bit V.
const DOC: &str = r#"<SpaceSystem
 xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
<TelemetryMetaData><ParameterTypeSet>
<IntegerParameterType name="U8" signed="false">
<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
</ParameterTypeSet><ParameterSet>
<Parameter name="Apid" parameterTypeRef="U8"/>
<Parameter name="V" parameterTypeRef="U8"/></ParameterSet>
<ContainerSet>
<SequenceContainer name="Header" abstract="true"><EntryList>
<ParameterRefEntry parameterRef="Apid"/></EntryList></SequenceContainer>
<SequenceContainer name="Hk"><EntryList>
<ParameterRefEntry parameterRef="V"/></EntryList>
<BaseContainer containerRef="Header"><RestrictionCriteria>
<Comparison parameterRef="Apid" value="5"/></RestrictionCriteria>
</BaseContainer></SequenceContainer>
</ContainerSet></TelemetryMetaData></SpaceSystem>"#;

/// Reads the mission with a reading of restriction-encode, or none.
///
/// # Arguments
///
/// * `flags` - The `--resolve-open` value, or nothing for the defaults.
///
/// # Returns
///
/// The mission.
fn read(flags: &str) -> Mission {
    let r =
        Resolutions::parse(flags.split(',').filter(|f| !f.is_empty())).unwrap();
    Mission::read_from_with(numbered([DOC.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Packs Hk with V 9, and Apid as given.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `apid` - Apid's value, or `None` to leave it unset.
///
/// # Returns
///
/// The bytes, or why they couldn't be packed, as the error and its text,
/// boxed as they are large.
///
/// # Errors
///
/// The packing's `RunError`, with its text, when a value is refused.
fn pack(
    m: &Mission,
    apid: Option<i64>,
) -> Result<Vec<u8>, Box<(RunError, String)>> {
    let hk = m.container(m.top(), "/Sat/Hk").unwrap();
    let mut store: Store = m.store();
    store
        .set(m.parameter(m.top(), "/Sat/V").unwrap(), Datum::Int(9))
        .unwrap();
    if let Some(a) = apid {
        let slot = m.parameter(m.top(), "/Sat/Apid").unwrap();
        store.set(slot, Datum::Int(a.into())).unwrap();
    }
    let mut out = Buffer::with_capacity(8);
    m.pack(hk, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| Box::new((e.clone(), m.describe(&e))))
}

#[test]
fn an_unset_fixed_value_is_read_as_each_reading_says() {
    for flags in [
        "restriction-encode:fill-missing",
        "restriction-encode:tcsxtce-0",
        "all:tcsxtce-0",
    ] {
        assert_eq!(pack(&read(flags), None), Ok(vec![5, 9]), "{flags}");
    }
    let (e, text) =
        *pack(&read("restriction-encode:must-give"), None).unwrap_err();
    assert!(matches!(e, RunError::NotGiven { .. }), "{e:?}");
    assert!(text.starts_with("/Sat/Apid isn't set"), "{text}");
    assert!(text.contains("/Sat/Hk requires"), "{text}");
    assert!(text.contains("restriction-encode:must-give"), "{text}");
    assert!(text.contains("restriction-encode:fill-missing"), "{text}");
    // reject, the default, refuses it too, naming the issue; reading the
    // mission isn't refused.
    for flags in ["", "restriction-encode:reject"] {
        let (e, text) = *pack(&read(flags), None).unwrap_err();
        assert!(matches!(e, RunError::NotGiven { .. }), "{e:?}");
        assert!(text.contains("(incomplete 7)"), "{text}");
        assert!(text.contains("restriction-encode:reject"), "{text}");
    }
}

#[test]
fn a_set_fixed_value_is_read_alike_under_every_reading() {
    for r in ["reject", "fill-missing", "must-give"] {
        let m = read(&format!("restriction-encode:{r}"));
        assert_eq!(pack(&m, Some(5)), Ok(vec![5, 9]), "{r}");
        let (e, _) = *pack(&m, Some(6)).unwrap_err();
        assert!(matches!(e, RunError::Requires { .. }), "{r}: {e:?}");
    }
}

#[test]
fn an_argument_assignment_is_filled_in_under_every_reading() {
    // An ArgumentAssignment isn't a RestrictionCriteria: its value is
    // filled in whatever restriction-encode says.
    let doc = xtce::mission(
        "",
        r#"<ArgumentTypeSet><IntegerArgumentType name="U8"
        signed="false"><IntegerDataEncoding sizeInBits="8"/>
        </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>
        <MetaCommand name="Base" abstract="true"><ArgumentList>
        <Argument name="Op" argumentTypeRef="U8"/></ArgumentList>
        <CommandContainer name="BaseC"><EntryList>
        <ArgumentRefEntry argumentRef="Op"/></EntryList>
        </CommandContainer></MetaCommand>
        <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base">
        <ArgumentAssignmentList><ArgumentAssignment argumentName="Op"
        argumentValue="3"/></ArgumentAssignmentList></BaseMetaCommand>
        </MetaCommand></MetaCommandSet>"#,
    );
    for r in ["reject", "fill-missing", "must-give"] {
        let flags = format!("restriction-encode:{r}");
        let m = xtce::runtime(&doc, &flags);
        let d = m.meta_command(m.top(), "/Sat/D").unwrap();
        let mut out = Buffer::with_capacity(8);
        let got = m.pack(d, &m.store(), &mut out).map(|b| b.to_vec());
        assert_eq!(got, Ok(vec![3]), "{flags}");
    }
}

/// A mission whose meta-command Cmd's CommandContainer extends `base`,
/// fixing its 8-bit Apid at 5 with a RestrictionCriteria, and adds the
/// 8-bit argument Op; telemetry's Header places Apid, and Hk extends it,
/// fixing Apid at 5 too.
///
/// # Arguments
///
/// * `base`     - The container Cmd's CommandContainer extends.
/// * `criteria` - Whether Cmd's CommandContainer gives its own
///                RestrictionCriteria.
///
/// # Returns
///
/// The XTCE document.
fn command_doc(base: &str, criteria: bool) -> String {
    let own = if criteria {
        r#"<RestrictionCriteria><Comparison parameterRef="Apid"
        value="5"/></RestrictionCriteria>"#
    } else {
        ""
    };
    format!(
        r#"<SpaceSystem
 xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat">
<TelemetryMetaData><ParameterTypeSet>
<IntegerParameterType name="U8" signed="false">
<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
</ParameterTypeSet><ParameterSet>
<Parameter name="Apid" parameterTypeRef="U8"/></ParameterSet>
<ContainerSet>
<SequenceContainer name="Header" abstract="true"><EntryList>
<ParameterRefEntry parameterRef="Apid"/></EntryList></SequenceContainer>
<SequenceContainer name="Hk" abstract="true"><EntryList/>
<BaseContainer containerRef="Header"><RestrictionCriteria>
<Comparison parameterRef="Apid" value="5"/></RestrictionCriteria>
</BaseContainer></SequenceContainer>
</ContainerSet></TelemetryMetaData>
<CommandMetaData><ArgumentTypeSet><IntegerArgumentType name="A8"
signed="false"><IntegerDataEncoding sizeInBits="8"/>
</IntegerArgumentType></ArgumentTypeSet>
<MetaCommandSet><MetaCommand name="Cmd"><ArgumentList>
<Argument name="Op" argumentTypeRef="A8"/></ArgumentList>
<CommandContainer name="CmdC"><EntryList>
<ArgumentRefEntry argumentRef="Op"/></EntryList>
<BaseContainer containerRef="{base}">{own}</BaseContainer>
</CommandContainer></MetaCommand></MetaCommandSet>
<CommandContainerSet>
<CommandContainer name="CmdHeader" abstract="true"><EntryList>
<ParameterRefEntry parameterRef="Apid"/></EntryList></CommandContainer>
</CommandContainerSet>
</CommandMetaData></SpaceSystem>"#
    )
}

/// Packs meta-command Cmd with Op 9, leaving Apid unset.
///
/// # Arguments
///
/// * `doc`   - The document.
/// * `flags` - The `--resolve-open` value, or nothing for the defaults.
///
/// # Returns
///
/// The bytes.
///
/// # Errors
///
/// The packing's error, such as `NotGiven` for Apid left unset where
/// the reading refuses it.
///
/// # Panics
///
/// If the flags or the document are refused.
fn pack_command(doc: &str, flags: &str) -> Result<Vec<u8>, RunError> {
    // Op is always set, so how an argument with no value is sent
    // (undefined 37) doesn't matter.
    let given = std::iter::once("argument-no-value:zero")
        .chain(flags.split(',').filter(|f| !f.is_empty()));
    let r = Resolutions::parse(given).unwrap();
    let m = Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"));
    let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    let mut store: Store = m.store();
    let op = m.argument(cmd, "Op").unwrap();
    store.set(op, Datum::Int(9)).unwrap();
    let mut out = Buffer::with_capacity(8);
    m.pack(cmd, &store, &mut out).map(|b| b.to_vec())
}

#[test]
fn a_command_containers_fixed_value_is_filled_in_under_every_reading() {
    // The Element Description says that in CommandMetaData a
    // RestrictionCriteria is an assertion whose values the system finds
    // (660.1-G-2, 4.4.5.2.4.8, p. 4-168), which settles incomplete 7 for
    // a command: Apid, unset, is packed as the 5 the criterion fixes,
    // whatever restriction-encode says.
    let doc = command_doc("CmdHeader", true);
    for flags in [
        "",
        "restriction-encode:reject",
        "restriction-encode:must-give",
        "restriction-encode:fill-missing",
    ] {
        assert_eq!(pack_command(&doc, flags), Ok(vec![5, 9]), "{flags}");
    }
}

#[test]
fn a_telemetry_containers_fixed_value_in_a_command_is_left_open() {
    // Hk's RestrictionCriteria is in TelemetryMetaData, though Cmd's
    // container extends Hk: what the Element Description says of
    // CommandMetaData doesn't reach it, so restriction-encode reads it.
    let doc = command_doc("Hk", false);
    for flags in ["", "restriction-encode:reject"] {
        let got = pack_command(&doc, flags);
        assert!(matches!(got, Err(RunError::NotGiven { .. })), "{got:?}");
    }
    assert_eq!(
        pack_command(&doc, "restriction-encode:fill-missing"),
        Ok(vec![5, 9])
    );
}
