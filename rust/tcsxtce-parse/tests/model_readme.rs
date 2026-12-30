//! The example in the crate's README, which must compile and run.

use tcsxtce_parse::compile::Compiler;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::{Document, SpaceSystemType};

/// Runs the README's example.
#[test]
fn readme_example() -> Result<(), Box<dyn std::error::Error>> {
    let mut doc = Document::new(SpaceSystemType::default());
    doc.read_from(std::fs::File::open(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/mission/demo.xtce"
    ))?)?;
    let mut c = Compiler::new(vec![&doc.root], false)?;
    // The demo mission reaches points XTCE leaves open, which tcs-xtce
    // rejects by default; it is read as tcs-xtce 0 read them by default,
    // its checksum fields not of whole bytes as their raw bits, and its
    // inverted stream as inverted in its levels, which tcs-xtce 0 did too.
    c.resolve = Resolutions::parse([
        "all:tcsxtce-0",
        "check-field:raw-bits",
        "invert-target:levels",
    ])?;
    let mission = c.compile()?;
    println!("{} packets", mission.nodes.len());
    Ok(())
}
