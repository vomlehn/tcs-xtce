//! The README's examples of reading a document, which must compile and
//! run.

use tcsxtce_parse::handler::{parse, Observer, Observing};
use tcsxtce_parse::{Document, ParameterType, Result};

/// The demo mission's path.
const DEMO: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/mission/demo.xtce");

/// An observer that collects the names of the parameter types it sees.
struct Names(
    /// The names, in the order seen.
    Vec<String>,
);

impl Observer for Names {
    fn parameter_type(&mut self, v: &ParameterType) -> Result<()> {
        self.0.push(v.name.clone());
        Ok(())
    }
}

/// Reads the demo mission into a tree, by callbacks, and its digest.
#[test]
fn reading_examples() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let doc = Document::from_bytes(&std::fs::read(DEMO)?)?;
    assert_eq!(doc.root.name, "Demo");
    let mut h = Observing(Names(Vec::new()));
    parse(&std::fs::read(DEMO)?, &mut h)?;
    assert!(!h.0 .0.is_empty());
    assert_eq!(tcsxtce_parse::digest::digest_file(DEMO)?.len(), 32);
    Ok(())
}
