//! Writes the Rust that converts the XML binding between Rust and Python,
//! and that reads XTCE with a Python handler's typed callbacks.
//!
//! The Python binding's classes (`tcsxtce_parse.generated`) and the Rust
//! binding's types (`tcsxtce_parse::generated`) are written from the same
//! model, so each Python class has a Rust type with the same name and
//! fields. This module writes, for every record, choice and enumeration,
//! an implementation of the `ToPy` and `FromPy` traits of the
//! `tcsxtce-parse-python` crate, which build a Python object from a Rust
//! value and a Rust value from a Python object, and the two functions that
//! read and write any of them as XML by its class's name. The Rust binding
//! does the reading and writing; the Python objects are the classes
//! Python code has always used.
//!
//! It also writes the Rust binding's `handler::Observer` for that crate's
//! `PyObserver`, one method for each element type, each giving the element
//! to the Python handler's method of the same name, and the names of those
//! methods, so that Python reads a document with typed callbacks as Rust
//! does.

use crate::binding::{snake, Binding, ChoiceType, Record};
use crate::emit_python::ident as py_ident;
use crate::emit_rust::{ident as rust_ident, lit};
use crate::emit_rust_handler::reachable;
use crate::{docs, header_lines, sorted, Lines};

/// Gives the static that caches a Python class.
///
/// # Arguments
///
/// * `name` - The class's name.
///
/// # Returns
///
/// The static's Rust name.
fn cell(name: &str) -> String {
    format!("CLASS_{}", name.to_uppercase())
}

/// Writes the conversions of an enumeration: to its Python member, by its
/// XML value, and back, by parsing the member's value.
///
/// # Arguments
///
/// * `o`    - Where the lines go.
/// * `name` - The enumeration's name.
fn enumeration(o: &mut Lines, name: &str) {
    w!(o, "impl ToPy for g::{name} {{");
    w!(
        o,
        "    fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, \
         PyAny>> {{"
    );
    w!(
        o,
        "        class(py, &{}, {})?.call1((self.as_str(),))",
        cell(name),
        lit(name)
    );
    w!(o, "    }}");
    w!(o, "}}");
    w!(o);
    w!(o, "impl FromPy for g::{name} {{");
    w!(
        o,
        "    fn from_py(o: &Bound<'_, PyAny>) -> PyResult<Self> {{"
    );
    w!(o, "        let s: String = o.extract()?;");
    w!(o, "        g::{name}::parse_xml(&s).map_err(xml_error)");
    w!(o, "    }}");
    w!(o, "}}");
    w!(o);
}

/// Lists a record's fields, in the order its Python class declares them,
/// which is its constructor's.
///
/// # Arguments
///
/// * `r` - The record.
///
/// # Returns
///
/// Each field's Python attribute and Rust field names.
fn fields(r: &Record) -> Vec<(String, String)> {
    let mut idents: Vec<&str> =
        r.attrs.iter().map(|a| a.ident.as_str()).collect();
    if let Some(t) = &r.text {
        idents.push(&t.ident);
    }
    idents.extend(r.content.iter().map(|f| f.ident()));
    idents
        .into_iter()
        .map(|i| (py_ident(i), rust_ident(i)))
        .collect()
}

/// Writes the conversions of a record: to its Python class, called with
/// each field in order, and back, field by field.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `r` - The record.
fn record(o: &mut Lines, r: &Record) {
    let fields = fields(r);
    w!(o, "impl ToPy for g::{} {{", r.name);
    w!(
        o,
        "    fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, \
         PyAny>> {{"
    );
    w!(o, "        let args = PyTuple::new(py, [");
    for (_, rf) in &fields {
        w!(o, "            self.{rf}.to_py(py)?,");
    }
    w!(o, "        ] as [Bound<'py, PyAny>; {}])?;", fields.len());
    w!(
        o,
        "        class(py, &{}, {})?.call1(args)",
        cell(&r.name),
        lit(&r.name)
    );
    w!(o, "    }}");
    w!(o, "}}");
    w!(o);
    w!(o, "impl FromPy for g::{} {{", r.name);
    w!(
        o,
        "    fn from_py(o: &Bound<'_, PyAny>) -> PyResult<Self> {{"
    );
    if fields.is_empty() {
        w!(o, "        let _ = o;");
        w!(o, "        Ok(Self::default())");
    } else {
        w!(o, "        let py = o.py();");
        w!(o, "        Ok(Self {{");
        // Where it was in a document: nowhere, for one built in Python.
        w!(o, "            at: Default::default(),");
        for (pf, rf) in &fields {
            w!(
                o,
                "            {rf}: \
                 FromPy::from_py(&o.getattr(pyo3::intern!(py, {}))?)?,",
                lit(pf)
            );
        }
        w!(o, "        }})");
    }
    w!(o, "    }}");
    w!(o, "}}");
    w!(o);
}

/// Writes the conversions of a choice: to its Python class, called with
/// the alternative's element name and value, and back, by the name.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `c` - The choice.
fn choice(o: &mut Lines, c: &ChoiceType) {
    let n = &c.name;
    w!(o, "impl ToPy for g::{n} {{");
    w!(
        o,
        "    fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, \
         PyAny>> {{"
    );
    w!(o, "        let (name, value) = match self {{");
    for v in &c.variants {
        w!(
            o,
            "            g::{n}::{}(x) => ({}, x.to_py(py)?),",
            v.ident,
            lit(&v.xml)
        );
    }
    w!(o, "        }};");
    w!(
        o,
        "        class(py, &{}, {})?.call1((name, value))",
        cell(n),
        lit(n)
    );
    w!(o, "    }}");
    w!(o, "}}");
    w!(o);
    w!(o, "impl FromPy for g::{n} {{");
    w!(
        o,
        "    fn from_py(o: &Bound<'_, PyAny>) -> PyResult<Self> {{"
    );
    w!(o, "        let py = o.py();");
    w!(
        o,
        "        let name: String = o.getattr(pyo3::intern!(py, \
         \"name\"))?.extract()?;"
    );
    w!(
        o,
        "        let value = o.getattr(pyo3::intern!(py, \"value\"))?;"
    );
    w!(o, "        Ok(match name.as_str() {{");
    for v in &c.variants {
        w!(
            o,
            "            {} => g::{n}::{}(FromPy::from_py(&value)?),",
            lit(&v.xml),
            v.ident
        );
    }
    w!(o, "            _ => {{");
    w!(o, "                return Err(xml_error(format!(");
    w!(
        o,
        "                    \"{{name:?}} is not an alternative of {n}\""
    );
    w!(o, "                )))");
    w!(o, "            }}");
    w!(o, "        }})");
    w!(o, "    }}");
    w!(o, "}}");
    w!(o);
}

/// Writes the functions that read and write a record as XML, given its
/// class's name.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `b` - The binding.
fn dispatch(o: &mut Lines, b: &Binding) {
    let recs = sorted(b.records.keys());
    o.add(docs::rust(
        "Reads the element `tag` of `data` as the record of the class named \
         `cls`.",
        &[
            ("py", "The Python interpreter."),
            ("data", "The XML of a whole document."),
            ("cls", "The name of the record's class."),
            ("tag", "The name the root element must have."),
        ],
        Some(
            "The record, as an object of its Python class, or `None` if no \
             record is named `cls`.",
        ),
        Some("Fails if the XML is bad or its root isn't `tag`."),
        "",
    ));
    w!(
        o,
        "pub(crate) fn read<'py>(py: Python<'py>, data: &[u8], cls: &str, \
         tag: &str) -> PyResult<Option<Bound<'py, PyAny>>> {{"
    );
    w!(o, "    Ok(Some(match cls {{");
    for name in &recs {
        w!(
            o,
            "        {} => tcsxtce_parse::from_xml::<g::{name}>(data, \
             tag).map_err(crate::error)?.to_py(py)?,",
            lit(name)
        );
    }
    w!(o, "        _ => return Ok(None),");
    w!(o, "    }}))");
    w!(o, "}}");
    w!(o);
    o.add(docs::rust(
        "Writes a record, given its class's name, as the element `tag`.",
        &[
            ("value", "The record, an object of its Python class."),
            ("cls", "The name of the record's class."),
            ("tag", "The name of its element."),
            ("indent", "Whether to indent the XML."),
            ("buf", "Receives the XML, replacing what it held."),
        ],
        Some(
            "`false` if no record is named `cls`, writing nothing; otherwise \
             `true`.",
        ),
        Some(
            "Fails if the object's fields are not of their types, or it \
             can't be written as XML.",
        ),
        "",
    ));
    w!(
        o,
        "pub(crate) fn write(value: &Bound<'_, PyAny>, cls: &str, tag: &str, \
         indent: bool, buf: &mut tcsxtce_parse::Buffer) -> PyResult<bool> {{"
    );
    w!(o, "    match cls {{");
    for name in &recs {
        w!(
            o,
            "        {} => tcsxtce_parse::to_xml(&g::{name}::from_py(value)?, \
             tag, buf, indent).map_err(crate::error)?,",
            lit(name)
        );
    }
    w!(o, "        _ => return Ok(false),");
    w!(o, "    }}");
    w!(o, "    Ok(true)");
    w!(o, "}}");
}

/// Writes the typed callbacks for Python: the names of a Python handler's
/// methods, one for each element type that can occur in a document, and
/// the Rust binding's `handler::Observer` for `PyObserver`, whose method
/// for each element type gives the element to the handler's method of the
/// same name, by its index in the names.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `b` - The binding.
fn observer(o: &mut Lines, b: &Binding) {
    let records = reachable(b);
    w!(
        o,
        "/// The methods a Python handler may have, one for each element \
         type, named"
    );
    w!(
        o,
        "/// as the Rust binding's `handler::Observer` names them: \
         `PyObserver` calls"
    );
    w!(
        o,
        "/// the one at an index for the element type of that index."
    );
    w!(
        o,
        "pub(crate) const OBSERVED: [&str; {}] = [",
        records.len()
    );
    for name in &records {
        w!(o, "    {},", lit(&snake(name)));
    }
    w!(o, "];");
    w!(o);
    w!(
        o,
        "impl tcsxtce_parse::handler::Observer for \
         crate::handler::PyObserver<'_> {{"
    );
    for (i, name) in records.iter().enumerate() {
        w!(
            o,
            "    fn {}(&mut self, v: &g::{name}) -> tcsxtce_parse::Result<()> \
             {{",
            snake(name)
        );
        w!(o, "        self.see({i}, v)");
        w!(o, "    }}");
        if i + 1 < records.len() {
            w!(o);
        }
    }
    w!(o, "}}");
    w!(o);
}

/// Writes the conversions for a binding.
///
/// # Arguments
///
/// * `b` - The binding.
///
/// # Returns
///
/// The Rust module's text, before rustfmt lays it out.
pub fn emit(b: &Binding) -> String {
    let mut o = Lines::default();
    for line in header_lines() {
        w!(o, "// {line}");
    }
    w!(o);
    w!(
        o,
        "//! Conversions of every type of the XTCE binding between Rust and \
         Python."
    );
    w!(o);
    w!(o, "#![allow(non_snake_case, clippy::all)]");
    w!(o);
    for line in [
        "use pyo3::prelude::*;",
        "use pyo3::sync::PyOnceLock;",
        "use pyo3::types::PyTuple;",
        "use tcsxtce_parse::generated as g;",
        "use tcsxtce_parse::Value;",
        "",
        "use crate::{class, xml_error, FromPy, ToPy};",
        "",
    ] {
        o.w(line);
    }
    let enums = sorted(b.schema.enums.keys());
    let records = sorted(b.records.keys());
    let choices = sorted(b.choices.keys());
    for name in enums.iter().chain(&records).chain(&choices) {
        w!(
            o,
            "static {}: PyOnceLock<Py<PyAny>> = PyOnceLock::new();",
            cell(name)
        );
    }
    w!(o);
    for name in enums {
        enumeration(&mut o, name);
    }
    for name in records {
        record(&mut o, &b.records[name]);
    }
    for name in choices {
        choice(&mut o, &b.choices[name]);
    }
    observer(&mut o, b);
    dispatch(&mut o, b);
    o.text()
}
