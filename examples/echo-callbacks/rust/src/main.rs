//! echo-callbacks: echoes an XTCE document from the callbacks the reader
//! calls for each element, then checks that the echo matches the
//! document.
//!
//! `tcsxtce_parse::handler::parse` reads the document bottom-up, calling
//! the observer's callback for each element once its children's have been
//! called. Each callback here echoes its element: it writes the
//! element's attributes and text and, for each child element, takes the
//! text the child's callback wrote, which waits, keyed by where the child
//! starts, until then. When the root's callback has run, its echo is
//! the whole document's. `../../echo-common/echo.rs`, which echo-tree
//! shares, says what each element type's echo holds, and what the echo
//! can't reproduce.
//!
//! usage: echo-callbacks FILE.xtce

use std::collections::BTreeMap;
use std::process::ExitCode;

use tcsxtce_parse::handler::{parse, Observer, Observing};
use tcsxtce_parse::{
    ContainerSetType, EntryListType, EnumeratedParameterType,
    EnumerationListType, Error, FloatDataEncodingType, FloatParameterType,
    HeaderType, IntegerDataEncodingType, IntegerParameterType,
    ParameterPropertiesType, ParameterRefEntryType, ParameterSetType,
    ParameterType, ParameterTypeSetType, Pos, Result, SequenceContainerType,
    SpaceSystemType, TelemetryMetaDataType, UnitSetType, UnitType,
    ValueEnumerationType,
};

#[path = "../../../echo-common/echo.rs"]
mod echo;

use echo::{Children, Piece};

/// The observer that echoes: the echo of each element its callbacks have
/// written and its parent's callback has not yet taken.
#[derive(Default)]
struct Echo {
    /// Each element's echo, by the offset of its start tag's `<`.
    made: BTreeMap<usize, Piece>,
}

/// Gives the offset an element starts at.
///
/// # Arguments
///
/// * `at` - Where the element starts.
///
/// # Returns
///
/// The offset of its `<`.
///
/// # Errors
///
/// An error if the element wasn't read from the input, which the reader's
/// elements all are.
fn offset(at: Pos) -> Result<usize> {
    at.offset()
        .ok_or_else(|| Error::new("an element has no position in the input"))
}

impl Children for Echo {
    // A child's callback was called before its parent's, so its echo is
    // waiting: take it.
    fn child<T>(
        &mut self,
        at: Pos,
        _: &T,
        _: fn(&T, &mut Self) -> Result<Piece>,
    ) -> Result<Piece> {
        let o = offset(at)?;
        let p = self.made.remove(&o).ok_or_else(|| {
            Error::new(format!(
                "no callback echoed the {} at offset {o}",
                std::any::type_name::<T>()
            ))
        })?;
        if p.kind() != std::any::type_name::<T>() {
            return Err(Error::new(format!(
                "the echo at offset {o} is of a {}, not a {}",
                p.kind(),
                std::any::type_name::<T>()
            )));
        }
        Ok(p)
    }
}

impl Echo {
    /// Echoes an element in its callback, and keeps the echo for its
    /// parent's callback.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the element starts.
    /// * `v`    - The element.
    /// * `walk` - The echo of the element's type.
    ///
    /// # Errors
    ///
    /// An error if the element can't be echoed.
    fn echo<T>(
        &mut self,
        at: Pos,
        v: &T,
        walk: fn(&T, &mut Self) -> Result<Piece>,
    ) -> Result<()> {
        let p = walk(v, self)?;
        self.made.insert(offset(at)?, p);
        Ok(())
    }
}

/// The callbacks, one for each element type the sample holds; the reader
/// calls nothing for the others, whose elements the echo would then lack,
/// and the comparison would find.
impl Observer for Echo {
    fn space_system_type(&mut self, v: &SpaceSystemType) -> Result<()> {
        self.echo(v.at, v, echo::space_system)
    }

    fn header_type(&mut self, v: &HeaderType) -> Result<()> {
        self.echo(v.at, v, echo::header)
    }

    fn telemetry_meta_data_type(
        &mut self,
        v: &TelemetryMetaDataType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::telemetry)
    }

    fn parameter_type_set_type(
        &mut self,
        v: &ParameterTypeSetType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::parameter_types)
    }

    fn integer_parameter_type(
        &mut self,
        v: &IntegerParameterType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::integer_type)
    }

    fn float_parameter_type(&mut self, v: &FloatParameterType) -> Result<()> {
        self.echo(v.at, v, echo::float_type)
    }

    fn enumerated_parameter_type(
        &mut self,
        v: &EnumeratedParameterType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::enumerated_type)
    }

    fn unit_set_type(&mut self, v: &UnitSetType) -> Result<()> {
        self.echo(v.at, v, echo::units)
    }

    fn unit_type(&mut self, v: &UnitType) -> Result<()> {
        self.echo(v.at, v, echo::unit)
    }

    fn integer_data_encoding_type(
        &mut self,
        v: &IntegerDataEncodingType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::integer_encoding)
    }

    fn float_data_encoding_type(
        &mut self,
        v: &FloatDataEncodingType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::float_encoding)
    }

    fn enumeration_list_type(&mut self, v: &EnumerationListType) -> Result<()> {
        self.echo(v.at, v, echo::enumerations)
    }

    fn value_enumeration_type(
        &mut self,
        v: &ValueEnumerationType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::enumeration)
    }

    fn parameter_set_type(&mut self, v: &ParameterSetType) -> Result<()> {
        self.echo(v.at, v, echo::parameters)
    }

    fn parameter_type(&mut self, v: &ParameterType) -> Result<()> {
        self.echo(v.at, v, echo::parameter)
    }

    fn parameter_properties_type(
        &mut self,
        v: &ParameterPropertiesType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::properties)
    }

    fn container_set_type(&mut self, v: &ContainerSetType) -> Result<()> {
        self.echo(v.at, v, echo::containers)
    }

    fn sequence_container_type(
        &mut self,
        v: &SequenceContainerType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::container)
    }

    fn entry_list_type(&mut self, v: &EntryListType) -> Result<()> {
        self.echo(v.at, v, echo::entries)
    }

    fn parameter_ref_entry_type(
        &mut self,
        v: &ParameterRefEntryType,
    ) -> Result<()> {
        self.echo(v.at, v, echo::entry)
    }
}

/// Echoes a document from the reader's callbacks.
///
/// # Arguments
///
/// * `input` - The document's text.
///
/// # Returns
///
/// The echo.
///
/// # Errors
///
/// An error if the document isn't valid XTCE, or holds an element the
/// example can't echo.
fn echo_document(input: &[u8]) -> Result<String> {
    let mut h = Observing(Echo::default());
    // parse makes the tree too, as it calls the callbacks; the echo
    // doesn't use it.
    parse(input, &mut h)?;
    // The root starts before every other element, and every other
    // element's echo was taken by its parent's callback.
    let mut made = h.0.made;
    let root = made
        .pop_first()
        .map(|(_, p)| p)
        .filter(|p| p.kind() == std::any::type_name::<SpaceSystemType>())
        .ok_or_else(|| Error::new("the root SpaceSystem wasn't echoed"))?;
    if let Some((o, p)) = made.first_key_value() {
        return Err(Error::new(format!(
            "the echo of the {} at offset {o} has no parent",
            p.kind()
        )));
    }
    Ok(echo::document(root))
}

fn main() -> ExitCode {
    echo::main("echo-callbacks", echo_document)
}
