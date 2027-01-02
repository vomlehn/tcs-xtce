//! What the parser's compile tests share: building small XTCE documents,
//! compiling them into the model and finding one's way about it. Ported
//! from the helpers of the Python parser's
//! `python/tests/compiler/test_compile.py`.
//!
//! Each test file that uses it says `mod xtce;`, and not every one uses all
//! of it.
#![allow(dead_code)]

use std::sync::Arc;
use tcsxtce_parse::dynxtce::numbered;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::compile::compile_documents;
use tcsxtce_parse::dynxtce;
use tcsxtce_parse::model::{
    AggregateEnc, ArrayEnc, Criterion, Encoding, Error, Item, Lit, Local,
    Mission, Node, Term, VType,
};
use tcsxtce_parse::resolve::{Resolutions, ISSUES};
use tcsxtce_parse::setting::Spelling;
use tcsxtce_parse::Document;

/// The namespace of XTCE 1.3.
pub const NS: &str = "http://www.omg.org/spec/XTCE/20250214";

/// How to compile: the options the command line gives the parser.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Whether to leave out what can't be compiled instead of failing.
    pub skip: bool,
    /// How to resolve what XTCE leaves open, as `--resolve-open` gives it.
    pub resolve: Vec<&'static str>,
    /// The departures from XTCE to copy, as `--match-implementation`
    /// gives them.
    pub matching: Vec<&'static str>,
    /// Whether to start from this version's defaults, which reject every
    /// issue, rather than the readings tcs-xtce 0 took by default, which
    /// the tests written before `reject` became the default rely on.
    pub current: bool,
}

/// The `--resolve-open` value that the tests start from unless
/// [`Options::current`] is set: tcs-xtce 0's defaults.
pub const TCSXTCE_0: &str = "all:tcsxtce-0";

/// Leaves out the `--resolve-open` values left empty, each standing for
/// none, as `--resolve-open` refuses an empty value.
///
/// # Arguments
///
/// * `values` - The values.
///
/// # Returns
///
/// Those that aren't empty, in order.
pub fn given<const N: usize>(values: [&str; N]) -> impl Iterator<Item = &str> {
    values.into_iter().filter(|v| !v.is_empty())
}

/// Makes a document whose root SpaceSystem is `name`.
///
/// # Arguments
///
/// * `name` - The root SpaceSystem's name.
/// * `tm`   - What its TelemetryMetaData holds; nothing for none.
/// * `tc`   - What its CommandMetaData holds; nothing for none.
///
/// # Returns
///
/// The document's XML.
pub fn space(name: &str, tm: &str, tc: &str) -> String {
    let tm = if tm.is_empty() {
        String::new()
    } else {
        format!("<TelemetryMetaData>{tm}</TelemetryMetaData>")
    };
    let tc = if tc.is_empty() {
        String::new()
    } else {
        format!("<CommandMetaData>{tc}</CommandMetaData>")
    };
    format!(r#"<SpaceSystem xmlns="{NS}" name="{name}">{tm}{tc}</SpaceSystem>"#)
}

/// Makes a document whose root SpaceSystem is `Sat`.
///
/// # Arguments
///
/// * `tm` - What its TelemetryMetaData holds; nothing for none.
/// * `tc` - What its CommandMetaData holds; nothing for none.
///
/// # Returns
///
/// The document's XML.
pub fn mission(tm: &str, tc: &str) -> String {
    space("Sat", tm, tc)
}

/// Builds a MetaCommand with its arguments and command container entries.
///
/// # Arguments
///
/// * `name`           - The MetaCommand's name; its container is `name` +
///                      `C`.
/// * `args`           - The XML inside its ArgumentList; nothing for no
///                      list.
/// * `entries`        - The XML of its container's entries.
/// * `base`           - The name of the MetaCommand it extends; nothing for
///                      none.
/// * `base_container` - Whether, with a base, its container extends the
///                      base's, as the Element Description says it must to
///                      inherit its entries.
///
/// # Returns
///
/// The MetaCommand's XML.
pub fn command_with(
    name: &str,
    args: &str,
    entries: &str,
    base: &str,
    base_container: bool,
) -> String {
    let bc = if !base.is_empty() && base_container {
        format!(r#"<BaseContainer containerRef="{base}C"/>"#)
    } else {
        String::new()
    };
    let base = if base.is_empty() {
        String::new()
    } else {
        format!(r#"<BaseMetaCommand metaCommandRef="{base}"/>"#)
    };
    let args = if args.is_empty() {
        String::new()
    } else {
        format!("<ArgumentList>{args}</ArgumentList>")
    };
    format!(r#"<MetaCommand name="{name}">{base}{args}<CommandContainer "#)
        + &format!(r#"name="{name}C"><EntryList>{entries}</EntryList>{bc}"#)
        + "</CommandContainer></MetaCommand>"
}

/// Builds a MetaCommand with no base, as [`command_with`] does.
///
/// # Arguments
///
/// * `name`    - The MetaCommand's name; its container is `name` + `C`.
/// * `args`    - The XML inside its ArgumentList; nothing for no list.
/// * `entries` - The XML of its container's entries.
///
/// # Returns
///
/// The MetaCommand's XML.
pub fn command(name: &str, args: &str, entries: &str) -> String {
    command_with(name, args, entries, "", true)
}

/// Compiles a mission from the text of its documents.
///
/// # Arguments
///
/// * `texts` - The documents, those others build on first.
/// * `opts`  - How to compile.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// What the parser says is wrong. A document that is refused as it is
/// read, by the reader or by the check against the XTCE schema that comes
/// first, gives that refusal as [`Error::Invalid`]: the check refuses
/// many documents that a later check, which tests reach, refused before.
pub fn try_compile_with(
    texts: &[&str],
    opts: &Options,
) -> Result<Mission, Error> {
    let resolve = opts.resolutions();
    let mut docs: Vec<Document> = Vec::with_capacity(texts.len());
    for t in texts {
        match Document::read_at(t.as_bytes(), None, &resolve) {
            Ok(d) => docs.push(d),
            Err(e) => return Err(Error::Invalid(e.to_string().into())),
        }
    }
    let roots = docs.iter().map(|d| &d.root).collect();
    compile_documents(roots, opts.skip, resolve)
}

/// Compiles a mission from one document, with the default options.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The mission, or what the parser says is wrong.
///
/// # Errors
///
/// What the parser says is wrong.
pub fn try_compile(text: &str) -> Result<Mission, Error> {
    try_compile_with(&[text], &Options::default())
}

/// Compiles a mission from one document, which must compile.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The mission.
///
/// # Panics
///
/// If the parser refuses it.
pub fn compile(text: &str) -> Mission {
    try_compile(text).unwrap_or_else(|e| panic!("{}: {e}", e.class()))
}

/// Compiles a mission from documents, which must compile.
///
/// # Arguments
///
/// * `texts` - The documents, those others build on first.
/// * `opts`  - How to compile.
///
/// # Returns
///
/// The mission.
///
/// # Panics
///
/// If the parser refuses them.
pub fn compile_with(texts: &[&str], opts: &Options) -> Mission {
    try_compile_with(texts, opts)
        .unwrap_or_else(|e| panic!("{}: {e}", e.class()))
}

/// Checks that a document is refused as unsupported, and gives why.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// What the error says.
///
/// # Panics
///
/// If it compiles, or fails with a loop.
pub fn unsupported(text: &str) -> String {
    match try_compile(text) {
        Ok(_) => panic!("compiled, but should be unsupported"),
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
    }
}

/// Checks that a document is refused as an issue in it, with and without
/// `--skip-unsupported`, and gives why.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// What the error says.
///
/// # Panics
///
/// If it compiles either way, or fails otherwise.
pub fn invalid(text: &str) -> String {
    let mut said = String::new();
    for opts in [Options::default(), Options::skipping()] {
        match try_compile_with(&[text], &opts) {
            Err(Error::Invalid(m)) => said = m.render(Spelling::CommandLine),
            Err(e) => {
                panic!("skip {}: {}, not Invalid: {e}", opts.skip, e.class())
            }
            Ok(_) => panic!("skip {}: compiled, but is invalid", opts.skip),
        }
    }
    said
}

/// Checks that a document is refused as unsupported, saying something.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the error must say, in part.
///
/// # Panics
///
/// If it compiles, fails with a loop, or says something else.
pub fn assert_unsupported(text: &str, want: &str) {
    let got = unsupported(text);
    assert!(got.contains(want), "{got:?} does not say {want:?}");
}

/// Checks that a refusal of a point XTCE leaves open with no reading
/// names the `--resolve-open` flag it is under, and says that tcs-xtce
/// has no reading of it.
///
/// # Arguments
///
/// * `got` - The refusal's message.
/// * `tag` - The issue's tag, whose only resolution is `reject`.
///
/// # Panics
///
/// If the message doesn't say so.
pub fn assert_reject_only(got: &str, tag: &str) {
    let issue = ISSUES
        .iter()
        .find(|i| i.tag == tag)
        .unwrap_or_else(|| panic!("no issue {tag}"));
    assert_eq!(issue.resolutions, ["reject"], "{tag}");
    assert_no_reading(got, tag);
}

/// Checks that a refusal of a construct tcs-xtce has no reading of names
/// the `--resolve-open` flag it is under, and says that tcs-xtce has no
/// reading of it, where the point's other resolutions read other
/// constructs.
///
/// # Arguments
///
/// * `got` - The refusal's message.
/// * `tag` - The issue's tag.
///
/// # Panics
///
/// If the message doesn't say so.
pub fn assert_no_reading(got: &str, tag: &str) {
    assert!(
        got.contains(&format!("--resolve-open {tag}:reject rejects it"))
            && got.contains("tcs-xtce has no reading of it"),
        "{got:?} does not name {tag}:reject"
    );
}

/// Checks that a document is refused as an issue in it or as
/// unsupported, saying something.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `want`  - What the error must say, in part.
/// * `wrong` - Whether it is an issue, rather than unsupported.
///
/// # Panics
///
/// If it compiles, fails otherwise, or says something else.
pub fn assert_refused_as(text: &str, want: &str, wrong: bool) {
    if wrong {
        assert_invalid(text, want);
    } else {
        assert_unsupported(text, want);
    }
}

/// Checks that a document with a loop in it fails to compile, with
/// `--skip-unsupported` as without it.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `message` - What the error must say, in part.
///
/// # Panics
///
/// If it compiles, fails otherwise, or says something else.
pub fn assert_loop(text: &str, message: &str) {
    for skip in [false, true] {
        let opts = Options {
            skip,
            ..Options::default()
        };
        match try_compile_with(&[text], &opts) {
            Err(Error::Cycle(m)) => {
                let m = m.render(Spelling::CommandLine);
                assert!(
                    m.contains(message),
                    "skip {skip}: {m:?} does not say {message:?}"
                )
            }
            Err(e) => panic!("skip {skip}: {}: {e}", e.class()),
            Ok(_) => panic!("skip {skip}: compiled, but has a loop"),
        }
    }
}

/// Checks that a document is refused as an issue in it, with and without
/// `--skip-unsupported`.
///
/// # Arguments
///
/// * `text` - The document.
/// * `want` - What the error must say, in part.
///
/// # Panics
///
/// If it compiles either way, fails otherwise, or the error says
/// something else.
pub fn assert_invalid(text: &str, want: &str) {
    assert_invalid_all(&[text], want);
}

/// Checks that documents are refused as an issue in them, with and
/// without `--skip-unsupported`.
///
/// # Arguments
///
/// * `texts` - The documents, those others build on first.
/// * `want`  - What the error must say, in part.
///
/// # Panics
///
/// If they compile either way, fail otherwise, or the error says
/// something else.
pub fn assert_invalid_all(texts: &[&str], want: &str) {
    for opts in [Options::default(), Options::skipping()] {
        match try_compile_with(texts, &opts) {
            Err(Error::Invalid(m)) => {
                let m = m.render(Spelling::CommandLine);
                assert!(
                    m.contains(want),
                    "skip {}: {m:?} does not say {want:?}",
                    opts.skip
                )
            }
            Err(e) => {
                panic!("skip {}: {}, not Invalid: {e}", opts.skip, e.class())
            }
            Ok(_) => panic!("skip {}: compiled, but is invalid", opts.skip),
        }
    }
}

/// Compiles a mission from one document with `--skip-unsupported`.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The mission, without what can't be compiled.
///
/// # Panics
///
/// If the parser refuses it all the same.
pub fn compile_skipping(text: &str) -> Mission {
    compile_with(&[text], &Options::skipping())
}

/// Compiles a mission from documents with the default options, which must
/// compile.
///
/// # Arguments
///
/// * `texts` - The documents, those others build on first.
///
/// # Returns
///
/// The mission.
///
/// # Panics
///
/// If the parser refuses them.
pub fn compile_all(texts: &[&str]) -> Mission {
    compile_with(texts, &Options::default())
}

/// Checks that documents are refused as unsupported, saying something.
///
/// # Arguments
///
/// * `texts` - The documents, those others build on first.
/// * `want`  - What the error must say, in part.
///
/// # Panics
///
/// If they compile, or fail otherwise, or the error says something else.
pub fn assert_refused(texts: &[&str], want: &str) {
    match try_compile_with(texts, &Options::default()) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(m.contains(want), "{m:?} does not say {want:?}")
        }
        Err(e) => panic!("{want}: {}: {e}", e.class()),
        Ok(_) => panic!("{want}: compiled, but should be unsupported"),
    }
}

impl Options {
    /// The options of `--skip-unsupported`.
    ///
    /// # Returns
    ///
    /// The default options, but skipping what can't be compiled.
    pub fn skipping() -> Self {
        Options {
            skip: true,
            ..Options::default()
        }
    }

    /// The options of one `--resolve-open` value.
    ///
    /// # Arguments
    ///
    /// * `flags` - The value, as `issue:resolution`, several separated by
    ///             commas.
    ///
    /// # Returns
    ///
    /// The default options, but resolving as `flags` says.
    pub fn resolving(flags: &'static str) -> Self {
        Options {
            resolve: vec![flags],
            ..Options::default()
        }
    }

    /// The options tests/mission/demo-assigned.xtce is compiled with,
    /// which tests/mission/demo-assigned.options gives for the Makefile
    /// and the tests alike: a `--resolve-open` or
    /// `--match-implementation` and its value on each line. They start
    /// from this version's defaults, as the Makefile's do.
    ///
    /// # Returns
    ///
    /// This version's default options, but resolving and copying
    /// departures as that file says.
    ///
    /// # Panics
    ///
    /// If a line of the file isn't one of those options and a value.
    pub fn demo_assigned() -> Self {
        const FILE: &str =
            include_str!("../../../../tests/mission/demo-assigned.options");
        let mut opts = Options {
            current: true,
            ..Options::default()
        };
        for line in FILE.lines() {
            match line.split_once(' ') {
                Some(("--resolve-open", v)) => opts.resolve.push(v),
                Some(("--match-implementation", v)) => opts.matching.push(v),
                _ => panic!(
                    "demo-assigned.options: {line:?} is not \
                     --resolve-open or --match-implementation and a value"
                ),
            }
        }
        opts
    }

    /// The resolutions these options give, as the command line makes
    /// them: starting from tcs-xtce 0's defaults unless
    /// [`Options::current`] is set.
    ///
    /// # Returns
    ///
    /// The resolutions, with the departures to copy.
    ///
    /// # Panics
    ///
    /// If a `--resolve-open` or `--match-implementation` value is
    /// invalid, as it is the test that is wrong.
    pub fn resolutions(&self) -> Resolutions {
        let start = (!self.current).then_some(TCSXTCE_0);
        // A value left empty, for none, is no value at all, as
        // --resolve-open refuses an empty one.
        let given = self.resolve.iter().copied().filter(|f| !f.is_empty());
        let mut resolve = Resolutions::parse(start.into_iter().chain(given))
            .expect("valid --resolve-open");
        resolve
            .match_implementations(self.matching.iter().copied())
            .expect("valid --match-implementation");
        resolve
    }

    /// The options of this version's defaults, which reject every issue.
    ///
    /// # Arguments
    ///
    /// * `flags` - A `--resolve-open` value on top of them, as
    ///             `issue:resolution`, several separated by commas; empty
    ///             for none.
    ///
    /// # Returns
    ///
    /// The options.
    pub fn current(flags: &'static str) -> Self {
        Options {
            resolve: vec![flags],
            current: true,
            ..Options::default()
        }
    }

    /// The options of one `--match-implementation` value.
    ///
    /// # Arguments
    ///
    /// * `flags` - The value, as `departure:implementation`, several
    ///             separated by commas.
    ///
    /// # Returns
    ///
    /// The default options, but copying the departures `flags` names.
    pub fn matching(flags: &'static str) -> Self {
        Options {
            matching: vec![flags],
            ..Options::default()
        }
    }
}

/// Compiles a document with `--resolve-open` values.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` values.
///
/// # Returns
///
/// Nothing, or the error's text.
pub fn resolved(text: &str, resolve: &'static str) -> Result<(), String> {
    try_compile_with(&[text], &Options::resolving(resolve))
        .map(|_| ())
        .map_err(|e| e.render(Spelling::CommandLine))
}

/// Asserts that an issue's `reject` rejects a document, naming the issue,
/// and, where tcs-xtce 0 read the issue otherwise by default, that this
/// version's defaults reject it too and the `tcsxtce-0` pins take it.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `reject` - The issue's `reject`, as `issue:reject`.
///
/// # Panics
///
/// If the document is taken, or the error says something else.
pub fn assert_rejected(text: &str, reject: &'static str) {
    let got = resolved(text, reject).unwrap_err();
    assert!(got.contains(&format!("{reject} rejects it")), "{got}");
    let tag = reject.strip_suffix(":reject").expect("an issue's reject");
    if was_other(tag) {
        assert_default_rejects(text, tag);
    }
}

/// Says whether an issue's default in tcs-xtce 0 was another reading
/// than its default now, which is `reject` for most issues but not all:
/// `array-order`'s, for one, is `row-major`, its reading in tcs-xtce 0
/// too.
///
/// # Arguments
///
/// * `tag` - The issue's tag.
///
/// # Returns
///
/// Whether `tcsxtce-0` gives another reading than the default.
pub fn was_other(tag: &str) -> bool {
    ISSUES
        .iter()
        .find(|is| is.tag == tag)
        .is_some_and(|is| is.versions[0] != is.resolutions[0])
}

/// Asserts that an issue's `reject` rejects one document and takes
/// another.
///
/// # Arguments
///
/// * `bad`    - A document the issue's readings differ on.
/// * `fine`   - One they agree on.
/// * `reject` - The issue's `reject`, as `issue:reject`.
///
/// # Panics
///
/// If either isn't so.
pub fn assert_rejects(bad: &str, fine: &str, reject: &'static str) {
    assert_rejected(bad, reject);
    assert_eq!(resolved(fine, reject), Ok(()), "{reject}");
}

/// Asserts that this version's defaults refuse a document that an
/// issue's readings differ on, as unsupported, and that the issue's
/// `tcsxtce-0` pin, alone and through `all:tcsxtce-0`, takes it, as
/// tcs-xtce 0's default reading of the issue did.
///
/// With every other issue read as tcs-xtce 0 did, the refusal names the
/// issue's `reject` and the pins that relax it. With this version's
/// defaults throughout, the document may reach another issue's `reject`
/// first, so only the kind is checked; and with the issue's own pin, no
/// refusal names the issue.
///
/// # Arguments
///
/// * `text` - A document the issue's readings differ on.
/// * `tag`  - The issue's tag.
///
/// # Panics
///
/// If any of that isn't so.
pub fn assert_default_rejects(text: &str, tag: &'static str) {
    let want = format!("{tag}:reject rejects it");
    match try_compile_with(&[text], &Options::current("")) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(m.contains(":reject rejects it"), "{tag}: {m:?}")
        }
        Err(e) => panic!("{tag}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{tag}: compiled, but its default should reject"),
    }
    let reject: &'static str = Box::leak(format!("{tag}:reject").into());
    match try_compile_with(&[text], &Options::resolving(reject)) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(m.contains(&want), "{m:?} does not say {want:?}");
            let pins = format!("{tag}:tcsxtce-0 or all:tcsxtce-0");
            assert!(m.contains(&pins), "{m:?} does not say {pins:?}");
        }
        Err(e) => panic!("{reject}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{reject}: compiled"),
    }
    let one: &'static str = Box::leak(format!("{tag}:tcsxtce-0").into());
    if let Err(e) = try_compile_with(&[text], &Options::current(one)) {
        let m = e.render(Spelling::CommandLine);
        assert!(!m.contains(&want), "{one}: {m}");
    }
    for pins in ["", one] {
        if let Err(e) = try_compile_with(&[text], &Options::resolving(pins)) {
            panic!("{TCSXTCE_0},{pins}: {}: {e}", e.class());
        }
    }
}

// --- document pieces ----------------------------------------------------

/// The argument types of the command tests: an 8-bit integer U8.
pub const U8_ARG: &str = r#"
    <ArgumentTypeSet>
      <IntegerArgumentType name="U8"><IntegerDataEncoding sizeInBits="8"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>"#;

/// Builds a ParameterRefEntry for each of some parameters.
///
/// # Arguments
///
/// * `names` - The parameters' names, in order.
///
/// # Returns
///
/// The entries' XML.
pub fn param_refs<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    names
        .into_iter()
        .map(|n| format!(r#"<ParameterRefEntry parameterRef="{n}"/>"#))
        .collect()
}

/// Builds an array Dimension.
///
/// # Arguments
///
/// * `start` - The XML inside its StartingIndex.
/// * `end`   - The XML inside its EndingIndex.
///
/// # Returns
///
/// The Dimension's XML.
pub fn dim(start: &str, end: &str) -> String {
    format!(
        "<Dimension><StartingIndex>{start}</StartingIndex>\
         <EndingIndex>{end}</EndingIndex></Dimension>"
    )
}

/// Builds a FixedValue.
///
/// # Arguments
///
/// * `v` - Its value.
///
/// # Returns
///
/// Its XML.
pub fn fixed(v: i64) -> String {
    format!("<FixedValue>{v}</FixedValue>")
}

/// A BinaryEncoding of a fixed size.
///
/// # Arguments
///
/// * `bits` - The size.
///
/// # Returns
///
/// Its XML.
pub fn fixed_size(bits: i64) -> String {
    format!(
        "<BinaryEncoding><SizeInBits><FixedValue>{bits}</FixedValue>\
         </SizeInBits></BinaryEncoding>"
    )
}

/// The commands of the tests of the sizes of the containers a
/// command's container extends (the user's decisions Q-dp-26 and
/// Q-dp-27, and Table 4-19 for CommandContainers): B, whose container
/// BC holds X; D, extending B, whose container DC extends BC with Y; E,
/// extending B with no container of its own; P, whose container
/// includes DC; S, whose container extends Head, a container of the
/// CommandContainerSet holding K, with X; and Q, whose container
/// includes SC. Each argument
/// and K are 8 bits.
///
/// # Arguments
///
/// * `bc`   - BC's BinaryEncoding, or nothing for none.
/// * `dc`   - DC's BinaryEncoding, or nothing for none.
/// * `head` - Head's BinaryEncoding, or nothing for none.
/// * `sc`   - SC's BinaryEncoding, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
pub fn base_size_commands(bc: &str, dc: &str, head: &str, sc: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="K" parameterTypeRef="U8"/>
        </ParameterSet>
        <ArgumentTypeSet>
          <IntegerArgumentType name="A8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet>
          <MetaCommand name="B">
            <ArgumentList><Argument name="X" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="BC">{bc}<EntryList>
              <ArgumentRefEntry argumentRef="X"/></EntryList>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="D"><BaseMetaCommand metaCommandRef="B"/>
            <ArgumentList><Argument name="Y" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="DC">{dc}<EntryList>
              <ArgumentRefEntry argumentRef="Y"/></EntryList>
              <BaseContainer containerRef="BC"/>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="E"><BaseMetaCommand metaCommandRef="B"/>
          </MetaCommand>
          <MetaCommand name="P">
            <CommandContainer name="PC"><EntryList>
              <ContainerRefEntry containerRef="DC"/></EntryList>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="S">
            <ArgumentList><Argument name="X" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="SC">{sc}<EntryList>
              <ArgumentRefEntry argumentRef="X"/></EntryList>
              <BaseContainer containerRef="Head"/>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="Q">
            <CommandContainer name="QC"><EntryList>
              <ContainerRefEntry containerRef="SC"/></EntryList>
            </CommandContainer>
          </MetaCommand>
        </MetaCommandSet>
        <CommandContainerSet>
          <CommandContainer name="Head">{head}<EntryList>
            <ParameterRefEntry parameterRef="K"/></EntryList>
          </CommandContainer>
        </CommandContainerSet>"#
        ),
    )
}

/// Builds a DynamicValue of a parameter with a LinearAdjustment.
///
/// # Arguments
///
/// * `param`     - The parameter's name.
/// * `slope`     - The adjustment's slope.
/// * `intercept` - The adjustment's intercept.
///
/// # Returns
///
/// The DynamicValue's XML.
pub fn dynamic_with(param: &str, slope: &str, intercept: &str) -> String {
    format!(r#"<DynamicValue><ParameterInstanceRef parameterRef="{param}"/>"#)
        + &format!(
            r#"<LinearAdjustment slope="{slope}" intercept="{intercept}"/>"#
        )
        + "</DynamicValue>"
}

/// Builds a DynamicValue of a parameter, unadjusted.
///
/// # Arguments
///
/// * `param` - The parameter's name.
///
/// # Returns
///
/// The DynamicValue's XML.
pub fn dynamic(param: &str) -> String {
    dynamic_with(param, "1", "0")
}

/// Builds telemetry with arrays: an array type A of `element`, an array
/// AA of two A, the parameters N (a count), F (a float), Arr (an A) and
/// Nested (an AA), and a container P with `entries`.
///
/// # Arguments
///
/// * `dims`       - The XML inside A's DimensionList.
/// * `entries`    - The XML of the container's entries.
/// * `count_type` - The type of N.
/// * `element`    - The type of A's elements.
///
/// # Returns
///
/// The XTCE document.
pub fn array_mission(
    dims: &str,
    entries: &str,
    count_type: &str,
    element: &str,
) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
          </IntegerParameterType>
          <IntegerParameterType name="Small" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
            <ValidRange minInclusive="0" maxInclusive="5"/>
          </IntegerParameterType>
          <IntegerParameterType name="U32" signed="false">
            <IntegerDataEncoding sizeInBits="32"/>
          </IntegerParameterType>
          <IntegerParameterType name="U16" signed="false">
            <IntegerDataEncoding sizeInBits="16"/>
          </IntegerParameterType>
          <FloatParameterType name="F32">
            <FloatDataEncoding sizeInBits="32"/>
          </FloatParameterType>
          <ArrayParameterType name="A" arrayTypeRef="{element}">
            <DimensionList>{dims}</DimensionList>
          </ArrayParameterType>
          <ArrayParameterType name="AA" arrayTypeRef="A">
            <DimensionList>{}</DimensionList>
          </ArrayParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="{count_type}"/>
          <Parameter name="F" parameterTypeRef="F32"/>
          <Parameter name="Arr" parameterTypeRef="A"/>
          <Parameter name="Nested" parameterTypeRef="AA"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{entries}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#,
            dim(&fixed(0), &fixed(1))
        ),
        "",
    )
}

/// Builds telemetry with an aggregate parameter Agg of type A, and a U8
/// parameter N.
///
/// # Arguments
///
/// * `types`   - More parameter types' XML, which must define A.
/// * `entries` - The XML of container P's entries.
///
/// # Returns
///
/// The XTCE document.
pub fn aggregate_mission(types: &str, entries: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
          </IntegerParameterType>
          {types}
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="Agg" parameterTypeRef="A"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{entries}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds an AggregateParameterType.
///
/// # Arguments
///
/// * `name`    - The type's name.
/// * `members` - Each member's name and type.
///
/// # Returns
///
/// The type's XML.
pub fn aggregate(name: &str, members: &[(&str, &str)]) -> String {
    let body: String = members
        .iter()
        .map(|(n, t)| format!(r#"<Member name="{n}" typeRef="{t}"/>"#))
        .collect();
    format!(r#"<AggregateParameterType name="{name}"><MemberList>{body}"#)
        + "</MemberList></AggregateParameterType>"
}

/// Builds a mission with one packet P holding a parameter X.
///
/// # Arguments
///
/// * `types` - The parameter types' XML.
/// * `ref_`  - The name of X's type.
///
/// # Returns
///
/// The XTCE document.
pub fn typed(types: &str, ref_: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>{types}</ParameterTypeSet>
        <ParameterSet><Parameter name="X" parameterTypeRef="{ref_}"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P">
          <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
        </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Decodes container P of a mission [`typed`] builds with the run-time
/// codec and gives X's value.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// X's value as Debug text.
///
/// # Errors
///
/// The kind of error decoding gives.
pub fn decoded(
    m: &dynxtce::Mission,
    data: &[u8],
) -> Result<String, &'static str> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch).map_err(|e| match e {
        dynxtce::RunError::Packet(p) => p.error.kind(),
        e => panic!("{e}"),
    })?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    Ok(format!("{:?}", store.get(x).unwrap()))
}

/// Encodes container P of a mission [`typed`] builds with the run-time
/// codec, X set to a value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `v` - X's value.
///
/// # Returns
///
/// The packet's bytes.
///
/// # Errors
///
/// Why X or the packet was refused, as text.
pub fn encoded(
    m: &dynxtce::Mission,
    v: dynxtce::Datum<'_>,
) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let mut store = m.store();
    store.set(x, v).map_err(|e| format!("set: {e:?}"))?;
    let mut out = Buffer::with_capacity(64);
    m.pack(p, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| format!("pack: {e}"))
}

/// A mission's data types, the first of three documents, as Yamcs's PUS
/// example is split: a parameter type and an argument type U8.
///
/// # Returns
///
/// The XTCE document.
pub fn types_doc() -> String {
    space(
        "dt",
        r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
             </IntegerParameterType></ParameterTypeSet>"#,
        r#"<ArgumentTypeSet>
             <IntegerArgumentType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/>
             </IntegerArgumentType></ArgumentTypeSet>"#,
    )
}

/// The packet header and abstract command of the mission of
/// [`types_doc`], which build on its types.
///
/// # Returns
///
/// The XTCE document.
pub fn header_doc() -> String {
    let cmd = command(
        "Cmd",
        r#"<Argument name="Op" argumentTypeRef="/dt/U8"/>"#,
        r#"<ArgumentRefEntry argumentRef="Op"/>"#,
    )
    .replace("<MetaCommand ", r#"<MetaCommand abstract="true" "#);
    space(
        "hdr",
        r#"<ParameterSet>
             <Parameter name="Id" parameterTypeRef="/dt/U8"/>
           </ParameterSet>
           <ContainerSet>
             <SequenceContainer name="Packet" abstract="true">
               <EntryList><ParameterRefEntry parameterRef="Id"/>
               </EntryList>
             </SequenceContainer>
           </ContainerSet>"#,
        &format!("<MetaCommandSet>{cmd}</MetaCommandSet>"),
    )
}

/// The application's packets of the mission of [`types_doc`], which
/// build on both other documents, by an absolute path and by relative
/// paths that climb with `..`.
///
/// # Returns
///
/// The XTCE document.
pub fn app_doc() -> String {
    space(
        "app",
        r#"<ParameterSet>
             <Parameter name="Temp" parameterTypeRef="../dt/U8"/>
           </ParameterSet>
           <ContainerSet>
             <SequenceContainer name="Status">
               <EntryList><ParameterRefEntry parameterRef="Temp"/>
               </EntryList>
               <BaseContainer containerRef="../hdr/Packet">
                 <RestrictionCriteria>
                   <Comparison parameterRef="/hdr/Id" value="5"/>
                 </RestrictionCriteria>
               </BaseContainer>
             </SequenceContainer>
           </ContainerSet>"#,
        r#"<MetaCommandSet>
             <MetaCommand name="Ping">
               <BaseMetaCommand metaCommandRef="/hdr/Cmd">
                 <ArgumentAssignmentList>
                   <ArgumentAssignment argumentName="Op"
                     argumentValue="1"/>
                 </ArgumentAssignmentList>
               </BaseMetaCommand>
             </MetaCommand>
           </MetaCommandSet>"#,
    )
}

// --- finding things in the model ----------------------------------------

/// Gives a mission's first node.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The node.
///
/// # Panics
///
/// If the mission has none.
pub fn first(m: &Mission) -> &Node {
    m.nodes[0].get(&m.recs)
}

/// Finds a node of a mission by its name.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The node's XTCE name.
///
/// # Returns
///
/// The first node of that name.
///
/// # Panics
///
/// If there is none.
pub fn node<'m>(m: &'m Mission, name: &str) -> &'m Node {
    m.nodes
        .iter()
        .map(|n| n.get(&m.recs))
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("no node {name}"))
}

/// Gives a field of a mission's first node.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `i` - The field's place among the node's.
///
/// # Returns
///
/// The field's value.
///
/// # Panics
///
/// If there is no such field.
pub fn field(m: &Mission, i: usize) -> &Local {
    first(m).fields[i].1.get(&m.recs)
}

/// Gives the type of a field of a mission's first node.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `i` - The field's place among the node's.
///
/// # Returns
///
/// Its type.
///
/// # Panics
///
/// If there is no such field.
pub fn field_vt(m: &Mission, i: usize) -> &Arc<VType> {
    field(m, i).vt()
}

/// Gives the type of the last field of a mission's first node.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// Its type.
///
/// # Panics
///
/// If the node has no fields.
pub fn last_vt(m: &Mission) -> &Arc<VType> {
    first(m).fields.last().expect("a field").1.get(&m.recs).vt()
}

/// Gives the field names of a node: the generated struct's.
///
/// # Arguments
///
/// * `n` - The node.
///
/// # Returns
///
/// The names, in order.
pub fn field_names(n: &Node) -> Vec<&str> {
    n.fields.iter().map(|(f, _)| f.as_str()).collect()
}

/// Gives the names of the values of a node's fields, as the document has
/// them.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - The node.
///
/// # Returns
///
/// The names, in the fields' order.
pub fn local_names<'r>(m: &'r Mission, n: &Node) -> Vec<&'r str> {
    n.fields
        .iter()
        .map(|(_, lc)| lc.get(&m.recs).name.as_str())
        .collect()
}

/// Gives the values a node fixes, by name.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - The node.
///
/// # Returns
///
/// Each fixed value's name and value, in the node's order.
pub fn fixed_values(m: &Mission, n: &Node) -> Vec<(String, Lit)> {
    n.fixed
        .0
        .iter()
        .map(|(lc, v)| (lc.get(&m.recs).name.clone(), v.clone()))
        .collect()
}

/// Gives the text of each of some terms.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `terms` - The terms.
///
/// # Returns
///
/// Each one as written.
pub fn texts(m: &Mission, terms: &[Term]) -> Vec<String> {
    terms.iter().map(|t| t.text(&m.recs)).collect()
}

/// Gives the name of an item's kind, as the Python class has it.
///
/// # Arguments
///
/// * `it` - The item.
///
/// # Returns
///
/// Its kind's name.
pub fn kind(it: &Item) -> &'static str {
    match it {
        Item::Seek(_) => "Seek",
        Item::Mark(_) => "Mark",
        Item::Value(_) => "Value",
        Item::Segment(_) => "Segment",
        Item::Fixed(_) => "Fixed",
        Item::Pad(_) => "Pad",
        Item::Cond(_) => "Cond",
        Item::Require(_) => "Require",
        Item::Fill(_) => "Fill",
        Item::Verify(_) => "Verify",
        Item::Transform(_) => "Transform",
        Item::EndSeek(_) => "EndSeek",
        Item::NextSeek(_) => "NextSeek",
        Item::TailSeek(_) => "TailSeek",
        Item::TailPad(_) => "TailPad",
    }
}

/// Gives the aggregate encoding of a type.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Its encoding.
///
/// # Panics
///
/// If it isn't an aggregate.
pub fn agg(vt: &VType) -> &AggregateEnc {
    match &vt.enc {
        Encoding::Aggregate(a) => a,
        e => panic!("not an aggregate: {e:?}"),
    }
}

/// Gives the array encoding of a type.
///
/// # Arguments
///
/// * `vt` - The type.
///
/// # Returns
///
/// Its encoding.
///
/// # Panics
///
/// If it isn't an array.
pub fn array(vt: &VType) -> &ArrayEnc {
    match &vt.enc {
        Encoding::Array(a) => a,
        e => panic!("not an array: {e:?}"),
    }
}

/// Gives a term's comparison.
///
/// # Arguments
///
/// * `t` - The term.
/// * `m` - The mission.
///
/// # Returns
///
/// The comparison.
///
/// # Panics
///
/// If it isn't one.
pub fn criterion<'r>(t: &Term, m: &'r Mission) -> &'r Criterion {
    match t {
        Term::Criterion(c) => c.get(&m.recs),
        _ => panic!("not a comparison"),
    }
}

/// Makes an integer literal.
///
/// # Arguments
///
/// * `v` - Its value.
///
/// # Returns
///
/// The literal.
pub fn int(v: i64) -> Lit {
    Lit::Int(v.into())
}

/// Container P's entries for a count N, then the array Arr it counts.
pub const COUNT_THEN_ARRAY: &str = concat!(
    r#"<ParameterRefEntry parameterRef="N"/>"#,
    r#"<ArrayParameterRefEntry parameterRef="Arr"/>"#
);

/// Reads a mission into the run-time codec with resolutions, on top of
/// tcs-xtce 0's defaults, which the tests that use it were written for;
/// the run-time codec must support everything in it.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` value: resolutions separated by
///             commas, or nothing for none.
///
/// # Returns
///
/// The mission.
///
/// # Panics
///
/// If it can't be read, or has something the codec can't run.
pub fn runtime(text: &str, flags: &str) -> dynxtce::Mission {
    // An empty value is refused, as --resolve-open refuses one: nothing
    // for none is no value at all.
    let given = Some(flags).filter(|f| !f.is_empty());
    let resolve =
        Resolutions::parse([TCSXTCE_0].into_iter().chain(given)).unwrap();
    let m =
        dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
            .unwrap_or_else(|e| panic!("{flags}: {e}"));
    assert_eq!(m.unsupported(), Vec::<String>::new());
    m
}

/// Decodes a packet with the run-time codec and encodes what it decoded
/// again.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `path`    - The container's or meta-command's path.
/// * `command` - Whether it is a meta-command.
/// * `data`    - The packet.
///
/// # Returns
///
/// The packet encoded again.
///
/// # Errors
///
/// What decoding or encoding says, as text.
pub fn round_trip(
    m: &dynxtce::Mission,
    path: &str,
    command: bool,
    data: &[u8],
) -> Result<Vec<u8>, String> {
    let node = if command {
        m.meta_command(m.top(), path).unwrap()
    } else {
        m.container(m.top(), path).unwrap()
    };
    let mut scratch = m.scratch();
    let got = m
        .unpack(node, data, &mut scratch)
        .map_err(|e| e.to_string())?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Buffer::with_capacity(64);
    m.pack(got, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

/// Maps the XTCE names the run-time codec reports algorithm outputs and
/// fields' validity by to the identifiers generated code gives them, for
/// tests that compare the two.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// Each output parameter's and field's XTCE name, and its identifier.
pub fn generated_idents(
    m: &dynxtce::Mission,
) -> std::collections::HashMap<String, String> {
    let model = m.model();
    let mut idents = std::collections::HashMap::new();
    for n in &model.nodes {
        let n = n.get(&model.recs);
        for a in &n.algorithms {
            idents.insert(a.output_name().to_string(), a.name.clone());
        }
        for (ident, l, _) in &n.validity {
            idents.insert(l.get(&model.recs).name.clone(), ident.clone());
        }
    }
    idents
}
