//! Tests commands whose packets hold part of an array argument, by an
//! ArrayArgumentRefEntry with a DimensionList, on
//! `tests/mission/array-arg-subset.xtce`, in the generated Rust, C and
//! Python. The program gives a command's arguments, so each command's
//! field holds the whole argument G, as the run-time codec's slots do
//! (`rust/tcsxtce-parse/tests/array_arg_subset.rs` tests it): encoding
//! takes the elements the packet holds from it, at the indexes of the
//! argument's type, and decoding puts them back, the other elements
//! being those the field starts with. Each language is tested with the
//! last index fastest and with the first fastest (`--resolve-open
//! array-order`), the Rust with no allocation too, and the C and Python
//! with G starting with a value. The Makefile generates the Rust; the C
//! and Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with the last index fastest.
#[path = "mission/array_arg_subset.rs"]
mod aas;

/// The mission's Rust, generated with the first index fastest.
#[path = "mission/array_arg_subset_cm.rs"]
mod aas_cm;

/// The mission's Rust, generated with the last index fastest and no
/// allocation.
#[path = "mission/array_arg_subset_fixed.rs"]
mod aas_fixed;

use support::{assert_compiles, run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{Packet, PacketError};
use xtce::{compile_with, Options};

/// The rows of G, an array of 3 rows and 4 columns.
const ROWS: usize = 3;

/// The columns of G.
const COLUMNS: usize = 4;

/// Each command, with the indexes (row, column) of the elements of G its
/// packet holds, as the document gives them: Head's rows 0 and 1 of
/// columns 0 and 1, where each dimension starts; Middle's row 1 of
/// columns 1 and 2, inside each; Tail's rows 1 and 2 of columns 2 and 3,
/// where each ends.
const COMMANDS: [(&str, &[(usize, usize)]); 3] = [
    ("Head", &[(0, 0), (0, 1), (1, 0), (1, 1)]),
    ("Middle", &[(1, 1), (1, 2)]),
    ("Tail", &[(1, 2), (1, 3), (2, 2), (2, 3)]),
];

/// Gives the value the tests give G's element at a row and column.
///
/// # Arguments
///
/// * `r` - The row.
/// * `c` - The column.
///
/// # Returns
///
/// Ten times the row, plus the column.
fn element(r: usize, c: usize) -> u8 {
    (10 * r + c) as u8
}

/// Gives the element G starts with at a row and column, where the
/// document gives it an initialValue.
///
/// # Arguments
///
/// * `r` - The row.
/// * `c` - The column.
///
/// # Returns
///
/// 100 more than [`element`].
fn start(r: usize, c: usize) -> u8 {
    100 + element(r, c)
}

/// Gives the place of G's element at a row and column among the elements
/// of the field holding G, which are in the order they are laid out.
///
/// # Arguments
///
/// * `r`            - The row.
/// * `c`            - The column.
/// * `column_major` - Whether the first index varies fastest.
///
/// # Returns
///
/// The place, from 0.
fn place(r: usize, c: usize, column_major: bool) -> usize {
    if column_major {
        c * ROWS + r
    } else {
        r * COLUMNS + c
    }
}

/// Gives the elements of G, as its field holds them, each from a
/// function of its row and column.
///
/// # Arguments
///
/// * `column_major` - Whether the first index varies fastest.
/// * `f`            - Gives an element from its row and column.
///
/// # Returns
///
/// The elements.
fn whole(column_major: bool, f: impl Fn(usize, usize) -> u8) -> Vec<u8> {
    let mut g = vec![0; ROWS * COLUMNS];
    for r in 0..ROWS {
        for c in 0..COLUMNS {
            g[place(r, c, column_major)] = f(r, c);
        }
    }
    g
}

/// Gives the bytes a command's packet holds when G's elements are given
/// by [`element`]: those the packet holds, laid out as G's are.
///
/// # Arguments
///
/// * `at`           - The indexes of the elements the packet holds.
/// * `column_major` - Whether the first index varies fastest.
///
/// # Returns
///
/// The bytes.
fn packet(at: &[(usize, usize)], column_major: bool) -> Vec<u8> {
    let mut held = at.to_vec();
    held.sort_by_key(|&(r, c)| place(r, c, column_major));
    held.into_iter().map(|(r, c)| element(r, c)).collect()
}

/// Gives G as decoding a command's packet gives it: the elements the
/// packet holds as [`element`] gives them, the others as G starts.
///
/// # Arguments
///
/// * `at`           - The indexes of the elements the packet holds.
/// * `column_major` - Whether the first index varies fastest.
/// * `initial`      - Whether G starts with the value [`start`] gives,
///                    rather than zero.
///
/// # Returns
///
/// The elements, as the field holds them.
fn decoded(
    at: &[(usize, usize)],
    column_major: bool,
    initial: bool,
) -> Vec<u8> {
    whole(column_major, |r, c| {
        if at.contains(&(r, c)) {
            element(r, c)
        } else if initial {
            start(r, c)
        } else {
            0
        }
    })
}

/// A generated command whose field G holds the argument G.
trait HasG: Packet + Default {
    /// Sets G's elements.
    ///
    /// # Arguments
    ///
    /// * `g` - The elements.
    fn set_g(&mut self, g: &[u8]);

    /// Gives G's elements.
    ///
    /// # Returns
    ///
    /// The elements.
    fn g(&self) -> Vec<u8>;
}

/// Implements [`HasG`] for the commands of a generated module, given how
/// its field G is made from a slice.
macro_rules! has_g {
    ($m:ident, $make:expr) => {
        has_g!(@one $m::Head, $make);
        has_g!(@one $m::Middle, $make);
        has_g!(@one $m::Tail, $make);
    };
    (@one $t:ty, $make:expr) => {
        impl HasG for $t {
            fn set_g(&mut self, g: &[u8]) {
                self.g = $make(g);
            }

            fn g(&self) -> Vec<u8> {
                self.g.to_vec()
            }
        }
    };
}

has_g!(aas, <[u8]>::to_vec);
has_g!(aas_cm, <[u8]>::to_vec);
has_g!(aas_fixed, |g: &[u8]| g.try_into().unwrap());

/// Encodes a command from G and decodes it again in the generated Rust.
///
/// # Arguments
///
/// * `g` - G's elements.
///
/// # Returns
///
/// The packet, and G as decoded from it.
///
/// # Errors
///
/// The error encoding gives, such as `BadSize` for a G that isn't the
/// whole argument.
///
/// # Panics
///
/// If the packet just encoded can't be decoded.
fn rust_trip<P: HasG>(g: &[u8]) -> Result<(Vec<u8>, Vec<u8>), PacketError> {
    let mut p = P::default();
    p.set_g(g);
    let bytes = p.to_bytes()?;
    let back = P::decode(&bytes).unwrap();
    Ok((bytes, back.g()))
}

/// Checks a command of the generated Rust: encoding takes the part from
/// the whole of G, decoding puts it back, and a G that isn't whole is
/// refused.
///
/// # Arguments
///
/// * `at`           - The indexes of the elements its packet holds.
/// * `column_major` - Whether the first index varies fastest.
fn check_rust<P: HasG>(at: &[(usize, usize)], column_major: bool) {
    let g = whole(column_major, element);
    let want = (packet(at, column_major), decoded(at, column_major, false));
    assert_eq!(rust_trip::<P>(&g), Ok(want), "{}", P::NAME);
    // The field holds the whole argument, not only the part.
    let err = Err(PacketError::BadSize { field: "G" });
    let part = packet(at, column_major);
    assert_eq!(rust_trip::<P>(&part), err, "{}", P::NAME);
    assert_eq!(rust_trip::<P>(&g[1..]), err, "{}", P::NAME);
}

#[test]
fn the_generated_rust_holds_the_whole_argument() {
    let [h, m, t] = COMMANDS;
    check_rust::<aas::Head>(h.1, false);
    check_rust::<aas::Middle>(m.1, false);
    check_rust::<aas::Tail>(t.1, false);
}

#[test]
fn the_generated_rust_holds_the_whole_argument_first_index_fastest() {
    let [h, m, t] = COMMANDS;
    check_rust::<aas_cm::Head>(h.1, true);
    check_rust::<aas_cm::Middle>(m.1, true);
    check_rust::<aas_cm::Tail>(t.1, true);
}

#[test]
fn the_generated_rust_without_allocation_holds_the_whole_argument() {
    let [h, m, t] = COMMANDS;
    check_rust::<aas_fixed::Head>(h.1, false);
    check_rust::<aas_fixed::Middle>(m.1, false);
    check_rust::<aas_fixed::Tail>(t.1, false);
}

/// Reads the mission.
///
/// # Arguments
///
/// * `initial` - Whether G starts with the value [`start`] gives.
///
/// # Returns
///
/// The document's text.
fn doc(initial: bool) -> String {
    let path = top().join("tests/mission/array-arg-subset.xtce");
    let text = std::fs::read_to_string(path).unwrap();
    if !initial {
        return text;
    }
    let rows: Vec<String> = (0..ROWS)
        .map(|r| {
            let row: Vec<String> =
                (0..COLUMNS).map(|c| start(r, c).to_string()).collect();
            format!("[{}]", row.join(", "))
        })
        .collect();
    let arg = r#"<Argument name="G" argumentTypeRef="GridType"/>"#;
    let with = format!(
        r#"<Argument name="G" argumentTypeRef="GridType"
            initialValue="[{}]"/>"#,
        rows.join(", ")
    );
    assert!(text.contains(arg));
    text.replace(arg, &with)
}

/// Gives the `--resolve-open` values of a test: an argument with no
/// value is sent as zero, the array order asked for, and, where G starts
/// with a value, the readings that let it: a part of G starts with the
/// elements at its indexes, and G's initialValue nests its rows.
///
/// # Arguments
///
/// * `column_major` - Whether the first index varies fastest.
/// * `initial`      - Whether G starts with a value.
///
/// # Returns
///
/// The values, separated by commas.
fn readings(column_major: bool, initial: bool) -> &'static str {
    match (column_major, initial) {
        (false, false) => "argument-no-value:zero,array-order:row-major",
        (true, false) => "argument-no-value:zero,array-order:column-major",
        (false, true) => {
            "argument-no-value:zero,array-order:row-major,\
             subset-initial:indices,json-dimensions:nested"
        }
        (true, true) => {
            "argument-no-value:zero,array-order:column-major,\
             subset-initial:indices,json-dimensions:nested"
        }
    }
}

/// Gives the lines the C and Python print for each command: the packet,
/// and G as decoded from it, in hex.
///
/// # Arguments
///
/// * `column_major` - Whether the first index varies fastest.
/// * `initial`      - Whether G starts with the value [`start`] gives.
///
/// # Returns
///
/// The text.
fn printed(column_major: bool, initial: bool) -> String {
    let hex =
        |b: &[u8]| -> String { b.iter().map(|b| format!("{b:02x}")).collect() };
    COMMANDS
        .iter()
        .map(|(_, at)| {
            let back = decoded(at, column_major, initial);
            format!("{} {}\n", hex(&packet(at, column_major)), hex(&back))
        })
        .collect()
}

/// Gives a C program that encodes each command from the whole of G,
/// decodes it again, and prints the packet and G as decoded, in hex; it
/// fails if a G that isn't whole is encoded.
///
/// # Arguments
///
/// * `column_major` - Whether the first index varies fastest.
///
/// # Returns
///
/// The program, after the header's `#include`.
fn c_main(column_major: bool) -> String {
    let g: Vec<String> = whole(column_major, element)
        .iter()
        .map(u8::to_string)
        .collect();
    format!(
        r#"#include <string.h>
static const uint8_t g[] = {{{}}};
#define ROUND_TRIP(T) do {{ \
	sat_##T p, back; \
	uint8_t buf[8]; \
	size_t len = 0; \
	sat_##T##_init(&p); \
	p.g.len = sizeof g; \
	memcpy(p.g.data, g, sizeof g); \
	if (sat_##T##_encode(&p, buf, sizeof buf, &len, NULL) != 0 \
	    || sat_##T##_decode(&back, buf, len, NULL) != 0) \
		return 1; \
	for (size_t i = 0; i < len; ++i) \
		printf("%02x", buf[i]); \
	printf(" "); \
	for (size_t i = 0; i < back.g.len; ++i) \
		printf("%02x", back.g.data[i]); \
	printf("\n"); \
	p.g.len = sizeof g - 1; \
	if (sat_##T##_encode(&p, buf, sizeof buf, &len, NULL) \
	    != XTCE_PK_BAD_SIZE) \
		return 2; \
}} while (0)

int main(void) {{
	ROUND_TRIP(Head);
	ROUND_TRIP(Middle);
	ROUND_TRIP(Tail);
	return 0;
}}
"#,
        g.join(", ")
    )
}

/// Checks the generated C of one reading.
///
/// # Arguments
///
/// * `column_major` - Whether the first index varies fastest.
/// * `initial`      - Whether G starts with the value [`start`] gives.
fn check_c(column_major: bool, initial: bool) {
    let m = compile_with(
        &[&doc(initial)],
        &Options::current(readings(column_major, initial)),
    );
    let code = c::emit(&m, "array-arg-subset.xtce", Some("sat_")).unwrap();
    if let Some(got) = run_c(&code, &c_main(column_major)) {
        assert_eq!(got, printed(column_major, initial));
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_c_holds_the_whole_argument() {
    check_c(false, false);
}

#[test]
fn the_generated_c_holds_the_whole_argument_first_index_fastest() {
    check_c(true, false);
}

#[test]
fn the_generated_c_decodes_into_the_argument_s_starting_value() {
    check_c(false, true);
}

/// Checks the generated Python of one reading.
///
/// # Arguments
///
/// * `column_major` - Whether the first index varies fastest.
/// * `initial`      - Whether G starts with the value [`start`] gives.
fn check_python(column_major: bool, initial: bool) {
    let script = format!(
        r#"import sat
from tcsxtce import packet as pk
g = {:?}
for name in ("Head", "Middle", "Tail"):
    cls = getattr(sat, name)
    data = cls(g=list(g)).to_bytes()
    back = cls.decode(data)
    print(data.hex(), bytes(back.g).hex())
    try:
        cls(g=list(g[1:])).to_bytes()
    except pk.PacketError as e:
        assert e.kind == "BadSize", e
    else:
        raise SystemExit(name + ": a G that isn't whole was encoded")
"#,
        whole(column_major, element)
    );
    let m = compile_with(
        &[&doc(initial)],
        &Options::current(readings(column_major, initial)),
    );
    let code = python::emit(&m, "array-arg-subset.xtce").unwrap();
    if let Some(out) = run_python(&code, &script) {
        assert_eq!(out, printed(column_major, initial));
    }
}

#[test]
fn the_generated_python_holds_the_whole_argument() {
    check_python(false, false);
}

#[test]
fn the_generated_python_holds_the_whole_argument_first_index_fastest() {
    check_python(true, false);
}

#[test]
fn the_generated_python_decodes_into_the_argument_s_starting_value() {
    check_python(false, true);
}
