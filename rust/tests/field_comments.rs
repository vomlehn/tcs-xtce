//! Tests of what tools may rely on in generated code: the comment each
//! field carries, and the `NAME` constant (docs/tcs-xtce.rst, "Field
//! comments"). Each fails if the form changes.

#[path = "mission/demo.rs"]
mod demo;
mod support;

use demo::*;
use tcsxtce::packet::Packet;

/// Checks that generated code holds each of some lines, each with the
/// lines that follow it.
///
/// # Arguments
///
/// * `code`  - The code.
/// * `lines` - Each run of lines, joined by `\n`, as it must appear.
///
/// # Panics
///
/// Naming the first run that isn't there.
fn assert_has(code: &str, lines: &[&str]) {
    for l in lines {
        assert!(code.contains(l), "not in the generated code:\n{l}");
    }
}

#[test]
fn rust_field_comments_are_stable() {
    assert_has(
        &support::generate_demo("rust"),
        &[
            "    /// `/Demo/Temperature` (/Demo/TemperatureType)\n    pub \
             temperature: f64,",
            "    /// `/Demo/CoarseTime` (/Demo/CoarseTimeType; absolute time, \
             seconds since\n    /// epoch TAI; present only when its \
             include condition holds)\n    pub coarse_time: Option<f64>,",
            "    /// `/Demo/Arm#Force` (/Demo/ForceType)\n    pub force: bool,",
            "    /// `X` (/Demo/S16)\n    pub x: i16,",
            "    const NAME: &'static str = \"/Demo/Housekeeping\";",
        ],
    );
}

#[test]
fn c_field_comments_are_stable() {
    assert_has(
        &support::generate_demo("c"),
        &[
            "\tdouble temperature; /* /Demo/Temperature \
             (/Demo/TemperatureType) */",
            "\t/* /Demo/CoarseTime (/Demo/CoarseTimeType; absolute time, \
             seconds since\n\t * epoch TAI; present only when its include \
             condition holds) */\n\tdouble coarse_time;",
            "\tbool force; /* /Demo/Arm#Force (/Demo/ForceType) */",
            "\tint16_t x; /* X (/Demo/S16) */",
            "#define demo_Housekeeping_NAME \"/Demo/Housekeeping\"",
        ],
    );
}

#[test]
fn python_field_comments_are_stable() {
    assert_has(
        &support::generate_demo("python"),
        &[
            "    temperature: float = 0.0\n    \"\"\"``/Demo/Temperature`` \
             (/Demo/TemperatureType)\"\"\"",
            "    coarse_time: Optional[float] = None\n    \
             \"\"\"``/Demo/CoarseTime`` (/Demo/CoarseTimeType; absolute \
             time, seconds since\n    epoch TAI; present only when its \
             include condition holds)\"\"\"",
            "    force: bool = False\n    \"\"\"``/Demo/Arm#Force`` \
             (/Demo/ForceType)\"\"\"",
            "    x: int = 0\n    \"\"\"``X`` (/Demo/S16)\"\"\"",
            "    NAME: ClassVar[str] = \"/Demo/Housekeeping\"",
        ],
    );
}

#[test]
fn name_is_the_qualified_name() {
    assert_eq!(Housekeeping::NAME, "/Demo/Housekeeping");
    assert_eq!(CCSDSPacketKind::NAME, "/Demo/CCSDSPacket");
}
