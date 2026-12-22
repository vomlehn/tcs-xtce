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
