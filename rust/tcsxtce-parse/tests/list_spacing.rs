//! How the lists given to `--resolve-open`, `--match-implementation` and
//! `--allow-behaviour` may be spaced: items are separated by a comma, or
//! by a comma and exactly one space. One test for each rule, each run
//! on all three flags, since they share one parser of their lists.

use tcsxtce_parse::behaviour::Allowed;
use tcsxtce_parse::dynxtce::Resolutions;

/// A flag's name, a value of it with two items written as
/// `ONE` and `TWO` for the test to join, and what reads the value.
struct Flag {
    /// The flag, as a message names it.
    name: &'static str,
    /// The first of two items the flag accepts together.
    one: &'static str,
    /// The second.
    two: &'static str,
}

/// The three flags, in alphabetical order.
const FLAGS: [Flag; 3] = [
    Flag {
        name: "--allow-behaviour",
        one: "alarms",
        two: "verifiers",
    },
    Flag {
        name: "--match-implementation",
        one: "bit-order:yamcs",
        two: "utf-byte-order:yamcs",
    },
    Flag {
        name: "--resolve-open",
        one: "overlap:overwrite",
        two: "unused-bits:unchecked",
    },
];

/// Reads a value as the flag does.
///
/// # Arguments
///
/// * `flag`  - The flag.
/// * `value` - The value.
///
/// # Returns
///
/// The error's message in the command line's terms, or `None` if the
/// value was accepted.
fn refusal(flag: &Flag, value: &str) -> Option<String> {
    let err = match flag.name {
        "--allow-behaviour" => Allowed::parse([value]).err(),
        "--match-implementation" => {
            Resolutions::default().match_implementations([value]).err()
        }
        _ => Resolutions::parse([value]).err(),
    };
    err.map(|e| e.render(tcsxtce_parse::setting::Spelling::CommandLine))
}

/// Checks that a value is refused naming the flag, the item and the
/// column, and saying what is wrong.
///
/// # Arguments
///
/// * `make`  - Makes the value from a flag's two items, and gives the
///             column, from 1, that the message must name.
/// * `item`  - The item the message must name, from 1.
/// * `says`  - Words the message must hold.
///
/// # Panics
///
/// If any flag accepts the value or words the refusal otherwise.
fn check_refused(
    make: impl Fn(&Flag) -> (String, usize),
    item: usize,
    says: &str,
) {
    for f in &FLAGS {
        let (value, col) = make(f);
        let m = refusal(f, &value)
            .unwrap_or_else(|| panic!("{}: {value:?} accepted", f.name));
        assert!(m.contains(f.name), "{m}");
        let at = format!("item {item}, column {col}: ");
        assert!(m.contains(&at), "{} {value:?}: {m}", f.name);
        assert!(m.contains(says), "{} {value:?}: {m}", f.name);
    }
}

#[test]
fn a_comma_alone_separates_items() {
    for f in &FLAGS {
        let v = format!("{},{}", f.one, f.two);
        assert_eq!(refusal(f, &v), None, "{v}");
    }
}

#[test]
fn a_comma_and_one_space_separate_items() {
    for f in &FLAGS {
        let v = format!("{}, {}", f.one, f.two);
        assert_eq!(refusal(f, &v), None, "{v}");
    }
}

#[test]
fn one_item_alone_is_accepted() {
    for f in &FLAGS {
        assert_eq!(refusal(f, f.one), None);
    }
}

#[test]
fn a_space_before_a_comma_is_refused() {
    check_refused(
        |f| {
            let n = f.one.chars().count();
            (format!("{} ,{}", f.one, f.two), n + 1)
        },
        1,
        "a space comes before the comma",
    );
}

#[test]
fn two_spaces_after_a_comma_are_refused() {
    check_refused(
        |f| {
            let n = f.one.chars().count();
            (format!("{},  {}", f.one, f.two), n + 3)
        },
        2,
        "a space starts the item",
    );
}

#[test]
fn a_tab_after_a_comma_is_refused() {
    check_refused(
        |f| {
            let n = f.one.chars().count();
            (format!("{},\t{}", f.one, f.two), n + 2)
        },
        2,
        "a tab starts the item",
    );
}

#[test]
fn a_new_line_after_a_comma_is_refused() {
    check_refused(
        |f| {
            let n = f.one.chars().count();
            (format!("{},\n{}", f.one, f.two), n + 2)
        },
        2,
        "a new line starts the item",
    );
}

#[test]
fn a_leading_space_is_refused() {
    check_refused(
        |f| (format!(" {},{}", f.one, f.two), 1),
        1,
        "a space starts the item",
    );
}

#[test]
fn a_trailing_space_is_refused() {
    check_refused(
        |f| {
            let n = f.one.chars().count();
            let m = f.two.chars().count();
            (format!("{},{} ", f.one, f.two), n + 2 + m)
        },
        2,
        "a space ends the value",
    );
}

#[test]
fn a_space_inside_an_item_is_refused() {
    check_refused(
        |f| {
            let n = f.one.chars().count();
            (format!("{} x,{}", f.one, f.two), n + 1)
        },
        1,
        "a space is inside the item",
    );
}
