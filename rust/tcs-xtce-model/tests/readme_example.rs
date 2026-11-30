//! The example in the crate's README, which must compile and run.

use tcs_xtce::{Document, SpaceSystemType};
use tcs_xtce_model::compile::Compiler;

/// Runs the README's example.
#[test]
fn readme_example() -> Result<(), Box<dyn std::error::Error>> {
    let mut doc = Document::new(SpaceSystemType::default());
    doc.read_from(std::fs::File::open(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/mission/demo.xtce"
    ))?)?;
    let mut c = Compiler::new(vec![&doc.root], false, None)?;
    let mission = c.compile()?;
    println!("{} packets", mission.nodes.len());
    Ok(())
}
