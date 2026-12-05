//! Finding elements by name, for Edit > Find and Find next.
//!
//! An element's name is its `name` attribute, which is what XTCE names a
//! definition by and what Rename everywhere and Find usages work on.  A
//! name matches what is looked for when it holds it, whatever the case of
//! either, and the elements are taken in the order the outline shows them,
//! so that Find next goes down the outline and comes round to the top.

use crate::tree::{Element, Id};

/// Says whether an element's name holds what is looked for, whatever
/// the case of either.
///
/// # Arguments
///
/// * `e`      - The element.
/// * `needle` - What is looked for, already in lower case.
///
/// # Returns
///
/// True if the element has a name and it holds `needle`.
fn named_like(e: &Element, needle: &str) -> bool {
    e.get("name")
        .is_some_and(|n| n.to_lowercase().contains(needle))
}

/// Finds the next element whose name holds some text, in the outline's
/// order: the first after an element, or, from none or from the last,
/// the first in the document.
///
/// # Arguments
///
/// * `root`   - The document's root element.
/// * `needle` - What is looked for.  Nothing is found for empty text,
///              which every name would hold.
/// * `after`  - The element to look after, such as the one selected, or
///              `None` to look from the top.  It need not match, and an
///              id that is not an element of the document is looked
///              from the top for.
///
/// # Returns
///
/// The element found, or `None` if no name holds the text.
pub fn next(root: &Element, needle: &str, after: Option<Id>) -> Option<Id> {
    if needle.is_empty() {
        return None;
    }
    let needle = needle.to_lowercase();
    let order = root.in_order();
    let start = after
        .and_then(|a| order.iter().position(|e| e.id == a))
        .map_or(0, |i| i + 1);
    // From just after the element to the end, then round from the top.
    order[start..]
        .iter()
        .chain(order[..start].iter())
        .find(|e| named_like(e, &needle))
        .map(|e| e.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Document;

    /// Makes a document whose named elements are, in the outline's order,
    /// Top, Volts, Amps, battery_volts and Spare.
    ///
    /// # Returns
    ///
    /// The document.
    fn doc() -> Document {
        Document::parse(
            "<S name=\"Top\"><Types><T name=\"Volts\"/><T name=\"Amps\"/>\
             </Types><Set><P name=\"battery_volts\"/><Unnamed/></Set>\
             <P name=\"Spare\"/></S>",
        )
        .unwrap()
    }

    /// Gives the name of an element of a document, by id.
    ///
    /// # Arguments
    ///
    /// * `d`  - The document.
    /// * `id` - The element, or `None`.
    ///
    /// # Returns
    ///
    /// Its name, or `None` without an element or a name.
    fn name(d: &Document, id: Option<Id>) -> Option<String> {
        id.and_then(|id| d.element(id)).and_then(|e| e.get("name"))
    }

    #[test]
    fn finds_the_first_from_the_top_whatever_the_case() {
        let d = doc();
        let got = next(d.root(), "VOLT", None);
        assert_eq!(name(&d, got).as_deref(), Some("Volts"));
    }

    #[test]
    fn goes_on_in_the_outlines_order_and_comes_round() {
        let d = doc();
        let first = next(d.root(), "volt", None);
        let second = next(d.root(), "volt", first);
        assert_eq!(name(&d, second).as_deref(), Some("battery_volts"));
        let third = next(d.root(), "volt", second);
        assert_eq!(third, first);
    }

    #[test]
    fn looks_after_an_element_that_does_not_match() {
        let d = doc();
        let amps = next(d.root(), "amps", None);
        let got = next(d.root(), "a", amps);
        assert_eq!(name(&d, got).as_deref(), Some("battery_volts"));
    }

    #[test]
    fn finds_nothing_where_no_name_holds_it() {
        let d = doc();
        assert_eq!(next(d.root(), "watts", None), None);
        assert_eq!(next(d.root(), "", None), None);
    }

    #[test]
    fn a_single_match_finds_itself_again() {
        let d = doc();
        let spare = next(d.root(), "spare", None);
        assert!(spare.is_some());
        assert_eq!(next(d.root(), "spare", spare), spare);
    }
}
