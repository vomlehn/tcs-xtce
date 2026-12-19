//! Decodes and re-encodes the demo mission's packet vectors with the
//! interpreter, which must describe each packet and give its bytes as the
//! generated codecs do (`tests/mission/vectors.expected`), for each packet
//! whose constructs it runs so far.

mod common;

use std::collections::HashMap;
use std::fs::File;
use std::path::PathBuf;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::interp::{self, Decoded, Plan, Workspace};
use tcsxtce_parse::dynxtce::{AlarmLevel, Mission};
use tcsxtce_parse::packet::write_alarm_name;

/// Gives a file of the demo mission.
///
/// # Arguments
///
/// * `name` - Its name.
///
/// # Returns
///
/// Its path.
fn mission_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/mission")
        .join(name)
}

/// Writes bytes as hexadecimal.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// Two lower-case digits for each byte.
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Gives the line the generated codecs' tool prints for a packet, without
/// its alarms and derived values.
///
/// # Arguments
///
/// * `d`    - What decoding gave.
/// * `plan` - The mission's plan.
/// * `ws`   - The workspace it decoded into.
///
/// # Returns
///
/// `packet | re-encoded`, with `error:<kind>` in place of either.
fn line(
    d: interp::CodecResult<Decoded>,
    plan: &Plan,
    ws: &mut Workspace,
) -> String {
    let d = match d {
        Ok(d) => d,
        Err(e) => return format!("error:{} | -", e.kind()),
    };
    let text = interp::describe_packet(&d, ws);
    let mut out = Buffer::with_capacity(4096);
    let again = match interp::encode(&d.node, plan, ws, &mut out) {
        Ok(b) => hex(b),
        Err(e) => format!("error:{}", e.kind()),
    };
    format!("{text} | {again}")
}

/// Describes the alarms and derived values of the packet last unpacked,
/// as `examples/packet_tool.rs` does: the codec names alarms, validity
/// and derived values by XTCE names, which `names` and `idents` turn into
/// the generated code's.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `names`   - Each alarm's pattern of XTCE names, and the generated
///               code's.
/// * `idents`  - Each field's and output's XTCE name, and the generated
///               code's identifier.
/// * `scratch` - What unpacking gave.
/// * `mon`     - The alarm monitor kept across the vectors.
/// * `t`       - The packet's time.
///
/// # Returns
///
/// ` | alarms: ...`, then ` | monitor: ...` when the monitor's levels
/// differ, then ` | validity: ...`, then ` | derived: ...`, each left out
/// when there are none.
fn alarm_text(
    m: &Mission,
    names: &HashMap<String, String>,
    idents: &HashMap<String, String>,
    scratch: &tcsxtce_parse::dynxtce::Scratch,
    mon: &mut tcsxtce_parse::dynxtce::Monitor,
    t: f64,
) -> String {
    let levels =
        |out: &mut String, n: &str, ix: &[u32], l: Option<AlarmLevel>| {
            if !out.is_empty() {
                out.push_str(", ");
            }
            let n = names.get(n).map_or(n, String::as_str);
            write_alarm_name(out, n, ix).unwrap();
            match l {
                Some(l) => out.push_str(&format!("={l}")),
                None => out.push_str("=none"),
            }
        };
    let (mut a, mut mo, mut d) = (String::new(), String::new(), String::new());
    m.alarms(scratch, |n, ix, l| levels(&mut a, n, ix, l))
        .unwrap();
    m.monitor_alarms(scratch, mon, t, |n, ix, l| levels(&mut mo, n, ix, l))
        .unwrap();
    let mut v = String::new();
    m.validity(scratch, |n, x| {
        if !v.is_empty() {
            v.push_str(", ");
        }
        let n = &idents[n];
        v.push_str(&format!("{n}={}", tcsxtce_parse::packet::validity_name(x)));
    })
    .unwrap();
    m.derived(scratch, |n, v| {
        if !d.is_empty() {
            d.push_str(", ");
        }
        d.push_str(&idents[n]);
        d.push('=');
        match v {
            Some(v) => tcsxtce_parse::packet::describe_f64(v, &mut d).unwrap(),
            None => d.push_str("none"),
        }
    })
    .unwrap();
    let mut s = String::new();
    if !a.is_empty() {
        s += &format!(" | alarms: {a}");
        if a != mo {
            s += &format!(" | monitor: {mo}");
        }
    }
    if !v.is_empty() {
        s += &format!(" | validity: {v}");
    }
    if !d.is_empty() {
        s += &format!(" | derived: {d}");
    }
    s
}

#[test]
fn vectors_decode_and_encode_as_the_generated_codecs_do() {
    let mut m =
        Mission::read_from([File::open(mission_file("demo.xtce")).unwrap()])
            .unwrap();
    common::set_algorithms(&mut m);
    let model = m.model();
    let plan = m.plan();
    let names: HashMap<String, String> = model
        .nodes
        .iter()
        .flat_map(|n| n.get(&model.recs).alarms.iter())
        .map(|a| (a.xtce.clone(), a.pattern.clone()))
        .collect();
    // The codec names outputs and fields by XTCE names, the generated
    // code by its identifiers.
    let mut idents = HashMap::new();
    for n in &model.nodes {
        let n = n.get(&model.recs);
        for a in &n.algorithms {
            idents.insert(a.output_name().to_string(), a.name.clone());
        }
        for (ident, l, _) in &n.validity {
            idents.insert(l.get(&model.recs).name.clone(), ident.clone());
        }
    }
    let mut ws = Workspace::new(plan);
    let root = |key: &str| {
        model
            .roots
            .iter()
            .find(|r| r.get(&model.recs).key == key)
            .unwrap_or_else(|| panic!("no tree {key}"))
            .clone()
    };
    let tm = root("/Demo/CCSDSPacket");
    let tc = root("/Demo/CCSDSCommand");
    let hk = model
        .nodes
        .iter()
        .find(|n| n.get(&model.recs).key == "/Demo/Housekeeping")
        .unwrap()
        .clone();
    let vectors = std::fs::read_to_string(mission_file("vectors.txt")).unwrap();
    let expected =
        std::fs::read_to_string(mission_file("vectors.expected")).unwrap();
    let (mut matched, mut skipped, mut wrong) = (0, 0, Vec::new());
    let top = m.top();
    let handles = [
        m.container(top, "/Demo/CCSDSPacket").unwrap(),
        m.meta_command(top, "/Demo/CCSDSCommand").unwrap(),
        m.container(top, "/Demo/Housekeeping").unwrap(),
    ];
    let mut scratch = m.scratch();
    let mut mon = m.monitor();
    let mut index = 0u32;
    for (v, want) in vectors.lines().zip(expected.lines()) {
        let v = v.split('#').next().unwrap_or("");
        let mut words = v.split_whitespace();
        let (Some(kind), Some(h)) = (words.next(), words.next()) else {
            continue;
        };
        let data: Vec<u8> = (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
            .collect();
        // The alarms, through the interface for programs, each packet at
        // the time of its index.
        let t = f64::from(index);
        index += 1;
        let node = match kind {
            "tm" => handles[0],
            "tc" => handles[1],
            _ => handles[2],
        };
        let extra = match m.unpack(node, &data, &mut scratch) {
            Ok(_) => alarm_text(&m, &names, &idents, &scratch, &mut mon, t),
            Err(_) => String::new(),
        };
        let got = match kind {
            "tm" => interp::classify(&tm, &data, plan, &mut ws),
            "tc" => interp::classify(&tc, &data, plan, &mut ws),
            _ => match plan.unsupported(&hk) {
                Some(w) => Err(w),
                None => Ok(interp::decode(&hk, &data, plan, &mut ws)),
            },
        };
        let got = match got {
            Ok(g) => g,
            Err(w) => {
                skipped += 1;
                if std::env::var_os("VECTORS_WHY").is_some() {
                    eprintln!("skipped: {}", plan.name(w));
                }
                continue;
            }
        };
        let got = line(got, plan, &mut ws) + &extra;
        if got == want {
            matched += 1;
        } else {
            wrong.push(format!("{v}\n  want {want}\n  got  {got}"));
        }
    }
    eprintln!("vectors: {matched} match, {skipped} use what isn't run yet");
    assert!(
        wrong.is_empty(),
        "{} differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(matched > 0, "no vector was run");
}

#[test]
fn every_vector_packs_again_from_a_store() {
    let mut m =
        Mission::read_from([File::open(mission_file("demo.xtce")).unwrap()])
            .unwrap();
    common::set_algorithms(&mut m);
    let top = m.top();
    let roots = [
        m.container(top, "/Demo/CCSDSPacket").unwrap(),
        m.meta_command(top, "/Demo/CCSDSCommand").unwrap(),
        m.container(top, "/Demo/Housekeeping").unwrap(),
    ];
    let vectors = std::fs::read_to_string(mission_file("vectors.txt")).unwrap();
    let expected =
        std::fs::read_to_string(mission_file("vectors.expected")).unwrap();
    let mut scratch = m.scratch();
    let mut out = Buffer::with_capacity(70_000);
    let (mut ok, mut wrong) = (0, Vec::new());
    for (v, want) in vectors.lines().zip(expected.lines()) {
        let v = v.split('#').next().unwrap_or("");
        let mut words = v.split_whitespace();
        let (Some(kind), Some(h)) = (words.next(), words.next()) else {
            continue;
        };
        let data: Vec<u8> = (0..h.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
            .collect();
        let root = match kind {
            "tm" => roots[0],
            "tc" => roots[1],
            _ => roots[2],
        };
        let again = want.split(" | ").nth(1).unwrap_or("");
        let got = match m.unpack(root, &data, &mut scratch) {
            Ok(g) => g,
            Err(_) if want.starts_with("error:") => {
                ok += 1;
                continue;
            }
            Err(e) => {
                wrong.push(format!("{v}: {e}"));
                continue;
            }
        };
        // A store of its own, so that nothing an earlier packet set is
        // packed.
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let packed = m.pack(got, &store, &mut out).map(hex);
        match packed {
            Ok(p) if p == again => ok += 1,
            Err(_) if again.starts_with("error:") => ok += 1,
            other => wrong.push(format!("{v}: {other:?}, want {again}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(ok > 290, "only {ok}");
}
