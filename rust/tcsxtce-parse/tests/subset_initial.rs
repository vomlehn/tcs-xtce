//! Tests of an array entry with a DimensionList, which holds part of the
//! array, whose parameter or argument has an initialValue: XTCE doesn't
//! say which elements the part starts with (undefined 66), so it is
//! refused by default (`--resolve-open subset-initial:reject`), unless
//! the DimensionList gives the whole array, which XTCE says isn't a
//! subset; `subset-initial:indices` starts it with the elements at its
//! indices.

mod xtce;

use tcsxtce_parse::model::{Encoding, Int, Lit, Mission};
use tcsxtce_parse::setting::Spelling;
use xtce::{command, mission, try_compile_with, Options};

/// Builds a packet P of a count N, starting at 2, and the elements from
/// `first` on of X, an array of 4 8-bit elements indexed from 0.
///
/// # Arguments
///
/// * `x_init` - X's attributes after its type, such as its initialValue.
/// * `t_init` - The attributes of X's type after its name.
/// * `first`  - The first index the entry holds.
/// * `last`   - The content of the entry's EndingIndex.
/// * `repeat` - The entry's RepeatEntry, or nothing.
///
/// # Returns
///
/// The XTCE document.
fn subset(
    x_init: &str,
    t_init: &str,
    first: i64,
    last: &str,
    repeat: &str,
) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <ArrayParameterType name="A" arrayTypeRef="U8"{t_init}>
                <DimensionList><Dimension>
                  <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
                  <EndingIndex><FixedValue>3</FixedValue></EndingIndex>
                </Dimension></DimensionList></ArrayParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="N" parameterTypeRef="U8" initialValue="2"/>
              <Parameter name="X" parameterTypeRef="A"{x_init}/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ArrayParameterRefEntry parameterRef="X">{repeat}
                <DimensionList><Dimension>
                  <StartingIndex><FixedValue>{first}</FixedValue>
                  </StartingIndex>
                  <EndingIndex>{last}</EndingIndex>
                </Dimension></DimensionList></ArrayParameterRefEntry>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// X's own initialValue.
const OWN: &str = r#" initialValue="[1, 2, 3, 4]""#;

/// An EndingIndex of 2.
const TWO: &str = "<FixedValue>2</FixedValue>";

/// An EndingIndex that N gives.
const FROM_N: &str = r#"<DynamicValue><ParameterInstanceRef
    parameterRef="N"/></DynamicValue>"#;

/// A RepeatEntry of 2 copies.
const TWICE: &str =
    "<RepeatEntry><Count><FixedValue>2</FixedValue></Count></RepeatEntry>";

/// The `--resolve-open` value that starts a part with its elements.
const INDICES: &str = "subset-initial:indices";

/// [`INDICES`], and a size another value gives fitted to its initial
/// value.
const INDICES_CURRENT: &str =
    "subset-initial:indices,initial-array-count:current";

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

/// Makes an array value of integers.
///
/// # Arguments
///
/// * `v` - The integers.
///
/// # Returns
///
/// The value.
fn ints(v: &[i64]) -> Lit {
    Lit::Array(v.iter().map(|i| Lit::Int(Int::from(*i))).collect())
}

/// Checks that an error is the refusal of undefined 66.
///
/// # Arguments
///
/// * `got`  - The error's text.
/// * `what` - The value refused, such as `parameter /Sat/X`.
///
/// # Panics
///
/// If it isn't.
fn assert_subset_refusal(got: &str, what: &str) {
    assert!(got.contains(&format!("DimensionList on {what}")), "{got}");
    assert!(got.contains("undefined 66"), "{got}");
    assert!(got.contains("subset-initial:reject rejects it"), "{got}");
    assert!(got.contains("other resolution, indices"), "{got}");
}

#[test]
fn a_subset_with_an_initial_value_is_rejected_by_default() {
    // The parameter's own initialValue, or its type's.
    for (x_init, t_init) in [(OWN, ""), ("", OWN)] {
        let got = refusal(&subset(x_init, t_init, 1, TWO, ""), "");
        assert_subset_refusal(&got, "parameter /Sat/X");
    }
}

#[test]
fn a_repeated_subset_with_an_initial_value_is_rejected_by_default() {
    let text = subset(OWN, "", 1, TWO, TWICE);
    let got = refusal(&text, "repeat-initial:each");
    assert_subset_refusal(&got, "parameter /Sat/X");
}

#[test]
fn a_subset_with_no_initial_value_compiles_as_before() {
    for resolve in ["", INDICES] {
        let m = compiled(&subset("", "", 1, TWO, ""), resolve)
            .unwrap_or_else(|e| panic!("{e}"));
        let n = m.nodes[0].get(&m.recs);
        let x = n
            .fields
            .iter()
            .map(|f| f.1.get(&m.recs))
            .find(|l| l.name == "X")
            .expect("a field X");
        assert_eq!(x.initial, None);
        let Encoding::Array(a) = &x.vt().enc else {
            panic!("X is an array")
        };
        assert_eq!((a.starts.clone(), a.shape.clone()), (vec![1], vec![2]));
    }
}

#[test]
fn a_dimension_list_of_the_whole_array_keeps_its_initial_value() {
    // "It's not a subset if its the same size" (XTCE 1.3 schema, line 281).
    let text = subset(OWN, "", 0, "<FixedValue>3</FixedValue>", "");
    assert_eq!(x_initial(&text, ""), Some(ints(&[1, 2, 3, 4])));
}

#[test]
fn a_subset_starts_with_the_elements_at_its_indices() {
    for (x_init, t_init) in [(OWN, ""), ("", OWN)] {
        let text = subset(x_init, t_init, 1, TWO, "");
        assert_eq!(x_initial(&text, INDICES), Some(ints(&[2, 3])));
    }
    let text = subset(OWN, "", 3, "<FixedValue>3</FixedValue>", "");
    assert_eq!(x_initial(&text, INDICES), Some(ints(&[4])));
}

#[test]
fn a_subset_of_several_dimensions_takes_its_indices_in_each() {
    let text = mission(
        r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <ArrayParameterType name="A" arrayTypeRef="U8"><DimensionList>
            <Dimension><StartingIndex><FixedValue>0</FixedValue>
              </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
              </EndingIndex></Dimension>
            <Dimension><StartingIndex><FixedValue>0</FixedValue>
              </StartingIndex><EndingIndex><FixedValue>2</FixedValue>
              </EndingIndex></Dimension>
          </DimensionList></ArrayParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="X" parameterTypeRef="A"
            initialValue="[[1, 2, 3], [4, 5, 6]]"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ArrayParameterRefEntry parameterRef="X"><DimensionList>
            <Dimension><StartingIndex><FixedValue>0</FixedValue>
              </StartingIndex><EndingIndex><FixedValue>1</FixedValue>
              </EndingIndex></Dimension>
            <Dimension><StartingIndex><FixedValue>1</FixedValue>
              </StartingIndex><EndingIndex><FixedValue>2</FixedValue>
              </EndingIndex></Dimension>
          </DimensionList></ArrayParameterRefEntry>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    );
    let resolve = "subset-initial:indices,json-dimensions:nested";
    assert_eq!(x_initial(&text, resolve), Some(ints(&[2, 3, 5, 6])));
}

#[test]
fn a_subset_whose_size_varies_follows_initial_array_count() {
    let text = subset(OWN, "", 1, FROM_N, "");
    let got = refusal(&text, INDICES);
    assert!(got.contains("undefined 62"), "{got}");
    assert!(
        got.contains("initial-array-count:reject rejects it"),
        "{got}"
    );
    // N starts at 2: indices 1 and 2.
    assert_eq!(x_initial(&text, INDICES_CURRENT), Some(ints(&[2, 3])));
    // N at 5 reaches past the array's end.
    let five = text.replace(
        r#"name="N" parameterTypeRef="U8" initialValue="2""#,
        r#"name="N" parameterTypeRef="U8" initialValue="5""#,
    );
    let got = refusal(&five, INDICES_CURRENT);
    assert!(got.contains("more than the 3"), "{got}");
    assert!(got.contains("an initialValue within the array"), "{got}");
}

#[test]
fn each_copy_of_a_repeated_subset_starts_with_its_elements() {
    let text = subset(OWN, "", 1, TWO, TWICE);
    let resolve = "subset-initial:indices,repeat-initial:each";
    let part = ints(&[2, 3]);
    assert_eq!(x_initial(&text, resolve), Some(Lit::Array(vec![part; 2])));
    // A part whose size varies isn't fitted inside the copies.
    let text = subset(OWN, "", 1, FROM_N, TWICE);
    let resolve = "subset-initial:indices,repeat-initial:each,\
                   initial-array-count:current";
    let got = refusal(&text, resolve);
    assert!(got.contains("give the DimensionList a FixedValue"), "{got}");
}

#[test]
fn an_argument_subset_is_read_the_same() {
    let tc = format!(
        r#"<ArgumentTypeSet>
          <IntegerArgumentType name="U8"><IntegerDataEncoding
            sizeInBits="8"/></IntegerArgumentType>
          <ArrayArgumentType name="A" arrayTypeRef="U8"><DimensionList>
            <Dimension>
              <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
              <EndingIndex><FixedValue>3</FixedValue></EndingIndex>
            </Dimension></DimensionList></ArrayArgumentType>
        </ArgumentTypeSet><MetaCommandSet>{}</MetaCommandSet>"#,
        command(
            "Go",
            &format!(r#"<Argument name="X" argumentTypeRef="A"{OWN}/>"#),
            r#"<ArrayArgumentRefEntry argumentRef="X"><DimensionList>
               <Dimension>
                 <StartingIndex><FixedValue>1</FixedValue></StartingIndex>
                 <EndingIndex><FixedValue>2</FixedValue></EndingIndex>
               </Dimension></DimensionList></ArrayArgumentRefEntry>"#,
        )
    );
    let text = mission("", &tc);
    let got = refusal(&text, "");
    assert_subset_refusal(&got, "argument /Sat/Go#X");
    assert_eq!(x_initial(&text, INDICES), Some(ints(&[2, 3])));
}

#[test]
fn a_subset_of_an_array_whose_size_varies_is_refused() {
    // X's type has 1 + N elements, so its initial value has no fixed
    // elements for a part to start with.
    let text = subset(OWN, "", 0, TWO, "").replace(
        "<EndingIndex><FixedValue>3</FixedValue></EndingIndex>",
        r#"<EndingIndex><DynamicValue><ParameterInstanceRef
            parameterRef="N"/></DynamicValue></EndingIndex>"#,
    );
    let got = refusal(&text, INDICES_CURRENT);
    assert!(got.contains("whose array type's size another"), "{got}");
    assert!(got.contains("give the array type FixedValue"), "{got}");
}
