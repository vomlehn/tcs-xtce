//! What the tests of ArgumentAssignments to parts of an argument share:
//! argument types, a document of a meta-command derived from an abstract
//! one, ArgumentAssignments, and packing the derived one with the
//! run-time codec.

// Each test file uses only some of these.
#![allow(dead_code)]

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::Mission;

use crate::xtce::{mission, runtime};

/// The argument types: U8, an 8-bit integer; B, an 8-bit boolean; AB, an
/// array of two B; AG, an aggregate of U8 members m and n; A1, an
/// aggregate of one U8 member m; AA, an array of two AG; M2, a
/// two-dimensional array of U8, two by three; and V, an array of U8 whose
/// size the argument count gives.
pub const TYPES: &str = r#"<ArgumentTypeSet>
  <IntegerArgumentType name="U8"><IntegerDataEncoding sizeInBits="8"/>
    </IntegerArgumentType>
  <BooleanArgumentType name="B" oneStringValue="true"
    zeroStringValue="false"><IntegerDataEncoding sizeInBits="8"/>
    </BooleanArgumentType>
  <ArrayArgumentType name="AB" arrayTypeRef="B"><DimensionList>
    <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
    <EndingIndex><FixedValue>1</FixedValue></EndingIndex></Dimension>
    </DimensionList></ArrayArgumentType>
  <AggregateArgumentType name="AG"><MemberList>
    <Member name="m" typeRef="U8"/><Member name="n" typeRef="U8"/>
    </MemberList></AggregateArgumentType>
  <AggregateArgumentType name="A1"><MemberList>
    <Member name="m" typeRef="U8"/></MemberList></AggregateArgumentType>
  <ArrayArgumentType name="AA" arrayTypeRef="AG"><DimensionList>
    <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
    <EndingIndex><FixedValue>1</FixedValue></EndingIndex></Dimension>
    </DimensionList></ArrayArgumentType>
  <ArrayArgumentType name="M2" arrayTypeRef="U8"><DimensionList>
    <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
    <EndingIndex><FixedValue>1</FixedValue></EndingIndex></Dimension>
    <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
    <EndingIndex><FixedValue>2</FixedValue></EndingIndex></Dimension>
    </DimensionList></ArrayArgumentType>
  <ArrayArgumentType name="V" arrayTypeRef="U8"><DimensionList>
    <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
    <EndingIndex><DynamicValue><ArgumentInstanceRef argumentRef="count"/>
    <LinearAdjustment intercept="-1"/></DynamicValue></EndingIndex>
    </Dimension></DimensionList></ArrayArgumentType>
</ArgumentTypeSet>"#;

/// Makes a document of an abstract meta-command Base, with an argument
/// `op` and an argument `x` of a type, placing `op`, and a meta-command
/// D derived from it, whose container places `x` after Base's entries.
///
/// # Arguments
///
/// * `ty`      - The type of `x`.
/// * `assigns` - The ArgumentAssignments of D's BaseMetaCommand, besides
///               `op`'s, which is 10.
/// * `entry`   - The entry of D's container that places `x`.
///
/// # Returns
///
/// The XTCE document.
pub fn derived(ty: &str, assigns: &str, entry: &str) -> String {
    mission(
        "",
        &format!(
            r#"{TYPES}<MetaCommandSet>
            <MetaCommand name="Base" abstract="true"><ArgumentList>
              <Argument name="op" argumentTypeRef="U8"/>
              <Argument name="count" argumentTypeRef="U8"/>
              <Argument name="x" argumentTypeRef="{ty}"/></ArgumentList>
              <CommandContainer name="BaseC"><EntryList>
              <ArgumentRefEntry argumentRef="op"/></EntryList>
              </CommandContainer></MetaCommand>
            <MetaCommand name="D"><BaseMetaCommand metaCommandRef="Base">
              <ArgumentAssignmentList>
              <ArgumentAssignment argumentName="op" argumentValue="10"/>
              <ArgumentAssignment argumentName="count" argumentValue="2"/>
              {assigns}</ArgumentAssignmentList></BaseMetaCommand>
              <CommandContainer name="DC"><EntryList>
              <FixedValueEntry name="Mark" binaryValue="5a"
                sizeInBits="8"/>{entry}</EntryList>
              <BaseContainer containerRef="BaseC"/></CommandContainer>
              </MetaCommand></MetaCommandSet>"#
        ),
    )
}

/// Makes an ArgumentAssignment.
///
/// # Arguments
///
/// * `name`  - Its argumentName.
/// * `value` - Its argumentValue.
///
/// # Returns
///
/// Its XML.
pub fn assign(name: &str, value: &str) -> String {
    format!(
        r#"<ArgumentAssignment argumentName="{name}" argumentValue="{value}"/>"#
    )
}

/// Makes ArgumentAssignments, one for each part.
///
/// # Arguments
///
/// * `parts` - Each part's argumentName and argumentValue.
///
/// # Returns
///
/// Their XML.
pub fn assigns(parts: &[(&str, &str)]) -> String {
    parts.iter().map(|(n, v)| assign(n, v)).collect()
}

/// The entry that places the whole of `x`.
pub const WHOLE: &str = r#"<ArgumentRefEntry argumentRef="x"/>"#;

/// Packs D, with no value set by the program.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The packet's bytes.
///
/// # Errors
///
/// The packing error's text, where D can't be packed.
///
/// # Panics
///
/// Panics if the mission has no meta-command `/Sat/D`.
pub fn pack_d(m: &Mission) -> Result<Vec<u8>, String> {
    let c = m.meta_command(m.top(), "/Sat/D").unwrap();
    let store = m.store();
    let mut out = Buffer::with_capacity(32);
    m.pack(c, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

/// Reads a document for the run-time codec and packs D.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The packet, or what packing says.
pub fn packed(text: &str) -> Result<Vec<u8>, String> {
    packed_with(text, "")
}

/// Reads a document for the run-time codec, under `--resolve-open`
/// settings, and packs D.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The settings, as `tag:reading` separated by commas.
///
/// # Returns
///
/// The packet, or what packing says.
pub fn packed_with(text: &str, flags: &str) -> Result<Vec<u8>, String> {
    pack_d(&runtime(text, flags))
}
