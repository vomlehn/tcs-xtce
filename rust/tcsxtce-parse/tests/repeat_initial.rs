//! Tests of a repeated parameter or argument with an initialValue, which
//! XTCE doesn't say what the copies start with (undefined 64): refused by
//! default (`--resolve-open repeat-initial:reject`), and with `each`,
//! every copy starting with the initialValue, a count another value
//! gives following `initial-array-count`.

mod xtce;

use tcsxtce_parse::model::{Int, Lit, Mission};
use tcsxtce_parse::setting::Spelling;
use xtce::{command, mission, try_compile_with, Options, U8_ARG};

/// Builds a packet P of a count N, starting at 2, and X, of an 8-bit
/// type, repeated as many times as a Count gives.
///
/// # Arguments
///
/// * `count`  - The Count's content.
/// * `x_init` - X's attributes after its type, such as its initialValue.
/// * `t_init` - The attributes of X's type after its name.
///
/// # Returns
///
/// The XTCE document.
fn repeated(count: &str, x_init: &str, t_init: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <IntegerParameterType name="T" signed="false"{t_init}>
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="N" parameterTypeRef="U8" initialValue="2"/>
              <Parameter name="X" parameterTypeRef="T"{x_init}/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ParameterRefEntry parameterRef="X"><RepeatEntry>
                <Count>{count}</Count></RepeatEntry></ParameterRefEntry>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// A Count of 3.
const THREE: &str = "<FixedValue>3</FixedValue>";

/// A Count that N gives.
const FROM_N: &str = r#"<DynamicValue><ParameterInstanceRef
    parameterRef="N"/></DynamicValue>"#;

/// The `--resolve-open` value that gives each copy the initialValue.
const EACH: &str = "repeat-initial:each";

/// [`EACH`], and a count another value gives fitted to its initial value.
const EACH_CURRENT: &str = "repeat-initial:each,initial-array-count:current";

/// Compiles a document.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` values, separated by commas; empty
///               for none.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The text of the error, if the document doesn't compile.
fn compiled(text: &str, resolve: &'static str) -> Result<Mission, String> {
    let opts = Options {
        resolve: resolve.split(',').filter(|r| !r.is_empty()).collect(),
        ..Options::default()
    };
    try_compile_with(&[text], &opts)
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Gives the initial value of the field X of the first node.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` values.
///
/// # Returns
///
/// The value, if X has one.
///
/// # Panics
///
/// If the document doesn't compile, or the node has no field X.
fn x_initial(text: &str, resolve: &'static str) -> Option<Lit> {
    let m = compiled(text, resolve).unwrap_or_else(|e| panic!("{e}"));
    let n = m.nodes[0].get(&m.recs);
    n.fields
        .iter()
        .map(|f| f.1.get(&m.recs))
        .find(|l| l.name == "X")
        .expect("a field X")
        .initial
        .clone()
}

/// Gives the error a document draws.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` values.
///
/// # Returns
///
/// The error's text.
///
/// # Panics
///
/// If the document compiles.
fn refusal(text: &str, resolve: &'static str) -> String {
    match compiled(text, resolve) {
        Ok(_) => panic!("compiled, but should be refused"),
        Err(e) => e,
    }
}

/// Makes an array value of copies of an integer.
///
/// # Arguments
///
/// * `v` - The integer.
/// * `n` - How many copies.
///
/// # Returns
///
/// The value.
fn copies(v: i64, n: usize) -> Lit {
    Lit::Array(vec![Lit::Int(Int::from(v)); n])
}

#[test]
fn a_repeated_initial_value_is_rejected_by_default() {
    // The parameter's own initialValue, or its type's.
    for (x_init, t_init) in
        [(r#" initialValue="7""#, ""), ("", r#" initialValue="7""#)]
    {
        for count in [THREE, FROM_N] {
            let got = refusal(&repeated(count, x_init, t_init), "");
            assert!(got.contains("RepeatEntry on parameter /Sat/X"), "{got}");
            assert!(got.contains("undefined 64"), "{got}");
            assert!(got.contains("repeat-initial:reject rejects it"), "{got}");
            assert!(got.contains("other resolution, each"), "{got}");
        }
    }
}

#[test]
fn a_repeated_value_with_no_initial_value_is_not_rejected() {
    assert_eq!(x_initial(&repeated(THREE, "", ""), ""), None);
}

#[test]
fn a_count_of_one_keeps_its_one_initial_value() {
    let text =
        repeated("<FixedValue>1</FixedValue>", r#" initialValue="7""#, "");
    assert_eq!(x_initial(&text, ""), Some(Lit::Int(Int::from(7))));
}

#[test]
fn each_copy_of_a_fixed_count_starts_with_the_initial_value() {
    let text = repeated(THREE, r#" initialValue="7""#, "");
    assert_eq!(x_initial(&text, EACH), Some(copies(7, 3)));
    // The type's initialValue, where the parameter has none.
    let text = repeated(THREE, "", r#" initialValue="9""#);
    assert_eq!(x_initial(&text, EACH), Some(copies(9, 3)));
    // The parameter's takes precedence over its type's.
    let text = repeated(THREE, r#" initialValue="7""#, r#" initialValue="9""#);
    assert_eq!(x_initial(&text, EACH), Some(copies(7, 3)));
}

#[test]
fn a_count_from_another_value_follows_initial_array_count() {
    let text = repeated(FROM_N, r#" initialValue="7""#, "");
    let got = refusal(&text, EACH);
    assert!(got.contains("undefined 62"), "{got}");
    assert!(
        got.contains("initial-array-count:reject rejects it"),
        "{got}"
    );
    assert!(got.contains("other resolution, current"), "{got}");
    // N starts at 2: two copies, filled with X's initialValue, not the
    // type's.
    assert_eq!(x_initial(&text, EACH_CURRENT), Some(copies(7, 2)));
    let text = repeated(FROM_N, r#" initialValue="7""#, r#" initialValue="9""#);
    assert_eq!(x_initial(&text, EACH_CURRENT), Some(copies(7, 2)));
    let five = text.replace(
        r#"name="N" parameterTypeRef="U8" initialValue="2""#,
        r#"name="N" parameterTypeRef="U8" initialValue="5""#,
    );
    assert_eq!(x_initial(&five, EACH_CURRENT), Some(copies(7, 5)));
}

#[test]
fn a_count_with_no_initial_value_is_refused() {
    let text = repeated(FROM_N, r#" initialValue="7""#, "").replace(
        r#"name="N" parameterTypeRef="U8" initialValue="2""#,
        r#"name="N" parameterTypeRef="U8""#,
    );
    let got = refusal(&text, EACH_CURRENT);
    assert!(got.contains("give N an initialValue"), "{got}");
}

#[test]
fn a_repeated_argument_is_read_the_same() {
    let tc = format!(
        "{U8_ARG}<MetaCommandSet>{}</MetaCommandSet>",
        command(
            "Go",
            r#"<Argument name="X" argumentTypeRef="U8" initialValue="7"/>"#,
            r#"<ArgumentRefEntry argumentRef="X"><RepeatEntry><Count>
               <FixedValue>3</FixedValue></Count></RepeatEntry>
               </ArgumentRefEntry>"#,
        )
    );
    let text = mission("", &tc);
    let got = refusal(&text, "");
    assert!(got.contains("RepeatEntry on argument /Sat/Go#X"), "{got}");
    assert!(got.contains("repeat-initial:reject rejects it"), "{got}");
    assert_eq!(x_initial(&text, EACH), Some(copies(7, 3)));
}

/// Builds a command Go whose container holds a count N, starting at 2,
/// then the shared command container Pair, of parameters A and B,
/// repeated as many times as a Count gives; and an abstract meta-command
/// Frag, whose container FragC holds its argument Y.
///
/// # Arguments
///
/// * `count`   - The Count's content.
/// * `a_init`  - A's attributes after its type, such as its initialValue.
/// * `y_init`  - Y's attributes after its type.
/// * `include` - The container Go repeats: Pair or FragC.
///
/// # Returns
///
/// The XTCE document.
fn included(count: &str, a_init: &str, y_init: &str, include: &str) -> String {
    let frag = format!(
        r#"<MetaCommand name="Frag" abstract="true"><ArgumentList>
           <Argument name="Y" argumentTypeRef="U8"{y_init}/></ArgumentList>
           <CommandContainer name="FragC"><EntryList><ArgumentRefEntry
           argumentRef="Y"/></EntryList></CommandContainer></MetaCommand>"#
    );
    let go = command(
        "Go",
        "",
        &format!(
            r#"<ParameterRefEntry parameterRef="N"/>
               <ContainerRefEntry containerRef="{include}"><RepeatEntry>
               <Count>{count}</Count></RepeatEntry></ContainerRefEntry>"#
        ),
    );
    mission(
        "",
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="T" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="N" parameterTypeRef="T" initialValue="2"/>
              <Parameter name="A" parameterTypeRef="T"{a_init}/>
              <Parameter name="B" parameterTypeRef="T"/>
            </ParameterSet>{U8_ARG}
            <MetaCommandSet>{frag}{go}</MetaCommandSet>
            <CommandContainerSet><CommandContainer name="Pair"><EntryList>
              <ParameterRefEntry parameterRef="A"/>
              <ParameterRefEntry parameterRef="B"/></EntryList>
            </CommandContainer></CommandContainerSet>"#
        ),
    )
}

/// A Count of 2.
const TWO: &str = "<FixedValue>2</FixedValue>";

/// Gives the initial value of a field of command Go.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` values.
/// * `field`   - The field's name.
///
/// # Returns
///
/// The value, if the field has one.
///
/// # Panics
///
/// If the document doesn't compile, or Go has no such field.
fn go_initial(text: &str, resolve: &'static str, field: &str) -> Option<Lit> {
    let m = compiled(text, resolve).unwrap_or_else(|e| panic!("{e}"));
    let go = m
        .nodes
        .iter()
        .map(|n| n.get(&m.recs))
        .find(|n| n.name == "Go")
        .expect("a command Go");
    go.fields
        .iter()
        .map(|f| f.1.get(&m.recs))
        .find(|l| l.name == field)
        .unwrap_or_else(|| panic!("no field {field}"))
        .initial
        .clone()
}

/// Makes the initial value of a copy: an aggregate of 8-bit integers.
///
/// # Arguments
///
/// * `vals` - Each member's value, `None` for one with none.
///
/// # Returns
///
/// The value.
fn copy(vals: &[Option<i64>]) -> Lit {
    Lit::Aggregate(
        vals.iter()
            .map(|v| v.map(|v| Lit::Int(Int::from(v))))
            .collect(),
    )
}

#[test]
fn a_repeated_container_with_initial_values_is_rejected_by_default() {
    // Its copies started empty, and encoding failed with "invalid size or
    // count" under every reading.
    let pair = included(TWO, r#" initialValue="5""#, "", "Pair");
    let got = refusal(&pair, "");
    assert!(
        got.contains(
            "RepeatEntry on the ContainerRefEntry to container \
             /Sat/Pair, each copy of which holds values with an \
             initialValue, their own or their type's (/Sat/A)"
        ),
        "{got}"
    );
    assert!(got.contains("undefined 64"), "{got}");
    assert!(got.contains("repeat-initial:reject rejects it"), "{got}");
    assert!(got.contains("other resolution, each"), "{got}");
    // A meta-command's container, of arguments.
    let frag = included(TWO, "", r#" initialValue="9""#, "FragC");
    let got = refusal(&frag, "");
    assert!(
        got.contains("container FragC of meta-command /Sat/Frag,"),
        "{got}"
    );
    assert!(got.contains("(/Sat/Frag#Y)"), "{got}");
    assert!(got.contains("repeat-initial:reject rejects it"), "{got}");
}

#[test]
fn a_repeated_container_with_no_initial_values_is_not_rejected() {
    let pair = included(TWO, "", "", "Pair");
    assert_eq!(go_initial(&pair, "", "Pair"), None);
}

#[test]
fn each_copy_of_a_container_starts_with_its_initial_values() {
    let pair = included(TWO, r#" initialValue="5""#, "", "Pair");
    let one = copy(&[Some(5), None]);
    assert_eq!(
        go_initial(&pair, EACH, "Pair"),
        Some(Lit::Array(vec![one.clone(), one]))
    );
    let frag = included(TWO, "", r#" initialValue="9""#, "FragC");
    let one = copy(&[Some(9)]);
    assert_eq!(
        go_initial(&frag, EACH, "FragC"),
        Some(Lit::Array(vec![one.clone(), one]))
    );
    // A count of 1 is no repeat: the one copy starts with them.
    let pair = included(
        "<FixedValue>1</FixedValue>",
        r#" initialValue="5""#,
        "",
        "Pair",
    );
    assert_eq!(go_initial(&pair, "", "Pair"), Some(copy(&[Some(5), None])));
}

#[test]
fn copies_of_a_container_counted_by_another_value_are_fitted() {
    let pair = included(FROM_N, r#" initialValue="5""#, "", "Pair");
    let got = refusal(&pair, EACH);
    assert!(
        got.contains("initial-array-count:reject rejects it"),
        "{got}"
    );
    // N starts at 2: two copies.
    let one = copy(&[Some(5), None]);
    assert_eq!(
        go_initial(&pair, EACH_CURRENT, "Pair"),
        Some(Lit::Array(vec![one.clone(), one]))
    );
}
