use std::fs::File;
use tcsxtce_parse::dynxtce::Mission;
fn main() {
    for p in std::env::args().skip(1) {
        match Mission::read_from([File::open(&p).unwrap()]) {
            Ok(m) => {
                for u in m.unsupported() {
                    println!("{p}: {u}");
                }
                let mut n = 0;
                let _ = &mut n;
            }
            Err(e) => println!("{p}: READ {e}"),
        }
    }
}
