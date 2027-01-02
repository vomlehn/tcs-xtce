//! Tests, in the generated C and Python, of the sizes of the containers a
//! command's container extends: a base's SizeInBits pads its part of a
//! command only as `--resolve-open base-size-pads` says (the user's
//! decisions Q-dp-26, 2027-01-01, and Q-dp-27, 2027-01-02), and a
//! CommandContainer without a BinaryEncoding has the size of the
//! container it extends, as the Element Description's Table 4-19 says
//! (660.1-G-2, p. 4-153, and 4.4.5.2.3.4 c) and 4.4.5.2.4.9), read as
//! `--resolve-open inherited-size` says (ambiguous 9), except under
//! `whole-packet`, the tcsxtce-0 pin, which gives it none, as tcs-xtce 0
//! did. The run-time codec's cases are in
//! `tcsxtce-parse/tests/command_base_sizes.rs`, on the same commands: B,
//! whose container BC holds X; D, extending B, whose container DC extends
//! BC with Y; and E, extending B with no container of its own.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

use support::{run_c, run_python};
use tcs_xtce::emit::{c, python};
use xtce::{base_size_commands, compile_with, fixed_size, Options};

/// The readings of points the commands meet that these tests don't
/// test: padding, which decoding ignores; S's argument, sent as zero
/// when not set; and D and E, which may both match B's packets, the
/// first taken.
macro_rules! others {
    ($flags:literal) => {
        concat!(
            "unused-bits:unchecked,argument-no-value:zero,derived-match:first,",
            $flags
        )
    };
}

/// The readings tried, each with the packets of B, D and E it gives,
/// in hex, X being 1 and Y 2, and the sizes of BC and DC.
///
/// # Returns
///
/// The cases: the `--resolve-open` value, BC's and DC's BinaryEncodings,
/// and the packets.
fn cases() -> Vec<(&'static str, String, String, [&'static str; 3])> {
    vec![
        // BC's 32 bits count only where B is the packet, and E's, whose
        // packet is BC; DC's 16 count Y alone.
        (
            others!("base-size-pads:not-padded"),
            fixed_size(32),
            fixed_size(16),
            ["01000000", "010200", "01000000"],
        ),
        // As tcs-xtce 0 read it.
        (
            others!("base-size-pads:padded"),
            fixed_size(32),
            fixed_size(16),
            ["01000000", "010000000200", "01000000"],
        ),
        // DC has BC's 32 bits, counting Y alone.
        (
            others!("inherited-size:inherit-literally"),
            fixed_size(32),
            String::new(),
            ["01000000", "0102000000", "01000000"],
        ),
        // DC has none.
        (
            others!("inherited-size:not-inherited"),
            fixed_size(32),
            String::new(),
            ["01000000", "0102", "01000000"],
        ),
        // DC has none, as tcs-xtce 0 gave it (Q-dp-25: the tcsxtce-0 pin,
        // whole-packet, reproduces tcs-xtce 0 exactly).
        (
            others!("inherited-size:whole-packet"),
            fixed_size(32),
            String::new(),
            ["01000000", "0102", "01000000"],
        ),
    ]
}

#[test]
fn the_generated_python_sizes_the_commands() {
    let script = r#"import sat
for c in (sat.B(x=1), sat.D(x=1, y=2), sat.E(x=1)):
    b = c.to_bytes()
    print(b.hex(), type(c).decode(b) == c)
"#;
    for (flags, bc, dc, want) in cases() {
        let doc = base_size_commands(&bc, &dc, "", "");
        let m = compile_with(&[&doc], &Options::current(flags));
        let code = python::emit(&m, "command-base-size.xtce").unwrap();
        let Some(out) = run_python(&code, script) else {
            return;
        };
        let want: Vec<String> =
            want.iter().map(|w| format!("{w} True")).collect();
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

/// The C program: encodes B, D and E with X 1 and Y 2, printing the
/// bytes, and decodes each again, printing its values.
const C_MAIN: &str = r#"
#include <string.h>

static void bytes(const uint8_t *buf, size_t len)
{
	size_t i;
	for (i = 0; i < len; i++)
		printf("%02x", (unsigned)buf[i]);
	printf("\n");
}

int main(void)
{
	sat_B b;
	sat_D d;
	sat_E e;
	uint8_t buf[16];
	size_t len = 0;
	xtce_pk_error err;
	memset(&b, 0, sizeof b);
	memset(&d, 0, sizeof d);
	memset(&e, 0, sizeof e);
	b.x = 1;
	d.x = 1;
	d.y = 2;
	e.x = 1;
	if (sat_B_encode(&b, buf, sizeof buf, &len, &err) != 0)
		printf("error %d\n", (int)err.code);
	bytes(buf, len);
	memset(&b, 0, sizeof b);
	if (sat_B_decode(&b, buf, len, &err) != 0)
		printf("error %d\n", (int)err.code);
	printf("%u\n", (unsigned)b.x);
	if (sat_D_encode(&d, buf, sizeof buf, &len, &err) != 0)
		printf("error %d\n", (int)err.code);
	bytes(buf, len);
	memset(&d, 0, sizeof d);
	if (sat_D_decode(&d, buf, len, &err) != 0)
		printf("error %d\n", (int)err.code);
	printf("%u %u\n", (unsigned)d.x, (unsigned)d.y);
	if (sat_E_encode(&e, buf, sizeof buf, &len, &err) != 0)
		printf("error %d\n", (int)err.code);
	bytes(buf, len);
	memset(&e, 0, sizeof e);
	if (sat_E_decode(&e, buf, len, &err) != 0)
		printf("error %d\n", (int)err.code);
	printf("%u\n", (unsigned)e.x);
	return 0;
}
"#;

#[test]
fn the_generated_c_sizes_the_commands() {
    for (flags, bc, dc, want) in cases() {
        let doc = base_size_commands(&bc, &dc, "", "");
        let m = compile_with(&[&doc], &Options::current(flags));
        let code = c::emit(&m, "command-base-size.xtce", Some("sat_")).unwrap();
        let Some(out) = run_c(&code, C_MAIN) else {
            return;
        };
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            [want[0], "1", want[1], "1 2", want[2], "1"],
            "{flags}"
        );
    }
}
