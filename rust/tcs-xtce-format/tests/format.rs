//! Tests of the formatters: [`pyalign::align`], which lays out Python in
//! the compact aligned style, and [`wrap::wrap`], [`split_rust_strings`]
//! and [`rustfmt::rustfmt`], which keep generated C, Python and Rust within
//! the line width.
//!
//! Ported from the Python `python/tests/compiler/test_pyalign.py` and
//! `python/tests/compiler/test_wrap.py`.

use std::process::{Command, Stdio};

use ruff_python_ast::comparable::ComparableModModule;
use ruff_python_ast::{Expr, Stmt};
use ruff_python_parser::parse_module;
use tcs_xtce_format::wrap::{split_rust_strings, Lang, WIDTH};
use tcs_xtce_format::{pyalign, rustfmt, wrap};

/// Gives the width of the widest line of some text.
///
/// # Arguments
///
/// * `text` - The text.
///
/// # Returns
///
/// The most characters on any one line.
fn widest(text: &str) -> usize {
    text.split('\n')
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0)
}

/// Checks that two Python modules mean the same, as Python's
/// `ast.dump(ast.parse(...))` compares them.
///
/// # Arguments
///
/// * `src` - The source before.
/// * `out` - The source after.
///
/// # Panics
///
/// Panics if either doesn't parse, or they differ.
fn assert_same_meaning(src: &str, out: &str) {
    let before = parse_module(src).expect("the source parses");
    let after = parse_module(out)
        .unwrap_or_else(|e| panic!("the output parses: {e}\n{out}"));
    assert!(
        ComparableModModule::from(before.syntax())
            == ComparableModModule::from(after.syntax()),
        "the meaning changed:\n{src}\n----\n{out}"
    );
}

/// Aligns Python and checks that it still means the same and fits.
///
/// # Arguments
///
/// * `src` - The Python source to align.
///
/// # Returns
///
/// The aligned source.
///
/// # Panics
///
/// Panics if aligning fails, changes the meaning, or leaves a line wider
/// than [`pyalign::WIDTH`].
fn aligned(src: &str) -> String {
    let out = pyalign::align(src).expect("aligning succeeds");
    assert_same_meaning(src, &out);
    assert!(widest(&out) <= pyalign::WIDTH, "too wide:\n{out}");
    out
}

/// Wraps Python and checks that it still means the same.
///
/// # Arguments
///
/// * `src` - The Python source to wrap.
///
/// # Returns
///
/// The wrapped source.
///
/// # Panics
///
/// Panics if wrapping changes the meaning.
fn wrapped_py(src: &str) -> String {
    let out = wrap::wrap(src, Lang::Python, WIDTH);
    assert_same_meaning(src, &out);
    out
}

/// Gives the value of the string literal a module's first statement
/// assigns as the first argument of a call, as `x = f("...")`.
///
/// # Arguments
///
/// * `src` - The module's source.
///
/// # Returns
///
/// The string's value, its implicitly concatenated pieces joined.
///
/// # Panics
///
/// Panics if the module isn't of that form.
fn first_string_argument(src: &str) -> String {
    let module = parse_module(src).expect("the source parses");
    let Stmt::Assign(assign) = &module.syntax().body[0] else {
        panic!("not an assignment: {src}");
    };
    let Expr::Call(call) = assign.value.as_ref() else {
        panic!("not a call: {src}");
    };
    let Expr::StringLiteral(s) = &call.arguments.args[0] else {
        panic!("not a string: {src}");
    };
    s.value.to_str().to_string()
}

// --- pyalign (test_pyalign.py) ---

#[test]
fn align_continuation_lines_up_under_the_bracket() {
    let src = "result = some_function(first_argument, second_argument,\n    \
	           third_argument, fourth_argument, fifth_argument)\n";
    assert_eq!(
        aligned(src),
        "result = some_function(first_argument, second_argument, \
		 third_argument,\n                       fourth_argument, \
		 fifth_argument)\n"
    );
}

#[test]
fn align_short_statements_join_one_line() {
    assert_eq!(aligned("x = f(\n    a,\n    b,\n)\n"), "x = f(a, b)\n");
}

#[test]
fn align_one_element_tuple_keeps_its_comma() {
    assert_eq!(aligned("x = (\n    a,\n)\n"), "x = (a,)\n");
}

#[test]
fn align_staircase_hangs_instead() {
    // Aligned, the inner call would break deeper than the outer one.
    let src = "if x:\n    if y:\n        v11 = pk.polynomial(\
	           pk.int_to_float(r.be_or_le(12, False,\n            \
	           \"BatteryVoltage\"), 12, \"unsigned\"), \
	           ((-0.5, 0), (0.01, 1)))\n";
    let out = aligned(src);
    assert!(out.contains("pk.polynomial(\n"), "{out}");
}

#[test]
fn align_one_break_inside_an_inner_bracket_hangs_instead() {
    // Aligned, the only break would fall inside the list, past the
    // call's own column: `[1, 2,` with `3])` under it.
    let src = "class A:\n    preset_list: list[int] = dataclasses.field(\
	           default_factory=lambda: [1,\n        2, 3])\n";
    assert_eq!(
        aligned(src),
        "class A:\n    preset_list: list[int] = dataclasses.field(\n        \
	 default_factory=lambda: [1, 2, 3])\n"
    );
}

#[test]
fn align_a_call_after_a_subscript_breaks_after_its_parenthesis() {
    // The subscript stays whole: the call after it can break after its
    // opener, which the line's room is judged up to.
    let src = "class A:\n    preset_fill: list[PresetPairType] = \
	           dataclasses.field(default_factory=lambda: g,\n        \
	           b=2)\n";
    assert_eq!(
        aligned(src),
        "class A:\n    preset_fill: list[PresetPairType] = \
	 dataclasses.field(\n        default_factory=lambda: g, b=2)\n"
    );
}

#[test]
fn align_a_subscript_after_a_call_is_not_broken_after() {
    // Only a parenthesis is broken right after: the return annotation's
    // subscript is not, so the parameters break instead.
    let src = "def tai_to_utc(tai: TaiTime,\n               \
	           table: LeapSeconds = LEAP_SECONDS) -> \
	           Optional[CalendarTime]:\n    pass\n";
    let out = aligned(src);
    assert!(!out.contains("Optional[\n"), "{out}");
}

#[test]
fn align_comments_hang_and_stay_with_their_items() {
    let src =
        "ITEMS = [\n    # The first.\n    \"a\",\n    \"b\",  # second\n]\n";
    let out = aligned(src);
    assert!(out.contains("    # The first.\n"), "{out}");
    assert!(out.contains("\"b\"  # second\n"), "{out}");
}

#[test]
fn align_comment_on_the_opening_line_stays_there() {
    let src = "from package.module import (alpha, beta,  # noqa: E402\n    \
	           gamma)\n";
    let out = aligned(src);
    assert!(
        out.starts_with("from package.module import (  # noqa: E402\n"),
        "{out}"
    );
}

#[test]
fn align_long_value_is_parenthesized() {
    let src = "total = first_long_name + second_long_name + third_long_name \
	           + \\\n    fourth_long_name + fifth_long_name\n";
    let out = aligned(src);
    assert!(out.contains("total = (first_long_name"), "{out}");
}

#[test]
fn align_long_strings_split_and_keep_their_value() {
    let words = "word ".repeat(30);
    let src = format!("x = f(\n    '{words}',\n)\n");
    let out = aligned(&src);
    assert!(out.matches('\n').count() > 1, "{out}");
    assert_eq!(first_string_argument(&out), words);
}

#[test]
fn align_layout_is_stable() {
    let src = "value = call(argument_one, argument_two, argument_three, \
	           argument_four,\n    argument_five)\n";
    let once = pyalign::align(src).expect("aligning succeeds");
    assert_eq!(pyalign::align(&once).expect("aligning succeeds"), once);
}

#[test]
fn align_code_that_does_not_parse_is_left_alone() {
    let src = "    indented fragment(\n";
    assert_eq!(pyalign::align(src).expect("aligning succeeds"), src);
}

// --- wrap, Python (test_wrap.py, PythonTest) ---

#[test]
fn wrap_python_short_lines_unchanged() {
    let src = "x = f(a, b)\n";
    assert_eq!(wrap::wrap(src, Lang::Python, WIDTH), src);
}

#[test]
fn wrap_python_call_breaks_inside_brackets() {
    let args: Vec<String> = (0..12).map(|i| format!("argument_{i}")).collect();
    let src = format!("def f():\n    return g({})\n", args.join(", "));
    let out = wrapped_py(&src);
    assert!(widest(&out) <= WIDTH, "{out}");
}

#[test]
fn wrap_python_conditional_expression_is_parenthesized() {
    // Nothing here is in brackets, so the value must be put in some.
    let src = "def f():\n    value = first_alternative_with_a_long_name if \
	           some_condition_that_is_long else second_alternative\n";
    let out = wrapped_py(src);
    assert!(widest(&out) <= WIDTH, "{out}");
    assert!(out.contains("value = ("), "{out}");
}

#[test]
fn wrap_python_def_breaks_before_return_annotation() {
    let src = "class C:\n    def dynamic_value(cls, value: \
	           ArgumentDynamicValueType) -> \
	           ArgumentLocationInContainerInBitsChoice:\n        pass\n";
    let out = wrapped_py(src);
    assert!(widest(&out) <= WIDTH, "{out}");
}

#[test]
fn wrap_python_long_strings_split_and_keep_their_value() {
    // The meaning check covers the f-string; the plain string's value is
    // checked as well, as the Python evaluates it.
    let text = "word ".repeat(30);
    let src = format!("x = g('{text}', f'{{y}} {text}')\n");
    let out = wrapped_py(&src);
    assert!(widest(&out) <= WIDTH, "{out}");
    assert_eq!(first_string_argument(&out), text);
}

#[test]
fn wrap_python_trailing_comment_moves_above() {
    let src = "    range_form: Optional[RangeFormType] = None  # attribute \
	           'rangeForm', schema default 'outside'\n";
    let out = wrap::wrap(src, Lang::Python, WIDTH);
    assert!(widest(&out) <= WIDTH, "{out}");
    assert!(out.trim_start().starts_with("# attribute"), "{out}");
}

#[test]
fn wrap_python_docstring_rewrapped() {
    let words = ["Identical to the other type but different."; 4].join(" ");
    let out = wrap::wrap(
        &format!("def f():\n    \"\"\"{words}\"\"\"\n"),
        Lang::Python,
        WIDTH,
    );
    assert!(widest(&out) <= WIDTH, "{out}");
    // Only the whitespace in the docstring changes.
    let module = parse_module(&out).expect("the output parses");
    let Stmt::FunctionDef(def) = &module.syntax().body[0] else {
        panic!("not a def: {out}");
    };
    let Stmt::Expr(doc) = &def.body[0] else {
        panic!("no docstring: {out}");
    };
    let Expr::StringLiteral(s) = doc.value.as_ref() else {
        panic!("no docstring: {out}");
    };
    let doc: Vec<&str> = s.value.to_str().split_whitespace().collect();
    assert_eq!(doc.join(" "), words);
}

// --- wrap, C (test_wrap.py, CTest) ---

#[test]
fn wrap_c_if_statement_breaks_after_condition() {
    let src = "        if (r.peek_child() == \"AncillaryDataSet\") \
	           v.ancillary_data_set = \
	           r.read_child<AncillaryDataSetType>();";
    let out = wrap::wrap(src, Lang::C, WIDTH);
    assert!(widest(&out) <= WIDTH, "{out}");
    let first = out.split('\n').next().unwrap_or("").trim();
    assert!(first.ends_with(')'), "{out}");
}

#[test]
fn wrap_c_string_split_into_adjacent_literals() {
    let name = "ParametersToSuspendAlarmsOnSetType.ParameterToSuspendAlarmsOn";
    let src = format!(
        "        check_count(v.parameter_to_suspend_alarms_on.size(), 1, \
		 -1, \"{name}\");"
    );
    let out = wrap::wrap(&src, Lang::C, WIDTH);
    assert!(widest(&out) <= WIDTH, "{out}");
    let literals: String = out.split('"').skip(1).step_by(2).collect();
    assert_eq!(literals, name);
}

#[test]
fn wrap_c_trailing_block_comment_moves_above() {
    let src = "        demo_PacketTypeType packet_type; /* /Demo/PacketType \
	           (/Demo/PacketTypeType) and more words */";
    let out = wrap::wrap(src, Lang::C, WIDTH);
    let lines: Vec<&str> = out.split('\n').collect();
    assert!(lines[0].trim_start().starts_with("/*"), "{out}");
    assert_eq!(
        lines[lines.len() - 1].trim(),
        "demo_PacketTypeType packet_type;"
    );
}

#[test]
fn wrap_c_block_comment_rewrapped() {
    let words = ["Packet length: computed when encoding."; 4].join(" ");
    let out = wrap::wrap(&format!("/* {words} */"), Lang::C, WIDTH);
    assert!(widest(&out) <= WIDTH, "{out}");
    assert!(out.ends_with("*/"), "{out}");
}

#[test]
fn wrap_c_preprocessor_lines_left_alone() {
    let src = format!("#define X {}", "y ".repeat(50));
    assert_eq!(wrap::wrap(&src, Lang::C, WIDTH), src);
}

// --- wrap, Rust (test_wrap.py, RustTest) ---

/// A long Rust string literal's text, which [`split_rust_strings`]
/// splits.
const RUST_TEXT: &str =
    "BinaryDataEncoding|FloatDataEncoding|IntegerDataEncoding|Str";

#[test]
fn wrap_rust_doc_comment_rewrapped() {
    let words = ["Reference to the parameter."; 6].join(" ");
    let out = wrap::wrap(&format!("    /// {words}"), Lang::Rust, WIDTH);
    assert!(widest(&out) <= WIDTH, "{out}");
    assert!(out.split('\n').all(|l| l.starts_with("    /// ")), "{out}");
}

#[test]
fn split_rust_strings_keep_their_value() {
    let src = format!("fn f() -> &'static str {{ \"{RUST_TEXT}\" }}\n");
    let out = split_rust_strings(&src);
    assert!(out.contains("\\\n"), "{out}");
    assert!(joined(&out).contains(RUST_TEXT), "{out}");
}

/// Joins the lines of Rust that backslash-newlines split inside string
/// literals, as Rust reads them.
///
/// # Arguments
///
/// * `out` - The Rust source.
///
/// # Returns
///
/// The source without its backslash-newlines and the whitespace after
/// each.
fn joined(out: &str) -> String {
    // Rust drops a backslash at the end of a line inside a string, with
    // the newline and the whitespace that follows.
    let mut joined = String::new();
    let mut rest = out;
    while let Some(i) = rest.find("\\\n") {
        joined.push_str(&rest[..i]);
        rest = rest[i + 2..].trim_start();
    }
    joined.push_str(rest);
    joined
}

/// Says whether rustfmt is on the PATH, saying the test is skipped if not.
///
/// # Returns
///
/// Whether it is.
fn rustfmt_found() -> bool {
    let found = Command::new("rustfmt")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !found {
        eprintln!("skipped: needs rustfmt");
    }
    found
}

/// Asserts that formatted Rust fits the width and is as rustfmt leaves it.
///
/// # Arguments
///
/// * `out` - The Rust source.
fn assert_formatted(out: &str) {
    assert!(widest(out) <= WIDTH, "{out}");
    let mut check = Command::new("rustfmt")
        .args(["--edition", "2021", "--config", "max_width=80", "--check"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("rustfmt runs");
    {
        use std::io::Write;
        let mut stdin = check.stdin.take().expect("rustfmt's stdin");
        stdin.write_all(out.as_bytes()).expect("writing to rustfmt");
    }
    let res = check.wait_with_output().expect("rustfmt finishes");
    assert!(
        res.status.success(),
        "{}",
        String::from_utf8_lossy(&res.stdout)
    );
}

#[test]
fn rustfmt_keeps_split_strings() {
    if !rustfmt_found() {
        return;
    }
    let src = format!(
        "fn f(r: &mut R) -> Result<(), E> {{\n    match r.peek() {{ _ => \
		 return Err(r.expected(\"{RUST_TEXT}\")), }}\n}}\n"
    );
    let out = rustfmt::rustfmt(&src).expect("rustfmt succeeds");
    assert_formatted(&out);
}

#[test]
fn rustfmt_splits_a_deep_path_where_it_overflows() {
    if !rustfmt_found() {
        return;
    }
    // No `|` or space to split at before rustfmt, but too wide once
    // nested: it must be split with a backslash, never into two
    // literals, which Rust doesn't join.
    let path = "/Payload_Diagnostic_Buffer/Diag_Formats/FMT1_HIST_REC_SNAPSHOT";
    let src = format!(
        "fn f(r: &mut R) -> Result<(), E> {{ for i in 0..3 {{ for j in \
         0..3 {{ if i == j {{ r.skip(2, \"{path}\")?; }} }} }} Ok(()) }}\n"
    );
    let out = rustfmt::rustfmt(&src).expect("rustfmt succeeds");
    assert_formatted(&out);
    assert!(joined(&out).contains(&format!("\"{path}\"")), "{out}");
}

/// C is indented with tabs, eight columns each, and spaces left over for
/// alignment, while whitespace within a line, a comment's leading space
/// and an empty line stay as they are.
#[test]
fn tabify_indents_with_tabs_and_aligns_with_spaces() {
    let src = [
        "int f(void)",
        "{",
        "        if (x) {",
        "                g(a,",
        "         b);",
        "        }",
        "   ",
        " /* c */",
        "        int y;   // z",
        "}",
    ]
    .join("\n");
    let want = [
        "int f(void)",
        "{",
        "\tif (x) {",
        "\t\tg(a,",
        "\t b);",
        "\t}",
        "",
        " /* c */",
        "\tint y;   // z",
        "}",
    ]
    .join("\n");
    assert_eq!(wrap::tabify(&src), want);
}

/// A wrapped line still ends where it did once it is indented with tabs,
/// each tab counting eight columns, so the width holds.
#[test]
fn tabify_keeps_wrapped_c_within_the_width() {
    let src = format!(
        "        {}\n",
        "result = function_with_a_long_name(first_argument, second_argument, \
         third_argument, fourth_argument);"
    );
    let wrapped = wrap::wrap(&src, Lang::C, WIDTH);
    let tabbed = wrap::tabify(&wrapped);
    for (w, t) in wrapped.split('\n').zip(tabbed.split('\n')) {
        let columns: usize =
            t.chars().map(|c| if c == '\t' { 8 } else { 1 }).sum();
        assert_eq!(columns, w.chars().count(), "{t:?}");
        assert!(columns <= WIDTH, "{t:?}");
    }
    assert!(
        tabbed.lines().skip(1).any(|l| l.starts_with('\t')),
        "{tabbed}"
    );
}
