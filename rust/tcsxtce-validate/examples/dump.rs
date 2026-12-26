//! Prints every problem libxml2 finds in documents checked against a
//! schema, with all its fields: for working out what each kind says.

/// Reads the schema named first, and checks each document after it.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let xsd = std::fs::read_to_string(&args[0]).expect("schema");
    let s = tcsxtce_validate::Schema::read(&xsd, &args[0]).expect("ok");
    for f in &args[1..] {
        let t = std::fs::read(f).expect("doc");
        if let Err(ps) = s.validate(&t, f) {
            for p in ps {
                println!("{p:#?}");
            }
        }
    }
}
