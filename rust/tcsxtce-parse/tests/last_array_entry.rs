//! Tests of `lastEntryForThisArrayInstance` on a command's array entries,
//! which the schema gives no meaning (undefined 68): `true` is refused
//! (`--resolve-open last-array-entry:reject`), `false`, its default,
//! read.

mod xtce;

use tcsxtce_parse::setting::Spelling;
use xtce::{command, mission, try_compile, Options};

/// Builds a command Go whose container holds argument X, an array of 4
/// 8-bit elements, and parameter Y, of the same type, each by an array
/// entry with some attributes.
///
/// # Arguments
///
/// * `x_attrs` - X's entry's attributes after its reference.
/// * `y_attrs` - Y's entry's attributes after its reference.
///
/// # Returns
///
/// The XTCE document.
fn entries(x_attrs: &str, y_attrs: &str) -> String {
    let dims = r#"<DimensionList><Dimension>
        <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
        <EndingIndex><FixedValue>3</FixedValue></EndingIndex>
        </Dimension></DimensionList>"#;
    let tm = format!(
        r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <ArrayParameterType name="A" arrayTypeRef="U8">{dims}
          </ArrayParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="Y" parameterTypeRef="A"/>
        </ParameterSet>"#
    );
    let tc = format!(
        r#"<ArgumentTypeSet>
          <IntegerArgumentType name="U8"><IntegerDataEncoding
            sizeInBits="8"/></IntegerArgumentType>
          <ArrayArgumentType name="A" arrayTypeRef="U8">{dims}
          </ArrayArgumentType>
        </ArgumentTypeSet><MetaCommandSet>{}</MetaCommandSet>"#,
        command(
            "Go",
            r#"<Argument name="X" argumentTypeRef="A"/>"#,
            &format!(
                r#"<ArrayArgumentRefEntry argumentRef="X"{x_attrs}/>
                   <ArrayParameterRefEntry parameterRef="Y"{y_attrs}/>"#
            ),
        )
    );
    mission(&tm, &tc)
}

/// The attribute set true.
const TRUE: &str = r#" lastEntryForThisArrayInstance="true""#;

#[test]
fn last_entry_true_is_rejected() {
    for (x, y, entry) in [
        (TRUE, "", "ArrayArgumentRefEntry X"),
        ("", TRUE, "ArrayParameterRefEntry Y"),
    ] {
        let got = match try_compile(&entries(x, y)) {
            Ok(_) => panic!("compiled, but should be refused"),
            Err(e) => e.render(Spelling::CommandLine),
        };
        assert!(got.contains(entry), "{got}");
        assert!(got.contains("undefined 68"), "{got}");
        assert!(got.contains("last-array-entry:reject rejects it"), "{got}");
    }
}

#[test]
fn last_entry_false_or_absent_is_read() {
    let f = r#" lastEntryForThisArrayInstance="false""#;
    for (x, y) in [("", ""), (f, f)] {
        let text = entries(x, y);
        if let Err(e) = xtce::try_compile_with(&[&text], &Options::default()) {
            panic!("{x}{y}: {e}");
        }
    }
}
