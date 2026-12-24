//! Tests of how the parser compiles a mission split over several
//! documents, types derived from base types, and command containers that
//! extend their base commands'. Ported from the MultiDocumentTests,
//! BaseTypeTests and CommandContainerTests of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::model::{walk, Error, Item, Lit, Mission, Node};
use tcsxtce_parse::setting::Spelling;
use xtce::{
    app_doc, assert_invalid, assert_invalid_all, assert_loop, command,
    command_with, compile, compile_all, compile_with, field_names, field_vt,
    fixed_values, header_doc, mission, node, space, texts, try_compile_with,
    typed, types_doc, Options, U8_ARG,
};

// --- documents ----------------------------------------------------------

/// Finds a node of a mission by its qualified name.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `key` - The node's qualified name.
///
/// # Returns
///
/// The node.
///
/// # Panics
///
/// If there is none.
fn keyed<'r>(m: &'r Mission, key: &str) -> &'r Node {
    m.nodes
        .iter()
        .map(|n| n.get(&m.recs))
        .find(|n| n.key == key)
        .unwrap_or_else(|| panic!("no node {key}"))
}

/// Gives the qualified names of a mission's nodes, sorted.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The names.
fn keys(m: &Mission) -> Vec<String> {
    let mut out: Vec<String> =
        m.nodes.iter().map(|n| n.get(&m.recs).key.clone()).collect();
    out.sort();
    out
}

// --- MultiDocumentTests -------------------------------------------------

#[test]
fn references_reach_other_documents() {
    let m = compile_all(&[&types_doc(), &header_doc(), &app_doc()]);
    assert_eq!(keys(&m), ["/app/Ping", "/app/Status"]);
    let status = keyed(&m, "/app/Status");
    assert_eq!(field_names(status), ["temp"]);
    let base = status.base.expect("a base").get(&m.recs);
    assert_eq!(base.key, "/hdr/Packet");
    assert_eq!(status.max_bytes, 2);
    assert_eq!(keyed(&m, "/app/Ping").max_bytes, 1);
}

#[test]
fn named_for_the_last_document() {
    let m = compile_all(&[&types_doc(), &header_doc(), &app_doc()]);
    assert_eq!(m.name, "app");
    assert_eq!(m.spaces, ["dt", "hdr", "app"]);
}

#[test]
fn order_does_not_matter() {
    let a = compile_all(&[&types_doc(), &header_doc(), &app_doc()]);
    let b = compile_all(&[&app_doc(), &types_doc(), &header_doc()]);
    assert_eq!(keys(&a), keys(&b));
}

#[test]
fn a_missing_document_leaves_references_unresolved() {
    assert_invalid_all(
        &[&header_doc(), &app_doc()],
        "unresolved parameter type reference '/dt/U8'",
    );
}

#[test]
fn root_names_differ() {
    assert_invalid_all(
        &[&types_doc(), &header_doc(), &types_doc()],
        "two documents have the root SpaceSystem 'dt'",
    );
}

#[test]
fn one_document_is_the_same_as_before() {
    let m = compile_all(&[&mission("", "")]);
    assert_eq!(m.name, "Sat");
    assert_eq!(m.spaces, ["Sat"]);
}

#[test]
fn relative_paths_follow_path_scope() {
    // "a qualified NameReference refers to an item specifically pointed to
    // by the path" (Element Description, 3.3.1 b): from /app, hdr/Packet
    // is /app/hdr/Packet, not /hdr/Packet, under --resolve-open
    // path-scope:exact, which tcs-xtce 0's defaults give. Yamcs looks for
    // it from each enclosing SpaceSystem too, as yamcs-cfs's
    // cfs-ccsds/cfs-cmd is, and so finds /hdr/Packet, which
    // path-scope:upward, the default by the user's decision, does too
    // (undefined 91).
    let app = app_doc().replace(
        r#"containerRef="../hdr/Packet""#,
        r#"containerRef="hdr/Packet""#,
    );
    assert_invalid_all(
        &[&types_doc(), &header_doc(), &app],
        "unresolved container reference 'hdr/Packet'",
    );
    // The documents name types by absolute paths from a root, which
    // absolute-path's default refuses (undefined 101).
    for opts in [
        Options::resolving("path-scope:upward"),
        Options::current("absolute-path:root-named"),
    ] {
        let m = compile_with(&[&types_doc(), &header_doc(), &app], &opts);
        let status = keyed(&m, "/app/Status");
        assert_eq!(status.base.unwrap().get(&m.recs).key, "/hdr/Packet");
    }
    // The readings differ on it, so path-scope:reject refuses it.
    match try_compile_with(
        &[&types_doc(), &header_doc(), &app],
        &Options::current("path-scope:reject"),
    ) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(
                m.contains("--resolve-open path-scope:reject rejects it")
                    && m.contains("from /app it names nothing"),
                "{m}"
            )
        }
        other => panic!("under path-scope:reject: {other:?}"),
    }
}

#[test]
fn dot_paths_are_not_searched_upward() {
    // ./Packet names only a container in the current SpaceSystem.
    let app = app_doc().replace(
        r#"containerRef="../hdr/Packet""#,
        r#"containerRef="./Packet""#,
    );
    assert_invalid_all(
        &[&types_doc(), &header_doc(), &app],
        "unresolved container reference './Packet'",
    );
}

/// A mission whose root Sat has X, and whose SpaceSystem Sub, in Sat, has
/// Y, with a container P of one entry.
///
/// # Arguments
///
/// * `in_sub` - Whether P is in Sub, rather than in Sat.
/// * `r`      - P's entry's parameterRef.
///
/// # Returns
///
/// The document.
fn own_named(in_sub: bool, r: &str) -> String {
    let p = format!(
        r#"<ContainerSet><SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="{r}"/></EntryList>
           </SequenceContainer></ContainerSet>"#
    );
    let (root_p, sub_p) = if in_sub { ("", &*p) } else { (&*p, "") };
    let sub = format!(
        r#"<SpaceSystem name="Sub"><TelemetryMetaData><ParameterSet>
             <Parameter name="Y" parameterTypeRef="/Sat/U8"/>
           </ParameterSet>{sub_p}</TelemetryMetaData></SpaceSystem>"#
    );
    mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="U8"
                 signed="false"><IntegerDataEncoding sizeInBits="8"/>
               </IntegerParameterType></ParameterTypeSet>
             <ParameterSet><Parameter name="X" parameterTypeRef="U8"/>
             </ParameterSet>{root_p}"#
        ),
        "",
    )
    .replace("</SpaceSystem>", &format!("{sub}</SpaceSystem>"))
}

#[test]
fn a_paths_first_step_may_name_its_own_space_system() {
    // Undefined 86 on a path's first step: from inside the root Sat,
    // Sat/X names /Sat/X if Sat counts itself as a node of the tree
    // searched, and from inside Sub, Sub/Y names /Sat/Sub/Y. Under
    // path-scope:upward the path names the same from the SpaceSystem
    // above, so the self-name readings agree; under exact they differ.
    let outcome = |text: &str, flags: &'static str| match try_compile_with(
        &[text],
        &Options::resolving(flags),
    ) {
        Ok(_) => "found".to_string(),
        Err(Error::Unsupported(m)) => {
            let m = m.to_string();
            ["self-name:reject", "path-scope:reject"]
                .iter()
                .find(|t| m.contains(&format!("[\"{t}\"]) rejects it")))
                .map_or(m.clone(), |t| t.to_string())
        }
        Err(e) => format!("{}: {e}", e.class()),
    };
    let unresolved = |r: &str| r.contains("unresolved parameter reference");
    for text in [own_named(false, "Sat/X"), own_named(true, "Sub/Y")] {
        for scope in ["reject", "exact", "upward"] {
            let flags: &'static str =
                format!("self-name:includes-self,path-scope:{scope}").leak();
            assert_eq!(outcome(&text, flags), "found", "{flags}");
        }
        for (scope, want) in [
            ("reject", "self-name:reject"),
            ("exact", "self-name:reject"),
            ("upward", "found"),
        ] {
            let flags: &'static str =
                format!("self-name:reject,path-scope:{scope}").leak();
            assert_eq!(outcome(&text, flags), want, "{flags}");
        }
        // tcs-xtce 0 didn't read it so, and its pin still doesn't.
        let flags = "self-name:tcsxtce-0,path-scope:exact";
        assert!(unresolved(&outcome(&text, flags)), "{flags}");
        let flags = "self-name:tcsxtce-0,path-scope:reject";
        assert_eq!(outcome(&text, flags), "path-scope:reject", "{flags}");
    }
    // The message names the path to write.
    let got = try_compile_with(
        &[&own_named(false, "Sat/X")],
        &Options::resolving("self-name:reject,path-scope:exact"),
    )
    .map(|_| ())
    .unwrap_err()
    .to_string();
    assert!(
        got.contains("its first step 'Sat' names no SpaceSystem in /Sat")
            && got.contains("(undefined 86): name it by its path, /Sat/X"),
        "{got}"
    );
    // Only the SpaceSystem the path is written in counts itself where
    // only it is searched: from Sub, Sat/X stays unresolved under exact.
    let text = own_named(true, "Sat/X");
    let flags = "self-name:includes-self,path-scope:exact";
    assert!(unresolved(&outcome(&text, flags)), "{flags}");
    let flags = "self-name:includes-self,path-scope:upward";
    assert_eq!(outcome(&text, flags), "found", "{flags}");
}

// --- BaseTypeTests ------------------------------------------------------

/// A 16-bit unsigned parameter type, U16.
const U16: &str = concat!(
    r#"<IntegerParameterType name="U16" signed="false">"#,
    r#"<IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>"#
);

#[test]
fn everything_is_inherited() {
    let m = compile(&typed(
        &(U16.to_string()
            + r#"<IntegerParameterType name="T" baseType="U16"/>"#),
        "T",
    ));
    let vt = field_vt(&m, 0);
    assert_eq!(
        (vt.kind.as_str(), vt.enc.bits(), vt.signed()),
        ("int", 16, false)
    );
}

#[test]
fn lists_are_prefixed() {
    // Table 4-2: the type's labels come before its base type's.
    let text = typed(
        r#"<EnumeratedParameterType name="E"><IntegerDataEncoding/>
           <EnumerationList><Enumeration value="1" label="A"/>
           </EnumerationList></EnumeratedParameterType>
           <EnumeratedParameterType name="T" baseType="E">
           <EnumerationList><Enumeration value="2" label="B"/>
           </EnumerationList></EnumeratedParameterType>"#,
        "T",
    );
    let m = compile(&text);
    let labels: Vec<_> =
        field_vt(&m, 0).labels.iter().map(|l| &l.label).collect();
    assert_eq!(labels, ["B", "A"]);
    let m = compile_with(
        &[&text],
        &Options::resolving("base-type-merge:replace-or-merge"),
    );
    let labels: Vec<_> =
        field_vt(&m, 0).labels.iter().map(|l| &l.label).collect();
    assert_eq!(labels, ["B"]);
}

#[test]
fn chains_and_other_documents() {
    let types = space(
        "dt",
        &format!("<ParameterTypeSet>{U16}</ParameterTypeSet>"),
        "",
    );
    let app = typed(
        r#"<IntegerParameterType name="M" baseType="/dt/U16"/>
           <IntegerParameterType name="T" baseType="M"/>"#,
        "T",
    );
    let m = compile_all(&[&types, &app]);
    let vt = field_vt(&m, 0);
    assert_eq!((vt.enc.bits(), vt.signed()), (16, false));
}

#[test]
fn base_types_rejected() {
    for (msg, types) in [
        (
            "is another kind of type, FloatParameterType",
            concat!(
                r#"<FloatParameterType name="F"/>"#,
                r#"<IntegerParameterType name="T" baseType="F"/>"#
            ),
        ),
        (
            "unresolved base type reference 'Nope'",
            r#"<IntegerParameterType name="T" baseType="Nope"/>"#,
        ),
    ] {
        assert_invalid(&typed(types, "T"), msg);
    }
}

#[test]
fn base_type_loop() {
    assert_loop(
        &typed(
            r#"<IntegerParameterType name="T" baseType="T2"/>
               <IntegerParameterType name="T2" baseType="T"/>"#,
            "T",
        ),
        "its baseType chain is a loop",
    );
}

// --- CommandContainerTests ----------------------------------------------

/// Builds a MetaCommand derived from another, with argument assignments.
///
/// # Arguments
///
/// * `name`    - The MetaCommand's name.
/// * `base`    - The name of the MetaCommand it extends.
/// * `assigns` - Its assignments, as space-separated `argument=value`
///               pairs.
/// * `entries` - The XML of its container's entries.
///
/// # Returns
///
/// The MetaCommand's XML.
fn derived(name: &str, base: &str, assigns: &str, entries: &str) -> String {
    let asg: String = assigns
        .split_whitespace()
        .map(|p| {
            let (a, v) = p.split_once('=').expect("argument=value");
            format!(r#"<ArgumentAssignment argumentName="{a}" "#)
                + &format!(r#"argumentValue="{v}"/>"#)
        })
        .collect();
    command_with(name, "", entries, base, true).replacen(
        "/>",
        &format!(
            "><ArgumentAssignmentList>{asg}</ArgumentAssignmentList>\
             </BaseMetaCommand>"
        ),
        1,
    )
}

/// Gives the values a node fixes, by name, sorted.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - The node.
///
/// # Returns
///
/// Each fixed value's name and value, sorted by name.
fn fixed(m: &Mission, n: &Node) -> Vec<(String, Lit)> {
    let mut out = fixed_values(m, n);
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Makes a name and an int literal, as `fixed` gives them.
fn lit(name: &str, v: i64) -> (String, Lit) {
    (name.to_string(), Lit::Int(v.into()))
}

#[test]
fn a_command_may_share_a_containers_name() {
    // As the Yamcs quickstart's CCSDSPacket does: Go extends the
    // meta-command Pkt, not the container Pkt.
    let go = command_with("Go", "", "", "Pkt", true).replacen(
        "/>",
        concat!(
            "><ArgumentAssignmentList>",
            r#"<ArgumentAssignment argumentName="Op" argumentValue="7"/>"#,
            "</ArgumentAssignmentList></BaseMetaCommand>"
        ),
        1,
    );
    let pkt = command(
        "Pkt",
        r#"<Argument name="Op" argumentTypeRef="U8"/>"#,
        r#"<ArgumentRefEntry argumentRef="Op"/>"#,
    );
    let text = mission(
        r#"
            <ParameterTypeSet>
              <IntegerParameterType name="P8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="H" parameterTypeRef="P8"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="Pkt"><EntryList>
              <ParameterRefEntry parameterRef="H"/>
            </EntryList></SequenceContainer></ContainerSet>"#,
        &format!("{U8_ARG}<MetaCommandSet>{pkt}{go}</MetaCommandSet>"),
    );
    let m = compile(&text);
    let find = |name: &str| {
        *m.nodes
            .iter()
            .find(|n| {
                let n = n.get(&m.recs);
                n.kind == "tc" && n.name == name
            })
            .unwrap_or_else(|| panic!("no command {name}"))
    };
    let go = find("Go");
    assert!(go.get(&m.recs).base.expect("a base").same(&find("Pkt")));
    assert_eq!(texts(&m, &go.all_criteria(&m.recs)), ["Op = 7"]);
}

#[test]
fn a_derived_commands_assignment_replaces_its_bases() {
    // Mid assigns Op 3; Again, derived from it, assigns Op 4, which
    // replaces Mid's (Green Book Table 4-20); Same keeps it.  Late is
    // placed by Again's own container, which also assigns it.
    let cmd = command(
        "Cmd",
        concat!(
            r#"<Argument name="Op" argumentTypeRef="U8"/>"#,
            r#"<Argument name="Late" argumentTypeRef="U8"/>"#
        ),
        r#"<ArgumentRefEntry argumentRef="Op"/>"#,
    );
    let text = mission(
        "",
        &format!(
            "{U8_ARG}<MetaCommandSet>{cmd}{}{}{}</MetaCommandSet>",
            derived("Mid", "Cmd", "Op=3", ""),
            derived(
                "Again",
                "Mid",
                "Op=4 Late=9",
                r#"<ArgumentRefEntry argumentRef="Late"/>"#
            ),
            derived("Same", "Mid", "Op=3", ""),
        ),
    );
    let m = compile(&text);
    let handle = |name: &str| {
        *m.nodes
            .iter()
            .find(|n| n.get(&m.recs).name == name)
            .unwrap_or_else(|| panic!("no node {name}"))
    };
    let again = handle("Again");
    assert_eq!(
        texts(&m, &again.all_criteria(&m.recs)),
        ["Op = 4", "Late = 9"]
    );
    let again = again.get(&m.recs);
    assert_eq!(fixed(&m, again), [lit("Late", 9), lit("Op", 4)]);
    assert!(again.fields.is_empty());
    // Mid's own assignment holds for Mid and Same, not Again.
    let mid = node(&m, "Mid");
    assert!(texts(&m, &mid.criteria).is_empty());
    assert_eq!(texts(&m, &mid.own_criteria), ["Op = 3"]);
    assert_eq!(texts(&m, &handle("Same").all_criteria(&m.recs)), ["Op = 3"]);
    assert_eq!(fixed(&m, node(&m, "Same")), [lit("Op", 3)]);
    // A command that includes Again's container checks the same.
    let wrap =
        command("Wrap", "", r#"<ContainerRefEntry containerRef="AgainC"/>"#);
    let m = compile(
        &text.replace("</MetaCommandSet>", &(wrap + "</MetaCommandSet>")),
    );
    let wrap = node(&m, "Wrap");
    let required: Vec<_> = walk(&wrap.items, true, &m.recs)
        .into_iter()
        .filter_map(|it| match it {
            Item::Require(r) => Some(r.text),
            _ => None,
        })
        .collect();
    assert_eq!(required, ["Op = 4", "Late = 9"]);
    assert_eq!(fixed(&m, wrap), [lit("Late", 9), lit("Op", 4)]);
}
