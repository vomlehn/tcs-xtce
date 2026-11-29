//! Checks what small missions mean, one XTCE rule at a time, through the
//! run-time codec.

use tcs_dynxtce::{Datum, Mission, SetError};

/// Wraps command metadata in a mission.
///
/// # Arguments
///
/// * `tc` - The XML inside the CommandMetaData.
///
/// # Returns
///
/// The mission's document.
fn commands(tc: &str) -> String {
    format!(
        "<SpaceSystem xmlns=\"http://www.omg.org/spec/XTCE/20250214\" \
         name=\"Sat\"><CommandMetaData>{tc}</CommandMetaData></SpaceSystem>"
    )
}

/// Reads a mission from its document.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The mission.
fn read(text: &str) -> Mission {
    let m = Mission::read_from([text.as_bytes()]).unwrap();
    assert_eq!(m.unsupported(), Vec::<String>::new());
    m
}

/// A command Go with one argument X of a calibrated type, engineering
/// 10 * raw, whose ValidRangeSet is 0..10.
///
/// # Arguments
///
/// * `applies` - The ValidRangeSet's attributes, with a space before.
///
/// # Returns
///
/// The mission's document.
fn calibrated_set(applies: &str) -> String {
    commands(&format!(
        r#"<ArgumentTypeSet>
             <IntegerArgumentType name="T">
               <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                 <PolynomialCalibrator>
                   <Term coefficient="10" exponent="1"/>
                 </PolynomialCalibrator>
               </DefaultCalibrator></IntegerDataEncoding>
               <ValidRangeSet{applies}>
                 <ValidRange minInclusive="0" maxInclusive="10"/>
               </ValidRangeSet>
             </IntegerArgumentType>
           </ArgumentTypeSet>
           <MetaCommandSet><MetaCommand name="Go">
             <ArgumentList>
               <Argument name="X" argumentTypeRef="T"/>
             </ArgumentList>
             <CommandContainer name="GoC"><EntryList>
               <ArgumentRefEntry argumentRef="X"/>
             </EntryList></CommandContainer>
           </MetaCommand></MetaCommandSet>"#
    ))
}

#[test]
fn a_raw_valid_range_set_is_not_applied_calibrated() {
    // On the calibrated value by default.
    let m = read(&calibrated_set(""));
    let go = m.meta_command(m.top(), "/Sat/Go").unwrap();
    let x = m.argument(go, "X").unwrap();
    let mut store = m.store();
    assert_eq!(store.set(x, Datum::Int(50)), Err(SetError::OutOfRange));
    assert_eq!(store.set(x, Datum::Int(10)), Ok(()));
    // On the raw value, set on the set: engineering 50 is raw 5.
    let m = read(&calibrated_set(r#" validRangeAppliesToCalibrated="false""#));
    let go = m.meta_command(m.top(), "/Sat/Go").unwrap();
    let x = m.argument(go, "X").unwrap();
    let mut store = m.store();
    assert_eq!(store.set(x, Datum::Int(50)), Ok(()));
}
