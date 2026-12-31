//! Checks how the parser compiles enumeration labels in criteria, the
//! order it tries children in, encoding rules, calibrators, error
//! detection, time types, the demo mission's container features and
//! messages. Ported from the EnumLabelTests, ChildOrderTests,
//! EncodingRuleTests, CalibratorTests, ErrorDetectionTests, TimeTests,
//! ContainerFeatureTests and MessageTests of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use std::sync::Arc;

use tcsxtce_parse::compile::types::value_range;
use tcsxtce_parse::model::{
    walk, CalCase, Calibrator, Count, Encoding, Error, Expr, Int, IntEnc, Item,
    Lit, Mission, Order, Spec, Term, VType,
};
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_default_rejects, assert_invalid, assert_refused_as,
    assert_reject_only, assert_rejected, command, command_with, compile,
    compile_with, decoded, field_vt, invalid, last_vt, mission, node,
    param_refs, resolved, runtime, try_compile_with, typed, unsupported,
    Options, NS, U8_ARG,
};

/// Writes a literal as the Python writes the value it holds.
///
/// # Arguments
///
/// * `l` - The literal.
///
/// # Returns
///
/// Its text.
fn lit(l: &Lit) -> String {
    match l {
        Lit::Int(i) => i.to_string(),
        Lit::Float(x) => format!("{x:?}"),
        other => format!("{other:?}"),
    }
}

/// Compiles a type in [`typed`] and gives it.
///
/// # Arguments
///
/// * `ptype` - The type's XML.
///
/// # Returns
///
/// X's type.
fn typed_vt(ptype: &str) -> Arc<VType> {
    field_vt(&compile(&typed(ptype, "T")), 0).clone()
}

/// Compiles a type in [`typed`] under a `--resolve-open` value, and gives
/// it.
///
/// # Arguments
///
/// * `ptype`   - The type's XML.
/// * `resolve` - The `--resolve-open` value.
///
/// # Returns
///
/// X's type.
fn typed_vt_resolving(ptype: &str, resolve: &'static str) -> Arc<VType> {
    let text = typed(ptype, "T");
    let m = compile_with(&[&text], &Options::resolving(resolve));
    field_vt(&m, 0).clone()
}

// --- EnumLabelTests -----------------------------------------------------

/// Builds a mission whose enumeration M has ON for raw 1 to 5 and OFF for
/// raw 0 and 9, and whose container P holds M, then X with an
/// IncludeCondition on M.
///
/// # Arguments
///
/// * `entry` - The IncludeCondition's Comparison attributes.
/// * `alarm` - The XML of M's type's alarm.
///
/// # Returns
///
/// The mission.
fn labelled(entry: &str, alarm: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <EnumeratedParameterType name="E">
            <IntegerDataEncoding sizeInBits="8"/>
            <EnumerationList>
              <Enumeration value="0" label="OFF"/>
              <Enumeration value="1" maxValue="5" label="ON"/>
              <Enumeration value="9" label="OFF"/>
            </EnumerationList>
            {alarm}
          </EnumeratedParameterType>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
          </IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="M" parameterTypeRef="E"/>
          <Parameter name="X" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="M"/>
          <ParameterRefEntry parameterRef="X"><IncludeCondition>
            <Comparison parameterRef="M" {entry}/>
          </IncludeCondition></ParameterRefEntry>
        </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Describes a term as nested operators and values.
///
/// # Arguments
///
/// * `t` - The term.
/// * `m` - The mission.
///
/// # Returns
///
/// `op value` for a criterion, `AllOf[...]` or `AnyOf[...]` for the
/// others.
fn spans(t: &Term, m: &Mission) -> String {
    let inner = |kind: &str, terms: &[Term]| {
        let parts: Vec<String> = terms.iter().map(|x| spans(x, m)).collect();
        format!("{kind}[{}]", parts.join(", "))
    };
    match t {
        Term::Criterion(c) => {
            let c = c.get(&m.recs);
            format!("{} {}", c.op, c.value.as_ref().map_or("None".into(), lit))
        }
        Term::AllOf(a) => inner("AllOf", &a.get(&m.recs).terms),
        Term::AnyOf(a) => inner("AnyOf", &a.get(&m.recs).terms),
        Term::Custom(_) => "Custom".into(),
    }
}

/// Compiles the IncludeCondition of [`labelled`] and describes it.
///
/// # Arguments
///
/// * `entry` - The Comparison's attributes.
///
/// # Returns
///
/// Its one term, as [`spans`] describes it.
fn label_term(entry: &str) -> String {
    let m = compile(&labelled(entry, ""));
    let p = m.nodes[0].get(&m.recs);
    let cond = p
        .items
        .iter()
        .find_map(|it| match it {
            Item::Cond(c) => Some(c),
            _ => None,
        })
        .expect("a Cond");
    assert_eq!(cond.criteria.len(), 1);
    spans(&cond.criteria[0], &m)
}

#[test]
fn a_comparison_with_a_label_holds_for_all_its_values() {
    assert_eq!(label_term(r#"value="ON""#), "AnyOf[AllOf[>= 1, <= 5]]");
    assert_eq!(label_term(r#"value="OFF""#), "AnyOf[== 0, == 9]");
    assert_eq!(
        label_term(r#"comparisonOperator="!=" value="ON""#),
        "AllOf[AnyOf[< 1, > 5]]"
    );
    let got =
        unsupported(&labelled(r#"comparisonOperator="&lt;" value="ON""#, ""));
    assert!(
        got.contains(
            "< with label 'ON' of /Sat/M, which stands for more than one \
             raw value"
        ),
        "{got}"
    );
}

#[test]
fn an_alarm_on_a_label_covers_all_its_values() {
    let alarm = r#"<DefaultAlarm><EnumerationAlarmList><EnumerationAlarm
        alarmLevel="warning" enumerationLabel="OFF"/>
        </EnumerationAlarmList></DefaultAlarm>"#;
    let m = compile(&labelled(r#"value="ON""#, alarm));
    let vt = field_vt(&m, 0).clone();
    let def = vt.alarm.as_ref().unwrap().default.as_ref().unwrap();
    assert_eq!(def.labels, vec![(0, 0, 2), (9, 9, 2)]);
}

// --- ChildOrderTests ----------------------------------------------------

/// Builds a container that holds X, or other entries, extending a base
/// with `Id == 5` if given.
///
/// # Arguments
///
/// * `name`    - Its name.
/// * `base`    - The container it extends; nothing for none.
/// * `entries` - The XML of its entries.
///
/// # Returns
///
/// The container's XML.
fn child(name: &str, base: &str, entries: &str) -> String {
    let bc = if base.is_empty() {
        String::new()
    } else {
        format!(
            r#"<BaseContainer containerRef="{base}"><RestrictionCriteria>
            <Comparison parameterRef="Id" value="5"/>
            </RestrictionCriteria></BaseContainer>"#
        )
    };
    format!(
        r#"<SequenceContainer name="{name}"><EntryList>{entries}</EntryList>
        {bc}</SequenceContainer>"#
    )
}

/// Lists the names of a node's children.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The node's name.
///
/// # Returns
///
/// Its children's names, in the order decoding tries them.
fn children(m: &Mission, name: &str) -> Vec<String> {
    let n = m
        .recs
        .nodes
        .iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("no node {name}"));
    n.children
        .iter()
        .map(|c| c.get(&m.recs).name.clone())
        .collect()
}

#[test]
fn containers_are_tried_in_document_order() {
    // GB, first, is compiled with its base B, before A.
    let x = r#"<ParameterRefEntry parameterRef="X"/>"#;
    let text = mission(
        &format!(
            r#"
            <ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/>
              </IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="Id" parameterTypeRef="U8"/>
              <Parameter name="X" parameterTypeRef="U8"/>
            </ParameterSet>
            <ContainerSet>{}{}{}{}</ContainerSet>"#,
            child("GB", "B", ""),
            child("Root", "", r#"<ParameterRefEntry parameterRef="Id"/>"#),
            child("A", "Root", x),
            child("B", "Root", x),
        ),
        "",
    );
    assert_eq!(children(&compile(&text), "Root"), ["A", "B"]);
}

#[test]
fn commands_are_tried_in_document_order() {
    let text = mission(
        "",
        &format!(
            "{U8_ARG}<MetaCommandSet>{}{}{}{}</MetaCommandSet>",
            command_with("Low", "", "", "Mid", true),
            command(
                "Cmd",
                r#"<Argument name="Op" argumentTypeRef="U8"/>"#,
                r#"<ArgumentRefEntry argumentRef="Op"/>"#
            ),
            command_with("First", "", "", "Cmd", true),
            command_with("Mid", "", "", "Cmd", true),
        ),
    );
    assert_eq!(children(&compile(&text), "Cmd"), ["First", "Mid"]);
}

// --- EncodingRuleTests --------------------------------------------------

/// Builds an integer type T with an IntegerDataEncoding.
///
/// # Arguments
///
/// * `attrs` - The encoding's attributes.
/// * `typ`   - The type's attributes after its name.
///
/// # Returns
///
/// The type's XML.
fn int_type(attrs: &str, typ: &str) -> String {
    format!(
        r#"<IntegerParameterType name="T"{typ}><IntegerDataEncoding {attrs}/>
        </IntegerParameterType>"#
    )
}

/// Compiles an unsigned integer type T and gives its encoding.
///
/// # Arguments
///
/// * `attrs` - The IntegerDataEncoding's attributes.
///
/// # Returns
///
/// The encoding.
fn int_enc(attrs: &str) -> IntEnc {
    match &typed_vt(&int_type(attrs, r#" signed="false""#)).enc {
        Encoding::Int(e) => e.clone(),
        e => panic!("not an integer encoding: {e:?}"),
    }
}

#[test]
fn orders() {
    let e = int_enc(r#"sizeInBits="32" byteOrder="2,3,0,1""#);
    assert_eq!((e.order, e.lsb), (Order::List(vec![2, 3, 0, 1]), false));
    // Lists that amount to big or little endian are those.
    assert_eq!(
        int_enc(r#"sizeInBits="16" byteOrder="1,0""#).order,
        Order::Be
    );
    assert_eq!(
        int_enc(r#"sizeInBits="16" byteOrder="0,1""#).order,
        Order::Le
    );
    let e = int_enc(
        r#"sizeInBits="8" bitOrder="leastSignificantBitFirst"
        byteOrder="leastSignificantByteFirst""#,
    );
    assert_eq!((e.order, e.lsb, e.bits), (Order::Le, true, 8));
    let e = int_enc(r#"sizeInBits="12""#);
    assert_eq!((e.order, e.lsb, e.bits), (Order::Be, false, 12));
    // XTCE doesn't say how other orders lay out more than a byte that
    // isn't whole bytes (undefined 3): each is refused by default, naming
    // the issue that reads it.
    for (attrs, reject) in [
        (
            r#"sizeInBits="12" byteOrder="leastSignificantByteFirst""#,
            "partial-byte-order:reject",
        ),
        (
            r#"sizeInBits="9" bitOrder="leastSignificantBitFirst""#,
            "partial-bit-order:reject",
        ),
        (
            r#"sizeInBits="13" bitOrder="leastSignificantBitFirst"
            byteOrder="leastSignificantByteFirst""#,
            "partial-bit-order:reject",
        ),
    ] {
        let got = unsupported(&typed(&int_type(attrs, ""), "T"));
        assert!(got.contains("(undefined 3)"), "{attrs}: {got}");
        assert!(got.contains(&format!("{reject} rejects it")), "{got}");
    }
    for attrs in [
        r#"sizeInBits="32" byteOrder="0,1,2""#,
        r#"sizeInBits="16" byteOrder="0,0""#,
        r#"sizeInBits="12" byteOrder="0,1""#,
    ] {
        let got = invalid(&typed(&int_type(attrs, ""), "T"));
        assert!(got.contains("does not give each of the"), "{attrs}: {got}");
    }
    // The schema's ByteOrderArbitraryType: decimal places alone, separated
    // by commas alone, without the sign, space, `_` or leading zero
    // Python's int() takes. 1_0 would be place 10 of 12 bytes. The check
    // against the schema refuses each, first.
    let twelve = "0,1,2,3,4,5,6,7,8,9,1_0,11";
    for (bits, order) in [
        (16, "1, 0"),
        (16, "+1,0"),
        (16, "01,0"),
        (16, "1,0 "),
        (96, twelve),
    ] {
        let attrs = format!(r#"sizeInBits="{bits}" byteOrder="{order}""#);
        let got = invalid(&typed(&int_type(&attrs, ""), "T"));
        assert!(
            got.contains(&format!(
                "attribute byteOrder of <IntegerDataEncoding> is \"{order}\", \
                 which isn't mostSignificantByteFirst"
            )),
            "{attrs}: {got}"
        );
    }
}

#[test]
fn bcd() {
    let u = r#" signed="false""#;
    let r = "bcd-size:nibbles";
    let vt = typed_vt_resolving(
        &int_type(r#"sizeInBits="16" encoding="packedBCD""#, u),
        r,
    );
    assert!(matches!(&vt.enc, Encoding::Int(e) if e.bcd()));
    assert!(!vt.signed());
    // Four digits, so 0 to 9999, and not what 16 bits hold.
    assert_eq!(value_range(&vt), (Int::from(0), Int::from(9999)));
    let vt = typed_vt_resolving(
        &int_type(r#"sizeInBits="16" encoding="BCD""#, u),
        r,
    );
    assert_eq!(value_range(&vt), (Int::from(0), Int::from(99)));
    for (size, kind, why) in [
        ("12", "BCD", "bcd-size:tcsxtce-0 rejects it"),
        ("10", "packedBCD", "aren't whole 4-bit groups"),
        ("12", "packedBCD", "bcd-size:tcsxtce-0 rejects it"),
    ] {
        let attrs = format!(r#"sizeInBits="{size}" encoding="{kind}""#);
        let got = unsupported(&typed(&int_type(&attrs, ""), "T"));
        assert!(got.contains(why), "{kind}: {got}");
    }
}

#[test]
fn float_formats() {
    /// Builds a float type T.
    ///
    /// # Arguments
    ///
    /// * `kind` - Its encoding's format.
    /// * `size` - Its size in bits.
    ///
    /// # Returns
    ///
    /// The type's XML.
    fn float(kind: &str, size: i64) -> String {
        format!(
            r#"<FloatParameterType name="T"><FloatDataEncoding
            encoding="{kind}" sizeInBits="{size}"/></FloatParameterType>"#
        )
    }
    for (kind, size) in [
        ("IEEE754", 16),
        ("IEEE754", 128),
        ("IEEE754_1985", 80),
        ("MILSTD_1750A", 48),
        ("DEC", 64),
        ("IBM", 64),
        ("TI", 40),
    ] {
        let vt = typed_vt(&float(kind, size));
        assert_eq!(vt.enc.bits(), size, "{kind}");
    }
    // Sizes the schema gives only other formats (contradictory 6) take
    // float-size:any-listed-size.
    for (kind, size) in [
        ("IEEE754_1985", 16),
        ("IEEE754", 80),
        ("IBM", 128),
        ("TI", 16),
    ] {
        let doc = typed(&float(kind, size), "T");
        assert_rejected(&doc, "float-size:reject");
        assert_eq!(
            resolved(&doc, "float-size:any-listed-size"),
            Ok(()),
            "{kind}"
        );
    }
    // Pairs no document lays out are refused whatever the option.
    for (kind, size) in [
        ("TI", 64),
        ("MILSTD_1750A", 16),
        ("DEC", 48),
        ("IEEE754", 40),
    ] {
        let doc = typed(&float(kind, size), "T");
        let got = resolved(&doc, "float-size:any-listed-size").unwrap_err();
        assert!(
            got.contains(&format!("{kind} has no {size}-bit format"))
                && got.contains("(contradictory 6)"),
            "{got}"
        );
        assert_reject_only(&got, "float-format-size");
    }
}

/// Builds a fixed-size string type T.
///
/// # Arguments
///
/// * `cs`   - The encoding attributes: the character set, and any byte
///            order.
/// * `size` - The size in bits.
/// * `term` - The termination character in hex; nothing for none.
///
/// # Returns
///
/// The type's XML.
fn string_type(cs: &str, size: &str, term: &str) -> String {
    let term = if term.is_empty() {
        String::new()
    } else {
        format!("<TerminationChar>{term}</TerminationChar>")
    };
    format!(
        r#"<StringParameterType name="T"><StringDataEncoding
        {cs}><SizeInBits><Fixed><FixedValue>{size}</FixedValue>
        </Fixed>{term}</SizeInBits></StringDataEncoding>
        </StringParameterType>"#
    )
}

/// Compiles a string type in [`typed`] and gives its encoding's
/// terminator and character set.
///
/// # Arguments
///
/// * `ptype` - The type's XML.
///
/// # Returns
///
/// The terminator and the character set.
fn string_enc(ptype: &str) -> (Option<Vec<u8>>, String) {
    match &typed_vt(ptype).enc {
        Encoding::String(s) => (s.terminator.clone(), s.charset.clone()),
        e => panic!("not a string encoding: {e:?}"),
    }
}

#[test]
fn charsets() {
    // A zero terminator is a zero code unit.
    assert_eq!(
        string_enc(&string_type(r#"encoding="UTF-16""#, "64", "00")).0,
        Some(vec![0, 0])
    );
    assert_eq!(
        string_enc(&string_type(r#"encoding="UTF-8""#, "64", "0D0A")).0,
        Some(b"\r\n".to_vec())
    );
    // Still with a byte order mark, as XTCE's UTF-16 has; little endian
    // after it.
    let le = r#"encoding="UTF-16" byteOrder="leastSignificantByteFirst""#;
    assert_eq!(string_enc(&string_type(le, "64", "0000")).1, "UTF-16/LE");
    let got =
        invalid(&typed(&string_type(r#"encoding="UTF-32""#, "48", ""), "T"));
    assert!(got.contains("not whole UTF-32 code units"), "{got}");
    let got = invalid(&typed(
        &string_type(r#"encoding="UTF-16""#, "64", "0A"),
        "T",
    ));
    assert!(got.contains("is not 1 to 8 UTF-16 code units"), "{got}");
}

/// Builds a fixed-size string type with a leading size tag.
///
/// # Arguments
///
/// * `size` - The string's size in bits.
/// * `tag`  - The size tag's size in bits.
///
/// # Returns
///
/// The type's XML.
fn tagged_type(size: &str, tag: &str) -> String {
    format!(
        r#"<StringParameterType name="T"><StringDataEncoding><SizeInBits>
        <Fixed><FixedValue>{size}</FixedValue></Fixed>
        <LeadingSize sizeInBitsOfSizeTag="{tag}"/></SizeInBits>
        </StringDataEncoding></StringParameterType>"#
    )
}

#[test]
fn size_tags_of_any_size_that_fits() {
    for tag in ["33", "64", "72"] {
        match &typed_vt(&tagged_type("128", tag)).enc {
            Encoding::String(s) => {
                assert_eq!(s.size_tag_bits, Some(tag.parse().unwrap()));
            }
            e => panic!("not a string encoding: {e:?}"),
        }
    }
    // The tag is inside the string's size (undefined 12).
    let got = invalid(&typed(&tagged_type("64", "72"), "T"));
    assert!(got.contains("doesn't fit in the string's 64 bits"), "{got}");
}

#[test]
fn boolean_strings_must_fit_the_charset() {
    let text = r#"<BooleanParameterType name="T" oneStringValue="€"
        zeroStringValue="no"><StringDataEncoding encoding="US-ASCII">
        <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
        </SizeInBits></StringDataEncoding></BooleanParameterType>"#;
    let got = invalid(&typed(text, "T"));
    assert!(got.contains("'€' is not US-ASCII"), "{got}");
}

// --- CalibratorTests ----------------------------------------------------

/// Builds a mission with a calibrated parameter X.
///
/// # Arguments
///
/// * `cal`    - The XML inside X's IntegerDataEncoding: its calibrator.
/// * `before` - The names of 8-bit unsigned parameters to put before X.
///
/// # Returns
///
/// The XTCE document.
fn calibrated_by(cal: &str, before: &[&str]) -> String {
    let params: String = before
        .iter()
        .map(|n| format!(r#"<Parameter name="{n}" parameterTypeRef="U8"/>"#))
        .collect();
    let entries = param_refs(before.iter().copied());
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <FloatParameterType name="T" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8">{cal}</IntegerDataEncoding>
          </FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>{params}<Parameter name="X" parameterTypeRef="T"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>{entries}
          <ParameterRefEntry parameterRef="X"/></EntryList>
        </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Builds a default MathOperationCalibrator.
///
/// # Arguments
///
/// * `items` - The operation in reverse Polish: "x" for this parameter,
///             "@" and a name for that parameter, a number for a value,
///             anything else for an operator.
///
/// # Returns
///
/// The calibrator's XML.
fn rpn(items: &[&str]) -> String {
    let mut out = String::from("<DefaultCalibrator><MathOperationCalibrator>");
    for it in items {
        let first = it.chars().next().unwrap_or(' ');
        if *it == "x" {
            out.push_str("<ThisParameterOperand/>");
        } else if let Some(name) = it.strip_prefix('@') {
            out.push_str(&format!(
                r#"<ParameterInstanceRefOperand parameterRef="{name}"/>"#
            ));
        } else if first.is_ascii_digit() || first == '-' && it.len() > 1 {
            out.push_str(&format!("<ValueOperand>{it}</ValueOperand>"));
        } else {
            let op = it.replace('&', "&amp;");
            out.push_str(&format!("<Operator>{op}</Operator>"));
        }
    }
    out + "</MathOperationCalibrator></DefaultCalibrator>"
}

/// Compiles a mission and gives the calibrator of its first node's last
/// field.
///
/// # Arguments
///
/// * `text` - The XTCE document.
///
/// # Returns
///
/// The mission and the calibrator.
fn cal(text: &str) -> (Mission, Calibrator) {
    let m = compile(text);
    let c = last_vt(&m).calibrator.clone().expect("a calibrator");
    (m, c)
}

/// Gives the name of the value an expression's value operand refers to.
///
/// # Arguments
///
/// * `e` - The operand.
/// * `m` - The mission.
///
/// # Returns
///
/// The value's name.
fn operand_name(e: &Expr, m: &Mission) -> String {
    let Expr::Value(r) = e else {
        panic!("not a value operand: {e:?}");
    };
    let local = r.get(&m.recs).local.expect("a bound reference");
    local.get(&m.recs).name.clone()
}

/// Splits an operation of an expression into its operator and operands.
///
/// # Arguments
///
/// * `e` - The expression.
///
/// # Returns
///
/// The operator and the operands.
fn op(e: &Expr) -> (&str, &[Expr]) {
    match e {
        Expr::Op(o, args) => (o, args),
        _ => panic!("not an operation: {e:?}"),
    }
}

#[test]
fn math_operation_is_a_tree() {
    let items = ["x", "2", "*", "@A", "+", "dup", "*", "1", "swap", "-"];
    let (m, c) = cal(&calibrated_by(&rpn(&items), &["A"]));
    let Calibrator::Math(math) = &c else {
        panic!("not a MathOp: {c:?}");
    };
    let (o, args) = op(&math.expr);
    assert_eq!(o, "-");
    assert!(matches!(args[0], Expr::Const(x) if x == 1.0));
    let (o, sq) = op(&args[1]);
    assert_eq!(o, "*");
    let (_, a) = op(&sq[0]);
    let (_, b) = op(&sq[1]);
    // dup copies it.
    assert_eq!(format!("{:?}", a[0]), format!("{:?}", b[0]));
    let (o, ab) = op(&a[0]);
    assert_eq!(o, "*");
    assert!(matches!(ab, [Expr::Raw, Expr::Const(x)] if *x == 2.0));
    // Bound to A.
    assert_eq!(operand_name(&a[1], &m), "A");
    assert!(!c.invertible());
}

#[test]
fn math_operation_double_overflow() {
    // A ValueOperand too large for a double is refused by default and
    // read as an infinity of its sign under double-overflow:infinity
    // (undefined 99); INF, -INF and a large finite number are read under
    // both.
    for (text, want, overflows) in [
        ("1E400", f64::INFINITY, true),
        ("-1E400", f64::NEG_INFINITY, true),
        ("1.8E308", f64::INFINITY, true),
        ("1.7E308", 1.7E308, false),
        ("INF", f64::INFINITY, false),
        ("-INF", f64::NEG_INFINITY, false),
    ] {
        let doc = calibrated_by(&rpn(&["x", "1", "*"]), &[]).replace(
            "<ValueOperand>1</ValueOperand>",
            &format!("<ValueOperand>{text}</ValueOperand>"),
        );
        // ThisParameterOperand is the raw value (ambiguous 5), and the
        // calibrator's inverse is rounded (undefined 14).
        let raw = "calibrator-this:raw,calibrated-rounding:half-up";
        let mut flags = vec![
            "calibrator-this:raw,calibrated-rounding:half-up,\
             double-overflow:infinity",
        ];
        match try_compile_with(&[&doc], &Options::current(raw)) {
            Err(Error::Unsupported(m)) if overflows => {
                let m: String = m.render(Spelling::CommandLine);
                assert!(
                    m.contains("ValueOperand: number")
                        && m.contains("(undefined 99)")
                        && m.contains("double-overflow:reject"),
                    "{text}: {m}"
                );
            }
            Ok(_) if !overflows => {
                flags.push(
                    "calibrator-this:raw,calibrated-rounding:half-up,\
                     double-overflow:reject",
                );
            }
            got => panic!("{text}: {got:?}"),
        }
        for f in flags {
            let m = compile_with(&[&doc], &Options::current(f));
            let Some(Calibrator::Math(math)) = &last_vt(&m).calibrator else {
                panic!("{text}: not a MathOp");
            };
            let (_, args) = op(&math.expr);
            assert!(
                matches!(args, [Expr::Raw, Expr::Const(x)] if *x == want),
                "{text} {f}: {args:?}"
            );
        }
    }
}

#[test]
fn math_operation_rejected() {
    for (items, why) in [
        (&["x", "+"][..], "has too few operands"),
        (&["x", "two", "*"][..], "'two' is not a number"),
        (&["x", "@A", "+"][..], "unresolved parameter reference 'A'"),
    ] {
        let mut text = calibrated_by(&rpn(items), &[]);
        if items.contains(&"two") {
            text = text.replace(
                "<Operator>two</Operator>",
                "<ValueOperand>two</ValueOperand>",
            );
        }
        let got = invalid(&text);
        assert!(got.contains(why), "{items:?}: {got}");
    }
    // Values left over are read as stack-result says (undefined 131).
    let text = calibrated_by(&rpn(&["x", "2"]), &[]);
    let got = unsupported(&text);
    assert!(got.contains("leaves 2 values on its stack"), "{got}");
    assert!(got.contains("stack-result:reject"), "{got}");
}

#[test]
fn context_calibrators_pick_by_earlier_values() {
    let poly = |c: i64| {
        format!(
            r#"<PolynomialCalibrator><Term coefficient="{c}" exponent="1"/>
            </PolynomialCalibrator>"#
        )
    };
    let text = calibrated_by(
        &format!(
            r#"<DefaultCalibrator>{}</DefaultCalibrator>
            <ContextCalibratorList><ContextCalibrator><ContextMatch>
            <Comparison parameterRef="M" value="1"/></ContextMatch>
            <Calibrator>{}</Calibrator></ContextCalibrator>
            </ContextCalibratorList>"#,
            poly(1),
            poly(2)
        ),
        &["M"],
    );
    let (m, c) = cal(&text);
    let Calibrator::Context(ctx) = &c else {
        panic!("not a ContextCal: {c:?}");
    };
    let [CalCase::Bound(terms, case)] = &ctx.cases[..] else {
        panic!("not one bound case: {:?}", ctx.cases);
    };
    assert_eq!(terms[0].locals(&m.recs)[0].get(&m.recs).name, "M");
    let terms_of = |c: &Calibrator| match c {
        Calibrator::Poly(p) => p.terms.clone(),
        _ => panic!("not a Polynomial: {c:?}"),
    };
    assert_eq!(terms_of(case), vec![(2.0, 1)]);
    assert_eq!(
        terms_of(ctx.default.as_ref().expect("a default")),
        vec![(1.0, 1)]
    );
    let got = unsupported(
        &text.replace(r#"<ParameterRefEntry parameterRef="M"/>"#, ""),
    );
    // Without M in the packet, the Green Book reads M's last recorded
    // value, which tcs-xtce doesn't keep yet (undefined 168).
    assert!(
        got.contains(
            "a context calibrator's ContextMatch tests parameter M \
             (/Sat/M), which is not decoded before it in this packet"
        ),
        "{got}"
    );
    assert!(got.contains("not yet supported"), "{got}");
    assert!(got.contains("the document is valid"), "{got}");
    assert!(got.contains("(undefined 168;"), "{got}");
}

#[test]
fn the_first_context_calibrator_to_match_is_used() {
    // The schema: "The first in the list to match takes precedence" (XTCE 1.3
    // schema, line 4060). M is 1, so both contexts match, and the first, x2,
    // calibrates raw 5.
    let poly = |c: i64| {
        format!(
            r#"<PolynomialCalibrator><Term coefficient="{c}" exponent="1"/>
            </PolynomialCalibrator>"#
        )
    };
    let context = |op: &str, c: i64| {
        format!(
            r#"<ContextCalibrator><ContextMatch><Comparison
            parameterRef="M" value="0" comparisonOperator="{op}"/>
            </ContextMatch><Calibrator>{}</Calibrator></ContextCalibrator>"#,
            poly(c)
        )
    };
    let text = calibrated_by(
        &format!(
            "<DefaultCalibrator>{}</DefaultCalibrator>\
             <ContextCalibratorList>{}{}</ContextCalibratorList>",
            poly(1),
            context("&gt;", 2),
            context("!=", 3)
        ),
        &["M"],
    );
    let m = runtime(&text, "");
    assert_eq!(decoded(&m, &[1, 5]), Ok("Float(10.0)".into()));
    assert_eq!(decoded(&m, &[0, 5]), Ok("Float(5.0)".into()));
}

#[test]
fn spline_orders() {
    /// Builds a default SplineCalibrator.
    ///
    /// # Arguments
    ///
    /// * `points` - Its points' XML.
    /// * `order`  - Its order attribute; nothing for none.
    ///
    /// # Returns
    ///
    /// The calibrator's XML.
    fn spline(points: &str, order: &str) -> String {
        format!(
            "<DefaultCalibrator><SplineCalibrator {order}>{points}\
             </SplineCalibrator></DefaultCalibrator>"
        )
    }
    /// Compiles a spline and gives it.
    ///
    /// # Arguments
    ///
    /// * `points` - Its points' XML.
    /// * `order`  - Its order attribute; nothing for none.
    ///
    /// # Returns
    ///
    /// Its order, its segments' orders and whether it is invertible.
    fn orders(points: &str, order: &str) -> (i64, Vec<i64>, bool) {
        let (_, c) = cal(&calibrated_by(&spline(points, order), &[]));
        match &c {
            Calibrator::Spline(s) => {
                (s.order, s.orders.clone(), c.invertible())
            }
            _ => panic!("not a Spline: {c:?}"),
        }
    }
    let pts: String = (0..4)
        .map(|r| format!(r#"<SplinePoint raw="{r}" calibrated="{}"/>"#, r * r))
        .collect();
    let (_, o, inv) = orders(&pts, r#"order="2""#);
    assert_eq!(o, [2, 2, 2, 2]);
    assert!(!inv);
    let (order, o, _) = orders(&pts, r#"order="0""#);
    assert_eq!((order, o), (0, vec![]));
    let mixed = pts.replace(
        r#"raw="1" calibrated="1""#,
        r#"raw="1" calibrated="1" order="0""#,
    );
    assert_eq!(orders(&mixed, "").1, [1, 0, 1, 1]);
    let two = pts + r#"<SplinePoint raw="1" calibrated="5"/>"#;
    // Two points at one raw value are undefined 118, which the tcs-xtce 0
    // reading, sort, refuses as unsupported, naming step.
    let got = unsupported(&calibrated_by(&spline(&two, ""), &[]));
    assert!(got.contains("two SplinePoints at raw value 1"), "{got}");
    assert!(got.contains("spline-point-order:step"), "{got}");
}

#[test]
fn bound_calibrators_in_aggregates() {
    let text = mission(
        &format!(
            r#"
            <ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <FloatParameterType name="T"><IntegerDataEncoding
                sizeInBits="8">{}</IntegerDataEncoding>
              </FloatParameterType>
              <AggregateParameterType name="Agg"><MemberList>
                <Member name="M" typeRef="T"/></MemberList>
              </AggregateParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="X" parameterTypeRef="Agg"/></ParameterSet>
            <ContainerSet><SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="A"/>
              <ParameterRefEntry parameterRef="X"/></EntryList>
            </SequenceContainer></ContainerSet>"#,
            rpn(&["x", "@A", "+"])
        ),
        "",
    );
    let m = compile(&text);
    let x = field_vt(&m, 1).clone();
    let Encoding::Aggregate(agg) = &x.enc else {
        panic!("not an aggregate: {:?}", x.enc);
    };
    let c = agg.members[0]
        .vtype
        .calibrator
        .as_ref()
        .expect("a calibrator");
    let Calibrator::Math(math) = c else {
        panic!("not a MathOp: {c:?}");
    };
    assert_eq!(operand_name(&op(&math.expr).1[1], &m), "A");
}

// --- ErrorDetectionTests ------------------------------------------------

/// Builds telemetry with a checked container: a container P of A (8 bits)
/// and K, with ErrorDetectCorrect items.
///
/// # Arguments
///
/// * `edc`     - The XML inside ErrorDetectCorrect.
/// * `entries` - The XML of P's entries; nothing for A then K.
/// * `ctype`   - The type of K.
///
/// # Returns
///
/// The XTCE document.
fn checked_mission(edc: &str, entries: &str, ctype: &str) -> String {
    let entries = if entries.is_empty() {
        r#"<ParameterRefEntry parameterRef="A"/>
        <ParameterRefEntry parameterRef="K"/>"#
    } else {
        entries
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="S8">
            <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
          </IntegerParameterType>
          <IntegerParameterType name="U16" signed="false">
            <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
          <IntegerParameterType name="U32" signed="false">
            <IntegerDataEncoding sizeInBits="32"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="K" parameterTypeRef="{ctype}"/></ParameterSet>
        <ContainerSet><SequenceContainer name="P">
          <BinaryEncoding><ErrorDetectCorrect>{edc}</ErrorDetectCorrect>
          </BinaryEncoding>
          <EntryList>{entries}</EntryList>
        </SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn checks() {
    let m = compile(&checked_mission(
        r#"<CRC width="8" parameterRef="K" reflectData="true">
        <Polynomial>07</Polynomial><FinalXOR>55</FinalXOR></CRC>"#,
        "",
        "U8",
    ));
    let n = m.nodes[0].get(&m.recs);
    let [c] = &n.checks[..] else {
        panic!("not one check: {:?}", n.checks);
    };
    let c = c.get(&m.recs);
    assert!(
        matches!(
            c.spec,
            Spec::Crc(8, 0x07, 0, 0x55, true, false, false, None)
        ),
        "{:?}",
        c.spec
    );
    let k = c.local.get(&m.recs);
    assert_eq!((k.name.as_str(), c.skip, c.from_end), ("K", 0, false));
    let names: Vec<&str> = n.fields.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["a"]);
    assert!(k.computed());

    let m = compile_with(
        &[&checked_mission(
            r#"<Checksum name="fletcher16" parameterRef="K" reference="end"
            bitsFromReference="16"/>"#,
            "",
            "U16",
        )],
        &Options::current("checksum-fletcher:a-first"),
    );
    let n = m.nodes[0].get(&m.recs);
    let [c] = &n.checks[..] else {
        panic!("not one check: {:?}", n.checks);
    };
    let c = c.get(&m.recs);
    assert!(
        matches!(&c.spec, Spec::Named(s, Some(16)) if s == "fletcher_a_first"),
        "{:?}",
        c.spec
    );
    assert_eq!((c.skip, c.from_end), (16, true));

    let m = compile(&checked_mission(r#"<XOR parameterRef="K"/>"#, "", "U8"));
    let n = m.nodes[0].get(&m.recs);
    let specs: Vec<String> = n
        .checks
        .iter()
        .map(|c| format!("{:?}", c.get(&m.recs).spec))
        .collect();
    assert_eq!(specs, ["Xor(8)"]);

    // A check naming no field for its value is refused by default, and
    // left out, with a warning, under check-location:ignore, which
    // tcsxtce-0 gives (undefined 104).
    let text = checked_mission(
        r#"<XOR parameterRef="K"/><Parity type="Even"/>"#,
        "",
        "U8",
    );
    assert_default_rejects(&text, "check-location");
    let m = compile(&text);
    let n = m.nodes[0].get(&m.recs);
    let specs: Vec<String> = n
        .checks
        .iter()
        .map(|c| format!("{:?}", c.get(&m.recs).spec))
        .collect();
    assert_eq!(specs, ["Xor(8)"]);
    assert!(
        m.warnings
            .iter()
            .any(|w| w.contains("a Parity with no parameterRef")),
        "{:?}",
        m.warnings
    );
}

#[test]
fn a_checked_container_may_have_derived_ones() {
    // P holds A and K, the XOR of A; D and E derive from it, and each
    // checks it again, as P does.
    let text = checked_mission(r#"<XOR parameterRef="K"/>"#, "", "U8").replace(
        "</SequenceContainer></ContainerSet>",
        r#"</SequenceContainer>
            <SequenceContainer name="D"><EntryList/>
            <BaseContainer containerRef="P"><RestrictionCriteria>
            <Comparison parameterRef="A" value="1"/></RestrictionCriteria>
            </BaseContainer></SequenceContainer>
            <SequenceContainer name="E"><EntryList/>
            <BaseContainer containerRef="P"><RestrictionCriteria>
            <Comparison parameterRef="A" value="2"/></RestrictionCriteria>
            </BaseContainer></SequenceContainer></ContainerSet>"#,
    );
    let m = compile(&text);
    for name in ["P", "D", "E"] {
        let specs: Vec<String> = node(&m, name)
            .checks
            .iter()
            .map(|c| format!("{:?}", c.get(&m.recs).spec))
            .collect();
        assert_eq!(specs, ["Xor(8)"], "{name}");
    }
}

#[test]
fn error_detection_rejected() {
    let a = r#"<ParameterRefEntry parameterRef="A"/>"#;
    let xor = r#"<XOR parameterRef="K"/>"#;
    let cases = [
        (
            checked_mission(xor, "", "S8"),
            "checksum field K isn't an uncalibrated unsigned",
        ),
        (
            checked_mission(xor, a, "U8"),
            "the XOR value /Sat/K is not in container /Sat/P",
        ),
        (
            checked_mission(
                r#"<XOR parameterRef="K"/><Parity type="Odd"
                parameterRef="K"/>"#,
                "",
                "U8",
            ),
            "already a packet length or checksum field",
        ),
        (
            checked_mission(
                r#"<CRC width="65" parameterRef="K">
                <Polynomial>07</Polynomial></CRC>"#,
                "",
                "U8",
            ),
            "a 65-bit CRC",
        ),
        // A field in segments: its value would have to be written into
        // each segment's bits after the bits it covers are known.
        (
            checked_mission(
                xor,
                r#"<ParameterSegmentRefEntry parameterRef="K" sizeInBits="4"/>
                <ParameterRefEntry parameterRef="A"/>
                <ParameterSegmentRefEntry parameterRef="K" sizeInBits="4"/>"#,
                "U8",
            ),
            "checksum field K is split into ParameterSegmentRefEntry segments",
        ),
    ];
    for (text, why) in cases {
        let wrong = why.contains("is not in container")
            || why.contains("already a packet length");
        assert_refused_as(&text, why, wrong);
    }
}

#[test]
fn a_check_larger_than_its_field_is_refused_on_request() {
    // Nothing says how a larger value fills its field (undefined 26):
    // check-size:reject refuses it, low-bits cuts it to its low bits.
    for (edc, what, field, ctype) in [
        (
            r#"<CRC width="16" parameterRef="K">
            <Polynomial>1021</Polynomial></CRC>"#,
            "the 16-bit value of its CRC",
            8,
            "U8",
        ),
        (
            r#"<Checksum name="fletcher16" parameterRef="K"/>"#,
            "the 16-bit value of its Checksum",
            8,
            "U8",
        ),
        (
            r#"<Checksum name="adler32" parameterRef="K"/>"#,
            "the 32-bit value of its Checksum",
            16,
            "U16",
        ),
    ] {
        let text = checked_mission(edc, "", ctype);
        let got = resolved(&text, "check-size:reject").unwrap_err();
        let want = format!("{what} is larger than its {field}-bit field K");
        assert!(got.contains(&want), "{got}");
        assert_eq!(resolved(&text, "check-size:low-bits"), Ok(()));
        // tcs-xtce 0 refused a larger value, and so its pins do, naming
        // the reading that takes it.
        // checksum-fletcher's default would refuse fletcher16 first.
        for pin in [
            "checksum-fletcher:a-first",
            "check-size:tcsxtce-0,checksum-fletcher:a-first",
            "all:tcsxtce-0",
        ] {
            let got = try_compile_with(&[&text], &Options::current(pin))
                .unwrap_err()
                .render(Spelling::CommandLine);
            assert!(got.contains(&want), "{pin}: {got}");
            let by = if !pin.contains("tcsxtce-0") {
                "reject"
            } else {
                "tcsxtce-0"
            };
            let by = format!("check-size:{by} rejects it");
            assert!(got.contains(&by), "{pin}: {got}");
            assert!(got.contains("other resolution, low-bits"), "{got}");
        }
    }
}

#[test]
fn deprecated_in_a_data_encoding() {
    // A parity, whose bits XTCE's documents number differently
    // (contradictory 14), and a CRC, checksum or XOR, for which XTCE gives
    // no place or coverage (undefined 63): each refused, naming its issue.
    for (edc, why, tag) in [
        (
            r#"<Parity type="Odd"/>"#,
            "contradictory 14",
            "encoding-parity",
        ),
        (
            r#"<CRC width="8"><Polynomial>07</Polynomial></CRC>"#,
            "undefined 63",
            "encoding-check",
        ),
        (
            r#"<Checksum name="fletcher16"/>"#,
            "undefined 63",
            "encoding-check",
        ),
        (r#"<XOR/>"#, "undefined 63", "encoding-check"),
    ] {
        let text = typed(
            &format!(
                r#"<IntegerParameterType name="T"><IntegerDataEncoding>
                <ErrorDetectCorrect>{edc}</ErrorDetectCorrect>
                </IntegerDataEncoding></IntegerParameterType>"#
            ),
            "T",
        );
        let got = unsupported(&text);
        assert!(
            got.contains("ErrorDetectCorrect in a data encoding"),
            "{got}"
        );
        assert!(got.contains(why), "{edc}: {got}");
        assert!(got.contains("container's BinaryEncoding"), "{got}");
        assert_reject_only(&got, tag);
    }
}

// --- TimeTests ----------------------------------------------------------

#[test]
fn units_scale_and_offset() {
    for (units, factor) in [
        ("milliseconds", 1e-3),
        ("days", 86400.0),
        ("years", 31556952.0),
    ] {
        let vt = typed_vt(&format!(
            r#"<RelativeTimeParameterType name="T"><Encoding
            units="{units}" scale="2" offset="3"><IntegerDataEncoding
            sizeInBits="16"/></Encoding></RelativeTimeParameterType>"#
        ));
        let Some(Calibrator::Poly(p)) = &vt.calibrator else {
            panic!("{units}: not a Polynomial: {:?}", vt.calibrator);
        };
        assert_eq!(p.terms, vec![(3.0 * factor, 0), (2.0 * factor, 1)]);
    }
}

#[test]
fn calibrator_inside_the_encoding() {
    let vt = typed_vt(
        r#"<RelativeTimeParameterType name="T"><Encoding
        units="minutes" offset="1"><IntegerDataEncoding
        sizeInBits="8"><DefaultCalibrator><SplineCalibrator><SplinePoint
        raw="0" calibrated="0"/><SplinePoint raw="10" calibrated="1"/>
        </SplineCalibrator></DefaultCalibrator></IntegerDataEncoding>
        </Encoding></RelativeTimeParameterType>"#,
    );
    let Some(Calibrator::Spline(s)) = &vt.calibrator else {
        panic!("not a Spline: {:?}", vt.calibrator);
    };
    assert_eq!(s.points, vec![(0.0, 60.0), (10.0, 120.0)]);
}

#[test]
fn time_text_and_bytes() {
    let vt = typed_vt(
        r#"<AbsoluteTimeParameterType name="T"><Encoding>
        <StringDataEncoding><Variable maxSizeInBits="256">
        <TerminationChar>00</TerminationChar></Variable>
        </StringDataEncoding></Encoding><ReferenceTime>
        <Epoch>J2000</Epoch></ReferenceTime></AbsoluteTimeParameterType>"#,
    );
    assert_eq!(vt.kind, "string");
    assert!(vt.doc.contains("since epoch J2000"), "{}", vt.doc);
    let got = unsupported(&typed(
        r#"<AbsoluteTimeParameterType name="T"><Encoding
        scale="2"><BinaryDataEncoding><SizeInBits>
        <FixedValue>8</FixedValue></SizeInBits>
        </BinaryDataEncoding></Encoding>
        </AbsoluteTimeParameterType>"#,
        "T",
    ));
    assert!(
        got.contains("with units, a scale or an offset")
            && got.contains("(undefined 15 and undefined 19)"),
        "{got}"
    );
    assert_reject_only(&got, "time-text-scale");
}

// --- ContainerFeatureTests ----------------------------------------------

/// Compiles the demo mission, `tests/mission/demo.xtce`, with tcs-xtce
/// 0's readings, `check-field:raw-bits`, which its checksum fields not
/// of whole bytes, Par and SendCheck, need, and `invert-target:levels`,
/// which its inverted Beacon needs, as
/// `tests/mission/demo-resolve-open.txt` gives them.
///
/// # Returns
///
/// The mission.
fn demo() -> Mission {
    let path =
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/mission/demo.xtce");
    let text = std::fs::read_to_string(path).expect("the demo mission");
    let opts = Options {
        resolve: vec!["check-field:raw-bits,invert-target:levels"],
        ..Options::default()
    };
    try_compile_with(&[&text], &opts)
        .unwrap_or_else(|e| panic!("{}: {e}", e.class()))
}

/// Gives the value an item reads or writes, if it has one.
///
/// # Arguments
///
/// * `it` - The item.
/// * `m`  - The mission.
///
/// # Returns
///
/// The value's name, for a Value or Segment.
fn item_name(it: &Item, m: &Mission) -> Option<String> {
    let lc = match it {
        Item::Value(v) => v.local,
        Item::Segment(s) => s.get(&m.recs).local,
        _ => return None,
    };
    Some(lc.get(&m.recs).name.clone())
}

#[test]
fn included_derived_container() {
    let m = demo();
    let items = walk(&node(&m, "Framed").items, true, &m.recs);
    let reqs: Vec<_> = items
        .iter()
        .filter_map(|it| match it {
            Item::Require(r) => Some(r),
            _ => None,
        })
        .collect();
    let [req] = &reqs[..] else {
        panic!("not one Require: {reqs:?}");
    };
    assert_eq!(
        (req.container.as_str(), req.text.as_str()),
        ("/Demo/Section", "/Demo/SectionKind == 2")
    );
    let names: Vec<String> =
        items.iter().filter_map(|it| item_name(it, &m)).collect();
    assert_eq!(names[..3], ["SectionKind", "SectionValue", "SectionExtra"]);
}

#[test]
fn sizes_and_end_locations() {
    let m = demo();
    let items = walk(&node(&m, "Framed").items, true, &m.recs);
    let fills: Vec<_> = items
        .iter()
        .filter_map(|it| match it {
            Item::Fill(f) => Some(f),
            _ => None,
        })
        .collect();
    // Carton: the note varies.
    assert!(matches!(fills[0].size, Count::Int(48)), "{:?}", fills[0]);
    let Count::Dyn(d) = &fills[1].size else {
        panic!("not a size that varies: {:?}", fills[1]);
    };
    let by = d.local.expect("a bound size");
    assert_eq!(by.get(&m.recs).name, "BagBits");
    // TrayLast ends the 32-bit Tray: it starts 24 bits in.
    let last = items
        .iter()
        .rev()
        .find_map(|it| match it {
            Item::Seek(s) => Some(s),
            _ => None,
        })
        .expect("a Seek");
    assert!(matches!(last.offset, Count::Int(24)), "{last:?}");
}

#[test]
fn next_container() {
    // The test defaults are tcs-xtce 0's, whose next-container reading,
    // direct-only, keeps Follower out of its base's dispatch.
    let m = demo();
    let i = m
        .nodes
        .iter()
        .position(|n| n.get(&m.recs).name == "Follower")
        .expect("Follower");
    let follower = m.nodes[i];
    let f = follower.get(&m.recs);
    assert_eq!(f.next_container.as_deref(), Some("Framed"));
    let base = f.base.expect("a base");
    assert!(!base.get(&m.recs).children.contains(&follower));
}

#[test]
fn command_features() {
    let m = demo();
    let arm = node(&m, "Arm");
    let level = arm
        .fields
        .iter()
        .map(|f| f.1.get(&m.recs))
        .find(|l| l.name == "Level")
        .expect("Level");
    assert!(level.optional);
    let fixed: Vec<i64> = walk(&arm.items, true, &m.recs)
        .iter()
        .filter_map(|it| match it {
            Item::Fixed(f) => Some(f.bits),
            _ => None,
        })
        .collect();
    // 72 bits are a byte and 64 bits, twice.
    assert_eq!(fixed, [8, 64, 8, 64]);
}

#[test]
fn command_restriction_criteria() {
    let text = mission(
        r#"
            <ParameterTypeSet><IntegerParameterType name="P8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="Mode" parameterTypeRef="P8"/>
            </ParameterSet>"#,
        r#"
            <ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
            </ArgumentTypeSet>
            <MetaCommandSet>
              <MetaCommand name="Base" abstract="true">
                <CommandContainer name="BaseC"><EntryList>
                  <ParameterRefEntry parameterRef="Mode"/></EntryList>
                </CommandContainer>
              </MetaCommand>
              <MetaCommand name="Go">
                <BaseMetaCommand metaCommandRef="Base"/>
                <CommandContainer name="GoC"><EntryList/>
                  <BaseContainer containerRef="BaseC"><RestrictionCriteria>
                    <Comparison parameterRef="Mode" value="3"/>
                  </RestrictionCriteria></BaseContainer>
                </CommandContainer>
              </MetaCommand>
            </MetaCommandSet>"#,
    );
    let m = compile(&text);
    let go = node(&m, "Go");
    let [Term::Criterion(c)] = &go.criteria[..] else {
        panic!("not one criterion: {:?}", go.criteria);
    };
    let c = c.get(&m.recs);
    assert_eq!(c.local.get(&m.recs).name, "Mode");
    assert_eq!(c.value, Some(Lit::Int(Int::from(3))));
    assert_eq!(go.fixed.0.len(), 1);
    assert_eq!(go.fixed.get(&c.local), Some(&Lit::Int(Int::from(3))));
}

// --- MessageTests -------------------------------------------------------

/// Builds root container R with U8 K, and message M picking a container
/// when K is 4.
///
/// # Arguments
///
/// * `container` - The container M refers to.
///
/// # Returns
///
/// The XTCE document.
fn message_mission(container: &str) -> String {
    mission(
        &format!(
            r#"
            <ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="K" parameterTypeRef="U8"/>
            </ParameterSet>
            <ContainerSet><SequenceContainer name="R"><EntryList>
              <ParameterRefEntry parameterRef="K"/></EntryList>
            </SequenceContainer></ContainerSet>
            <MessageSet><Message name="M"><MatchCriteria>
              <Comparison parameterRef="K" value="4"/></MatchCriteria>
              <ContainerRef containerRef="{container}"/></Message>
            </MessageSet>"#
        ),
        "",
    )
}

#[test]
fn message() {
    let m = compile(&message_mission("R"));
    let [r, msg] = m.nodes[..] else {
        panic!("not two nodes: {:?}", m.nodes);
    };
    let g = msg.get(&m.recs);
    assert_eq!(g.key, "/Sat/M");
    assert_eq!(g.base, Some(r));
    let k = r.get(&m.recs).fields[0].1;
    assert_eq!(g.fixed.0.len(), 1);
    assert_eq!(g.fixed.get(&k), Some(&Lit::Int(Int::from(4))));
    assert!(g.fields.is_empty());
    let kinds: Vec<Vec<_>> = m
        .kinds
        .iter()
        .map(|k| k.get(&m.recs).members.clone())
        .collect();
    assert_eq!(kinds, [vec![r, msg]]);
}

#[test]
fn message_unknown_container() {
    assert_invalid(&message_mission("Q"), "unresolved container reference 'Q'");
}

/// A mission with a message M on container C, derived from B, whose
/// entries are given.
///
/// # Arguments
///
/// * `base` - B's entries and its BaseContainer's criteria, as C's
///            BaseContainer element's contents.
/// * `b`    - B's EntryList contents.
///
/// # Returns
///
/// The XTCE document.
fn derived_message(base: &str, b: &str) -> String {
    mission(
        &format!(
            r#"
            <ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="H" parameterTypeRef="U8"/>
              <Parameter name="K" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet>
              <SequenceContainer name="B"><EntryList>{b}</EntryList>
              </SequenceContainer>
              <SequenceContainer name="C"><EntryList>
                <ParameterRefEntry parameterRef="K"/></EntryList>
                <BaseContainer containerRef="B">{base}</BaseContainer>
              </SequenceContainer></ContainerSet>
            <MessageSet><Message name="M"><MatchCriteria>
              <Comparison parameterRef="K" value="4"/></MatchCriteria>
              <ContainerRef containerRef="C"/></Message>
            </MessageSet>"#
        ),
        "",
    )
}

#[test]
fn message_container_reads_a_derived_container_as_asked() {
    // The schema puts a derived container's base's entries in a message,
    // the Element Description leaves them out (contradictory 60).
    let header = r#"<ParameterRefEntry parameterRef="H"/>"#;
    let text = derived_message("", header);
    let got = resolved(&text, "message-container:reject").unwrap_err();
    assert!(
        got.contains("its container /Sat/C has a BaseContainer"),
        "{got}"
    );
    assert!(got.contains("(contradictory 60)"), "{got}");
    assert!(got.contains("its other resolution, with-base"), "{got}");
    assert_default_rejects(&text, "message-container");
    // A base that lays out nothing and has no criteria reads the same.
    resolved(&derived_message("", ""), "message-container:reject").unwrap();
    let crit = r#"<RestrictionCriteria><Comparison parameterRef="K"
        value="4"/></RestrictionCriteria>"#;
    let got = resolved(&derived_message(crit, ""), "message-container:reject");
    assert!(got.is_err(), "{got:?}");
    let message = |flags: &'static str| {
        let m = compile_with(&[&text], &Options::resolving(flags));
        let msg = *m
            .nodes
            .iter()
            .find(|n| n.get(&m.recs).key == "/Sat/M")
            .unwrap();
        let n = msg.get(&m.recs);
        let names: Vec<String> = walk(&msg.all_items(&m.recs), true, &m.recs)
            .iter()
            .filter_map(|i| match i {
                Item::Value(v) => Some(v.local.get(&m.recs).name.clone()),
                _ => None,
            })
            .collect();
        (
            n.base.map(|b| b.get(&m.recs).key.clone()),
            names,
            n.criteria.len(),
        )
    };
    // with-base: a container derived from C, with H from B.
    assert_eq!(
        message("message-container:with-base"),
        (Some("/Sat/C".to_string()), vec!["H".into(), "K".into()], 1)
    );
    assert_eq!(
        message("all:tcsxtce-0"),
        message("message-container:with-base")
    );
}

#[test]
fn crc_direction_and_reflect_data_combine_as_crc_direction_says() {
    // Nothing says how they combine (undefined 51).
    let reflects = |attrs: &str, rule: &'static str| {
        let text = checked_mission(
            &format!(
                r#"<CRC width="8" parameterRef="K"{attrs}>
                <Polynomial>07</Polynomial></CRC>"#
            ),
            "",
            "U8",
        );
        let m = compile_with(&[&text], &Options::resolving(rule));
        let n = m.nodes[0].get(&m.recs);
        match n.checks[0].get(&m.recs).spec {
            Spec::Crc(_, _, _, _, reflect, _, _, _) => reflect,
            ref s => panic!("not a CRC: {s:?}"),
        }
    };
    let both = r#" reflectData="true" direction="leastSignificantBitFirst""#;
    let msb = r#" reflectData="true" direction="mostSignificantBitFirst""#;
    let data = r#" reflectData="true""#;
    for (attrs, cancel, same, over) in [
        (both, false, true, true),
        (msb, true, true, false),
        (data, true, true, true),
        (r#" direction="leastSignificantBitFirst""#, true, true, true),
        ("", false, false, false),
    ] {
        assert_eq!(reflects(attrs, "crc-direction:cancel"), cancel, "{attrs}");
        assert_eq!(
            reflects(attrs, "crc-direction:reflect-once"),
            same,
            "{attrs}"
        );
        assert_eq!(
            reflects(attrs, "crc-direction:direction-wins"),
            over,
            "{attrs}"
        );
    }
}

#[test]
fn direction_wins_counts_only_a_direction_written() {
    // Undefined 51: under direction-wins only a direction written in the
    // document decides; the schema's default, mostSignificantBitFirst,
    // doesn't, so reflectData alone still reflects the data. reject takes
    // such a CRC, as every reading reflects it.
    let text = checked_mission(
        r#"<CRC width="8" parameterRef="K" reflectData="true">
        <Polynomial>07</Polynomial></CRC>"#,
        "",
        "U8",
    );
    for rule in ["crc-direction:direction-wins", "crc-direction:reject"] {
        let m = compile_with(&[&text], &Options::resolving(rule));
        let n = m.nodes[0].get(&m.recs);
        match n.checks[0].get(&m.recs).spec {
            Spec::Crc(_, _, _, _, reflect, _, _, _) => {
                assert!(reflect, "{rule}")
            }
            ref s => panic!("not a CRC: {s:?}"),
        }
    }
}

#[test]
fn a_check_smaller_than_its_field_is_refused_on_request() {
    // Nothing says how a smaller value fills its field (undefined 26).
    let text = checked_mission(
        r#"<CRC width="8" parameterRef="K">
        <Polynomial>07</Polynomial></CRC>"#,
        "",
        "U16",
    );
    compile(&text);
    let opts = Options::resolving("check-size:reject");
    let got = try_compile_with(&[&text], &opts)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(
        got.contains("the 8-bit value of its CRC is smaller than its 16-bit"),
        "{got}"
    );
    assert_default_rejects(&text, "check-size");
    let same = checked_mission(
        r#"<CRC width="8" parameterRef="K">
        <Polynomial>07</Polynomial></CRC>"#,
        "",
        "U8",
    );
    compile_with(&[&same], &opts);
}

#[test]
fn a_reference_names_an_alias_on_request() {
    // XTCE 1.3 reserves ':' for alias namespaces; the Element Description
    // says no reference names an alias (contradictory 70).
    let text = mission(
        r#"
        <ParameterTypeSet><IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="Temp" parameterTypeRef="U8">
            <AliasSet><Alias nameSpace="ops:v2" alias="T1"/></AliasSet>
          </Parameter>
          <Parameter name="Other" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="ops:v2:T1"/>
        </EntryList></SequenceContainer></ContainerSet>"#,
        "",
    );
    let got = invalid(&text);
    assert!(got.contains("alias-refs:namespace"), "{got}");
    let opts = Options::resolving("alias-refs:namespace");
    let m = compile_with(&[&text], &opts);
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.fields.len(), 1);
    assert_eq!(n.fields[0].1.get(&m.recs).name, "Temp");
    // Two parameters with one alias are ambiguous.
    let twice = text.replace(
        r#"<Parameter name="Other" parameterTypeRef="U8"/>"#,
        r#"<Parameter name="Other" parameterTypeRef="U8"><AliasSet>
           <Alias nameSpace="ops:v2" alias="T1"/></AliasSet></Parameter>"#,
    );
    let got = try_compile_with(&[&twice], &opts)
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(got.contains("name one of them"), "{got}");
}

#[test]
fn an_alias_in_an_enclosing_space_system_follows_name_scope() {
    // An unqualified namespace:alias reference is a name, so where it is
    // looked for is contradictory 29 too: refused under reject, which
    // refuses one found only in an enclosing SpaceSystem, found under
    // upward and not found under local.
    let text = format!(
        r#"<SpaceSystem xmlns="{NS}" name="Sat">
          <TelemetryMetaData><ParameterTypeSet>
            <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          </ParameterTypeSet><ParameterSet>
            <Parameter name="Temp" parameterTypeRef="U8">
              <AliasSet><Alias nameSpace="ops" alias="T1"/></AliasSet>
            </Parameter>
          </ParameterSet></TelemetryMetaData>
          <SpaceSystem name="Sub"><TelemetryMetaData><ContainerSet>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="ops:T1"/>
            </EntryList></SequenceContainer>
          </ContainerSet></TelemetryMetaData></SpaceSystem>
        </SpaceSystem>"#
    );
    let read = |scope: &'static str| {
        let opts = Options {
            resolve: vec!["alias-refs:namespace", scope],
            ..Options::default()
        };
        try_compile_with(&[&text], &opts)
    };
    let got = read("name-scope:reject")
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(
        got.contains(
            "parameter reference 'ops:T1' in /Sat/Sub: it names /Sat/Temp \
             in an enclosing SpaceSystem"
        ),
        "{got}"
    );
    assert!(got.contains("contradictory 29"), "{got}");
    assert!(got.contains("name-scope:reject rejects it"), "{got}");
    let m = read("name-scope:upward").unwrap();
    let n = node(&m, "P");
    assert_eq!(n.fields[0].1.get(&m.recs).key, "/Sat/Temp");
    let got = read("name-scope:local")
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(
        got.contains("unresolved parameter reference 'ops:T1' in /Sat/Sub"),
        "{got}"
    );
}

/// Compiles a packet of an 8-bit or 16-bit field `A` and a checksum field
/// `K`, checked as `edc`, under `--resolve-open` flags, and gives its
/// check's algorithm.
///
/// # Arguments
///
/// * `edc`   - The ErrorDetectCorrect element.
/// * `a`     - `A`'s type, `U8` or `U16`.
/// * `k`     - `K`'s type.
/// * `flags` - The `--resolve-open` value.
///
/// # Returns
///
/// The algorithm.
///
/// # Errors
///
/// The refusal's message, as the command line spells it, where the
/// document is refused.
fn named_spec(
    edc: &str,
    a: &str,
    k: &str,
    flags: &'static str,
) -> Result<Spec, String> {
    let text = checked_mission(edc, "", k).replace(
        r#"<Parameter name="A" parameterTypeRef="U8"/>"#,
        &format!(r#"<Parameter name="A" parameterTypeRef="{a}"/>"#),
    );
    let m = try_compile_with(&[&text], &Options::resolving(flags))
        .map_err(|e| e.render(Spelling::CommandLine))?;
    let n = m.nodes[0].get(&m.recs);
    let [c] = &n.checks[..] else {
        panic!("not one check: {:?}", n.checks);
    };
    Ok(c.get(&m.recs).spec.clone())
}

/// One named checksum's case: its XTCE name, the `--resolve-open` issue
/// that reads it, and each reading with the name it gives in the model.
type NamedCase = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

#[test]
fn named_checksums_are_read_as_their_readings_say() {
    // Each XTCE name, the issue that reads it, and each reading with the
    // name it gives in the model.
    let both: &[(&str, &str)] = &[
        ("a-first", "fletcher_a_first"),
        ("b-first", "fletcher"),
        ("b-first-little-endian", "fletcher_le"),
    ];
    let cases: [NamedCase; 5] = [
        (
            "sum16",
            "checksum-sum",
            &[("octets", "sum"), ("ones-complement", "sum_ones")],
        ),
        ("sum8", "checksum-sum", &[("octets", "sum")]),
        (
            "unix_sum",
            "checksum-unix-sum",
            &[("bsd", "unix_sum"), ("sysv", "unix_sum_sysv")],
        ),
        ("fletcher16", "checksum-fletcher", both),
        ("fletcher32", "checksum-fletcher", both),
    ];
    for (name, tag, readings) in cases {
        let edc = format!(r#"<Checksum name="{name}" parameterRef="K"/>"#);
        let text = checked_mission(&edc, "", "U16");
        let reject: &'static str = Box::leak(format!("{tag}:reject").into());
        let got = resolved(&text, reject).unwrap_err();
        assert!(got.contains(&format!("{reject} rejects it")), "{got}");
        assert!(got.contains(&format!("named {name}")), "{got}");
        // A field the checksum's size, so that tcs-xtce 0's readings,
        // which assert_rejected tries, take the document.
        let fits = match name {
            "sum8" => "U8",
            "fletcher32" => "U32",
            _ => "U16",
        };
        assert_rejected(&checked_mission(&edc, "", fits), reject);
        for (reading, want) in readings.iter() {
            let flags: &'static str = Box::leak(
                format!("{tag}:{reading},check-size:low-bits").into(),
            );
            let spec = named_spec(&edc, "U16", "U16", flags).unwrap();
            assert!(
                matches!(&spec, Spec::Named(n, _) if n == want),
                "{name} {reading}: {spec:?}"
            );
        }
    }
    // Where nothing defines the checksum, every reading refuses it.
    for (name, flags) in [
        ("fletcher4", "checksum-fletcher:a-first"),
        ("fletcher8", "checksum-fletcher:b-first"),
        ("luhn", "check-size:low-bits"),
        ("verhoeff", "check-size:low-bits"),
        ("damm", "check-size:low-bits"),
    ] {
        let edc = format!(r#"<Checksum name="{name}" parameterRef="K"/>"#);
        let got = named_spec(&edc, "U16", "U16", flags).unwrap_err();
        assert!(got.contains(&format!("named {name}")), "{got}");
        assert!(got.contains("no published standard"), "{got}");
    }
    // RFC 1071 defines sum16 only; octets is offered for the others.
    for name in ["sum8", "sum24", "sum32"] {
        let edc = format!(r#"<Checksum name="{name}" parameterRef="K"/>"#);
        let flags = "checksum-sum:ones-complement,check-size:low-bits";
        let got = named_spec(&edc, "U16", "U16", flags).unwrap_err();
        assert!(got.contains("defines sum16 only"), "{got}");
        assert!(got.contains("checksum-sum:octets"), "{got}");
    }
    // adler32 has one definition, RFC 1950's, and no issue.
    let edc = r#"<Checksum name="adler32" parameterRef="K"/>"#;
    let text = checked_mission(edc, "", "U16");
    assert_eq!(resolved(&text, "check-size:low-bits"), Ok(()));
}

#[test]
fn a_partial_last_octet_is_refused() {
    // A's 4 bits leave half an octet (undefined 142); 8 bits don't.
    let edc = r#"<Checksum name="adler32" parameterRef="K"/>"#;
    let fine = checked_mission(edc, "", "U16");
    let bad = fine.replace(
        r#"<IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>"#,
        r#"<IntegerParameterType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="4"/>"#,
    );
    assert_ne!(bad, fine);
    let low = "check-size:low-bits";
    assert_eq!(resolved(&fine, low), Ok(()));
    let got = resolved(&bad, low).unwrap_err();
    assert!(got.contains("are 4 bits, which aren't"), "{got}");
    assert_reject_only(&got, "checksum-partial-word");
}

#[test]
fn crc_parameter_bits_above_the_width_are_refused() {
    // Polynomial 0107 sets bit 8 of an 8-bit CRC (incomplete 26); the
    // schema's xs:hexBinary takes whole bytes, so it has a leading 0.
    let bad = checked_mission(
        r#"<CRC width="8" parameterRef="K">
        <Polynomial>0107</Polynomial></CRC>"#,
        "",
        "U8",
    );
    let fine = bad.replace("<Polynomial>0107<", "<Polynomial>07<");
    assert_rejected(&bad, "crc-parameter-bits:reject");
    let got = resolved(&bad, "").unwrap_err();
    assert!(got.contains("Polynomial, 0107, sets bits above"), "{got}");
    assert!(got.contains("full-polynomial"), "{got}");
    assert_eq!(resolved(&fine, ""), Ok(()));
    // crcmod's full polynomial: bit 8 is the x^8 term, and dropped.
    let full = "crc-parameter-bits:full-polynomial";
    let spec = named_spec(
        r#"<CRC width="8" parameterRef="K">
        <Polynomial>0107</Polynomial></CRC>"#,
        "U8",
        "U8",
        full,
    )
    .unwrap();
    assert!(matches!(spec, Spec::Crc(8, 0x07, ..)), "{spec:?}");
    // A bit above that, or in InitRemainder or FinalXOR, has no reading.
    for (poly, init) in [("0207", "00"), ("07", "01ff")] {
        let text = bad.replace(
            "<Polynomial>0107</Polynomial>",
            &format!(
                "<Polynomial>{poly}</Polynomial>\
                 <InitRemainder>{init}</InitRemainder>"
            ),
        );
        for flags in ["", full] {
            let got = resolved(&text, flags).unwrap_err();
            assert!(
                got.contains("crc-parameter-bits:reject rejects it")
                    && got.contains("tcs-xtce has no reading of it"),
                "{flags}: {got}"
            );
        }
    }
}
