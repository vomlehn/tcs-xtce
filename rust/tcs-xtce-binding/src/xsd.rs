//! Reads the XTCE `SpaceSystem.xsd` into the language-neutral model.
//!
//! Only the XSD constructs XTCE uses are supported; anything else is an
//! error, so that a change to the schema is noticed instead of silently
//! giving incomplete bindings.

use std::collections::HashMap;

use indexmap::IndexMap;
use roxmltree::Node;

use crate::model::{
    builtin, Alt, Attribute, ComplexType, Element, EnumType, Facet, Group,
    Kind, Number, Particle, ScalarRef, Schema, Space, TypeRef, UNBOUNDED,
};
use crate::Error;

/// The XML Schema namespace.
const XS: &str = "http://www.w3.org/2001/XMLSchema";

/// Makes the error for a schema the reader doesn't support.
///
/// # Arguments
///
/// * `message` - What is wrong.
///
/// # Returns
///
/// The error.
fn err(message: String) -> Error {
    Error::Xsd(message)
}

/// Says whether a node is the XML Schema element `local`.
///
/// # Arguments
///
/// * `node`  - The node.
/// * `local` - The element's local name, such as `element`.
///
/// # Returns
///
/// Whether it is.
fn is_xs(node: Node, local: &str) -> bool {
    node.is_element()
        && node.tag_name().namespace() == Some(XS)
        && node.tag_name().name() == local
}

/// Names a node's tag as ElementTree does, `{namespace}local`.
///
/// # Arguments
///
/// * `node` - The node.
///
/// # Returns
///
/// The name.
fn tag(node: Node) -> String {
    match node.tag_name().namespace() {
        Some(ns) => format!("{{{ns}}}{}", node.tag_name().name()),
        None => node.tag_name().name().to_string(),
    }
}

/// Finds a node's first child that is the XML Schema element `local`.
///
/// # Arguments
///
/// * `node`  - The node.
/// * `local` - The child's local name.
///
/// # Returns
///
/// The child, if there is one.
fn find<'a, 'i>(node: Node<'a, 'i>, local: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|c| is_xs(*c, local))
}

/// Splits a qualified XML name.
///
/// # Arguments
///
/// * `qname` - The name, with or without a prefix.
///
/// # Returns
///
/// The prefix, or `None` if there is none, and the local name.
fn local(qname: &str) -> (Option<&str>, &str) {
    match qname.split_once(':') {
        Some((prefix, name)) => (Some(prefix), name),
        None => (None, qname),
    }
}

/// Gives what XML Schema does to the white space in a value of a builtin
/// type before checking it: its `whiteSpace` facet.
///
/// # Arguments
///
/// * `builtin` - The builtin's local name, such as `normalizedString`.
///
/// # Returns
///
/// What is done.
fn space_of(builtin: &str) -> Space {
    match builtin {
        "string" => Space::Preserve,
        "normalizedString" => Space::Replace,
        _ => Space::Collapse,
    }
}

/// Gives the kind of value a restriction of a builtin allows, from its
/// facets other than enumerations.
///
/// # Arguments
///
/// * `name`        - The restricted type's name, for messages.
/// * `restriction` - The xs:restriction.
/// * `base`        - What it restricts.
///
/// # Returns
///
/// The kind, or `None` if it has no such facets.
///
/// # Errors
///
/// Fails for a facet the binding doesn't check, so that a schema that
/// gains one is noticed.
fn restriction_alt(
    name: &str,
    restriction: Node,
    base: &ScalarRef,
) -> Result<Option<Alt>, Error> {
    let mut patterns = Vec::new();
    let (mut min, mut max) = (None, None);
    for f in restriction.children().filter(|c| c.is_element()) {
        let value = f.attribute("value").map(str::to_string);
        match f.tag_name().name() {
            "annotation" | "enumeration" => {}
            "pattern" => patterns.extend(value),
            "minInclusive" => min = value,
            "maxInclusive" => max = value,
            other => {
                return Err(err(format!(
                    "{name} has the facet {other}, which the binding \
                     doesn't check"
                )))
            }
        }
    }
    if patterns.is_empty() && min.is_none() && max.is_none() {
        return Ok(None);
    }
    // The patterns of one restriction are alternatives.
    let pattern = match patterns.len() {
        0 => None,
        1 => patterns.pop(),
        _ => Some(
            patterns
                .iter()
                .map(|p| format!("({p})"))
                .collect::<Vec<_>>()
                .join("|"),
        ),
    };
    let number = match base.builtin.as_str() {
        "double" | "float" | "decimal" => Number::Double,
        _ => Number::Whole,
    };
    Ok(Some(Alt {
        space: space_of(&base.builtin),
        pattern,
        min,
        max,
        number,
    }))
}

/// Describes a schema declaration in this project's own words.
///
/// The schema's documentation annotations are OMG's text, which OMG does
/// not allow to be redistributed, and the code generated here is; so none
/// of it is copied, and each declaration is described by what it is and
/// what it is called.
///
/// # Arguments
///
/// * `kind` - What it is: "type", "enumeration", "element" or "attribute".
/// * `name` - Its name in the schema, or `""` for an anonymous type.
///
/// # Returns
///
/// A one-sentence description.
fn doc(kind: &str, name: &str) -> String {
    if kind == "type" || kind == "enumeration" {
        if name.is_empty() {
            format!("An XTCE {kind}.")
        } else {
            format!("The XTCE {kind} `{name}`.")
        }
    } else {
        format!("The `{name}` {kind}.")
    }
}

/// Reads a particle's occurrence bounds.
///
/// # Arguments
///
/// * `node` - The xs:element, xs:sequence or xs:choice.
///
/// # Returns
///
/// Its minOccurs and maxOccurs, each 1 by default; `unbounded` is
/// [`UNBOUNDED`].
///
/// # Errors
///
/// Fails if a bound isn't a number.
fn occurs(node: Node) -> Result<(i64, i64), Error> {
    let num = |s: &str| {
        s.trim()
            .parse::<i64>()
            .map_err(|_| err(format!("bad occurrence bound {s:?}")))
    };
    let lo = num(node.attribute("minOccurs").unwrap_or("1"))?;
    let hi = match node.attribute("maxOccurs").unwrap_or("1") {
        "unbounded" => UNBOUNDED,
        s => num(s)?,
    };
    Ok((lo, hi))
}

/// Gives a name without a `Type` suffix, unless that is all it is.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// The name, stripped.
fn strip_type(name: &str) -> &str {
    match name.strip_suffix("Type") {
        Some(s) if !s.is_empty() => s,
        _ => name,
    }
}

/// The state of reading one schema.
struct Parser<'a, 'i> {
    /// The schema being built.
    schema: Schema,
    /// The named simple types, by name, in schema order.
    simple_nodes: IndexMap<String, Node<'a, 'i>>,
    /// The named complex types, by name, in schema order.
    complex_nodes: IndexMap<String, Node<'a, 'i>>,
    /// The root elements, by name, in schema order.
    element_nodes: IndexMap<String, Node<'a, 'i>>,
    /// The complex types read so far, before flattening.
    raw: HashMap<String, ComplexType>,
}

impl<'a, 'i> Parser<'a, 'i> {
    /// Resolves a named simple type, an XSD builtin or one the schema
    /// defines, defining it first if need be.
    ///
    /// # Arguments
    ///
    /// * `name` - The type's name, possibly with a prefix.
    ///
    /// # Returns
    ///
    /// An enumeration's reference, or a scalar's.
    ///
    /// # Errors
    ///
    /// Fails if the schema doesn't define the type and it isn't a
    /// supported builtin, or its definition is unsupported.
    fn simple_ref(&mut self, name: &str) -> Result<TypeRef, Error> {
        let (prefix, loc) = local(name);
        if let Some(kind) = builtin(loc) {
            if prefix.is_none() && !self.simple_nodes.contains_key(loc) {
                return Ok(TypeRef::Scalar(ScalarRef::new(kind, None, loc)));
            }
        }
        if self.schema.enums.contains_key(loc) {
            return Ok(TypeRef::Enum(loc.to_string()));
        }
        if let Some(s) = self.schema.simple.get(loc) {
            return Ok(TypeRef::Scalar(s.clone()));
        }
        match self.simple_nodes.get(loc).copied() {
            Some(node) => self.define_simple(loc, node),
            None => match builtin(loc) {
                Some(kind) => {
                    Ok(TypeRef::Scalar(ScalarRef::new(kind, None, loc)))
                }
                None => Err(err(format!("unknown simple type {name}"))),
            },
        }
    }

    /// Defines a simple type: an enumeration, a restriction of another
    /// simple type, or a union or list, kept as a string.
    ///
    /// # Arguments
    ///
    /// * `name` - The type's name, or the name made up for an anonymous
    ///            one.
    /// * `node` - Its xs:simpleType.
    ///
    /// # Returns
    ///
    /// An enumeration's reference, or a scalar's.
    ///
    /// # Errors
    ///
    /// Fails if it is a restriction without a base or isn't a restriction,
    /// union or list.
    fn define_simple(
        &mut self,
        name: &str,
        node: Node<'a, 'i>,
    ) -> Result<TypeRef, Error> {
        if let Some(restriction) = find(node, "restriction") {
            let values: Vec<String> = restriction
                .children()
                .filter(|e| is_xs(*e, "enumeration"))
                .map(|e| e.attribute("value").unwrap_or("").to_string())
                .collect();
            if !values.is_empty() {
                self.schema.enums.insert(
                    name.to_string(),
                    EnumType {
                        name: name.to_string(),
                        values,
                        doc: doc("enumeration", name),
                    },
                );
                return Ok(TypeRef::Enum(name.to_string()));
            }
            let Some(base) = restriction.attribute("base") else {
                return Err(err(format!("restriction without base in {name}")));
            };
            let inner = match self.simple_ref(base)? {
                // A restriction of an enum without new values: same enum.
                e @ TypeRef::Enum(_) => return Ok(e),
                TypeRef::Scalar(s) => s,
                TypeRef::Complex(c) => {
                    return Err(err(format!("{name} restricts complex {c}")))
                }
            };
            if let Some(alt) = restriction_alt(name, restriction, &inner)? {
                if inner.simple_name.is_some() {
                    return Err(err(format!(
                        "{name} adds facets to {base}, a restricted type, \
                         whose facets the binding would have to combine"
                    )));
                }
                self.schema.facets.insert(
                    name.to_string(),
                    Facet {
                        name: name.to_string(),
                        alts: vec![alt],
                    },
                );
            }
            let r = ScalarRef::new(inner.kind, Some(name), &inner.builtin);
            self.schema.simple.insert(name.to_string(), r.clone());
            return Ok(TypeRef::Scalar(r));
        }
        if let Some(union) = find(node, "union") {
            // Unions mix enumerations and patterns; keep the lexical form,
            // and check it against the facets of its members.
            if let Some(alts) = self.union_alts(union)? {
                self.schema.facets.insert(
                    name.to_string(),
                    Facet {
                        name: name.to_string(),
                        alts,
                    },
                );
            }
        }
        if find(node, "union").is_some() || find(node, "list").is_some() {
            let r = ScalarRef::new(Kind::String, Some(name), "string");
            self.schema.simple.insert(name.to_string(), r.clone());
            return Ok(TypeRef::Scalar(r));
        }
        Err(err(format!("unsupported simpleType {name}")))
    }

    /// Gives the kinds of value a union allows, from the facets of its
    /// members, so that its lexical form can be checked.
    ///
    /// # Arguments
    ///
    /// * `union` - The xs:union.
    ///
    /// # Returns
    ///
    /// The kinds, or `None` if a member is one whose values the binding
    /// can't describe by a pattern (such as a date), or is defined in the
    /// union itself; such a union is kept as text, unchecked.
    ///
    /// # Errors
    ///
    /// Fails if a member can't be resolved.
    fn union_alts(
        &mut self,
        union: Node<'a, 'i>,
    ) -> Result<Option<Vec<Alt>>, Error> {
        if union.children().any(|c| is_xs(c, "simpleType")) {
            return Ok(None);
        }
        let members = union.attribute("memberTypes").unwrap_or("");
        let mut alts = Vec::new();
        for m in members.split_whitespace() {
            match self.simple_ref(m)? {
                TypeRef::Enum(e) => match self.enum_alt(&e) {
                    Some(alt) => alts.push(alt),
                    None => return Ok(None),
                },
                TypeRef::Scalar(s) => {
                    let faceted = s
                        .simple_name
                        .as_ref()
                        .and_then(|n| self.schema.facets.get(n));
                    match (faceted, &s.simple_name) {
                        (Some(f), _) => alts.extend(f.alts.iter().cloned()),
                        // XML Schema's integer: digits, with a sign or
                        // without.
                        (None, None) if s.builtin == "integer" => {
                            alts.push(Alt {
                                space: Space::Collapse,
                                pattern: Some("[+\\-]?[0-9]+".to_string()),
                                min: None,
                                max: None,
                                number: Number::Whole,
                            })
                        }
                        _ => return Ok(None),
                    }
                }
                TypeRef::Complex(c) => {
                    return Err(err(format!("a union of complex {c}")))
                }
            }
        }
        Ok((!alts.is_empty()).then_some(alts))
    }

    /// Gives the kind of value a named enumeration allows, as a pattern
    /// that matches each of its values and nothing else.
    ///
    /// # Arguments
    ///
    /// * `name` - The enumeration's name.
    ///
    /// # Returns
    ///
    /// The kind, or `None` if it isn't a named type of the schema.
    fn enum_alt(&self, name: &str) -> Option<Alt> {
        let values = &self.schema.enums.get(name)?.values;
        let node = self.simple_nodes.get(name)?;
        let base = find(*node, "restriction")?.attribute("base")?;
        let pattern = values
            .iter()
            .map(|v| regex::escape(v))
            .collect::<Vec<_>>()
            .join("|");
        Some(Alt {
            space: space_of(local(base).1),
            pattern: Some(pattern),
            min: None,
            max: None,
            number: Number::Whole,
        })
    }

    /// Gives the type of an xs:element or xs:attribute, named or
    /// anonymous; an anonymous type is defined under a made-up name.
    ///
    /// # Arguments
    ///
    /// * `node`  - The xs:element or xs:attribute.
    /// * `owner` - The name of the complex type it is in, which the name of
    ///             an anonymous type starts with.
    ///
    /// # Returns
    ///
    /// A reference to the type; a string for an untyped node.
    ///
    /// # Errors
    ///
    /// Fails if a type it uses can't be resolved.
    fn type_of(
        &mut self,
        node: Node<'a, 'i>,
        owner: &str,
    ) -> Result<TypeRef, Error> {
        if let Some(t) = node.attribute("type") {
            let (_, loc) = local(t);
            if self.complex_nodes.contains_key(loc) {
                return Ok(TypeRef::Complex(loc.to_string()));
            }
            return self.simple_ref(t);
        }
        let name = node.attribute("name").unwrap_or("");
        let anon_name = format!("{}{name}Type", strip_type(owner));
        if let Some(st) = find(node, "simpleType") {
            let n = self.unique(&anon_name);
            return self.define_simple(&n, st);
        }
        if let Some(ct) = find(node, "complexType") {
            let n = self.unique(&anon_name);
            let c = self.parse_complex(&n, ct, true)?;
            self.raw.insert(n.clone(), c);
            return Ok(TypeRef::Complex(n));
        }
        // An untyped element's text is anyType's.
        Ok(TypeRef::Scalar(ScalarRef::string()))
    }

    /// Makes a type name that no schema type or made-up one has.
    ///
    /// # Arguments
    ///
    /// * `name` - The name wanted.
    ///
    /// # Returns
    ///
    /// `name`, or `name` followed by the smallest number from 2 that makes
    /// it unique.
    fn unique(&self, name: &str) -> String {
        let taken = |s: &str| {
            self.complex_nodes.contains_key(s)
                || self.simple_nodes.contains_key(s)
                || self.raw.contains_key(s)
                || self.schema.enums.contains_key(s)
                || self.schema.simple.contains_key(s)
        };
        let mut out = name.to_string();
        let mut n = 2;
        while taken(&out) {
            out = format!("{name}{n}");
            n += 1;
        }
        out
    }

    /// Reads an xs:attribute.
    ///
    /// # Arguments
    ///
    /// * `node`  - The xs:attribute.
    /// * `owner` - The name of the complex type it is in.
    ///
    /// # Returns
    ///
    /// The attribute; one referenced with `ref` (only xml:base is) is a
    /// string.
    ///
    /// # Errors
    ///
    /// Fails if it has neither a name nor a ref, or its type can't be
    /// resolved.
    fn parse_attribute(
        &mut self,
        node: Node<'a, 'i>,
        owner: &str,
    ) -> Result<Attribute, Error> {
        let required = node.attribute("use") == Some("required");
        if let Some(r) = node.attribute("ref") {
            // Only xml:base is referenced by XTCE.
            return Ok(Attribute {
                name: r.to_string(),
                ty: TypeRef::Scalar(ScalarRef::string()),
                required,
                default: None,
                doc: String::new(),
            });
        }
        let Some(name) = node.attribute("name") else {
            return Err(err(format!("attribute without name in {owner}")));
        };
        Ok(Attribute {
            name: name.to_string(),
            ty: self.type_of(node, owner)?,
            required,
            default: node.attribute("default").map(str::to_string),
            doc: doc("attribute", name),
        })
    }

    /// Reads a particle and, for a group, the particles in it.
    ///
    /// # Arguments
    ///
    /// * `node`  - The xs:element, xs:sequence or xs:choice.
    /// * `owner` - The name of the complex type it is in.
    ///
    /// # Returns
    ///
    /// The particle.
    ///
    /// # Errors
    ///
    /// Fails if it is another kind of particle, or holds one.
    fn parse_particle(
        &mut self,
        node: Node<'a, 'i>,
        owner: &str,
    ) -> Result<Particle, Error> {
        let (min, max) = occurs(node)?;
        if is_xs(node, "element") {
            if let Some(r) = node.attribute("ref") {
                let (_, loc) = local(r);
                let Some(target) = self.element_nodes.get(loc).copied() else {
                    return Err(err(format!("unknown element {r} in {owner}")));
                };
                return Ok(Particle::Element(Element {
                    name: loc.to_string(),
                    ty: self.type_of(target, owner)?,
                    min,
                    max,
                    fixed: None,
                    doc: doc("element", loc),
                }));
            }
            let name = node.attribute("name").unwrap_or("");
            return Ok(Particle::Element(Element {
                name: name.to_string(),
                ty: self.type_of(node, owner)?,
                min,
                max,
                fixed: node.attribute("fixed").map(str::to_string),
                doc: doc("element", name),
            }));
        }
        let seq = is_xs(node, "sequence");
        if seq || is_xs(node, "choice") {
            let mut items = Vec::new();
            for c in node.children().filter(|c| c.is_element()) {
                if !is_xs(c, "annotation") {
                    items.push(self.parse_particle(c, owner)?);
                }
            }
            let g = Group { items, min, max };
            return Ok(if seq {
                Particle::Sequence(g)
            } else {
                Particle::Choice(g)
            });
        }
        Err(err(format!(
            "unsupported particle {} in {owner}",
            tag(node)
        )))
    }

    /// Reads the attributes and the content model directly under a node
    /// into a complex type.
    ///
    /// # Arguments
    ///
    /// * `ct`   - The complex type, updated in place.
    /// * `node` - The xs:complexType or xs:extension.
    ///
    /// # Errors
    ///
    /// Fails if the node holds xs:anyAttribute, xs:group or
    /// xs:attributeGroup, or what it holds can't be read.
    fn parse_body(
        &mut self,
        ct: &mut ComplexType,
        node: Node<'a, 'i>,
    ) -> Result<(), Error> {
        for child in node.children().filter(|c| c.is_element()) {
            if is_xs(child, "attribute") {
                let a = self.parse_attribute(child, &ct.name)?;
                ct.attributes.push(a);
            } else if is_xs(child, "sequence") || is_xs(child, "choice") {
                ct.content =
                    Some(match self.parse_particle(child, &ct.name)? {
                        Particle::Sequence(g) if g.min == 1 && g.max == 1 => g,
                        p => Group::once(vec![p]),
                    });
            } else if is_xs(child, "anyAttribute")
                || is_xs(child, "group")
                || is_xs(child, "attributeGroup")
            {
                return Err(err(format!(
                    "unsupported {} in {}",
                    tag(child),
                    ct.name
                )));
            }
        }
        Ok(())
    }

    /// Reads an xs:complexType, before inheritance is flattened.
    ///
    /// # Arguments
    ///
    /// * `name`      - The type's name, or the name made up for an
    ///                 anonymous one.
    /// * `node`      - The xs:complexType.
    /// * `anonymous` - Whether the type is anonymous.
    ///
    /// # Returns
    ///
    /// The complex type, with its base type's name if it extends one.
    ///
    /// # Errors
    ///
    /// Fails if it restricts complex or simple content, mixes text with
    /// elements or uses an unsupported construct.
    fn parse_complex(
        &mut self,
        name: &str,
        node: Node<'a, 'i>,
        anonymous: bool,
    ) -> Result<ComplexType, Error> {
        let mut ct = ComplexType {
            name: name.to_string(),
            abstract_: node.attribute("abstract") == Some("true"),
            base: None,
            attributes: Vec::new(),
            content: None,
            text: None,
            doc: doc("type", if anonymous { "" } else { name }),
            anonymous,
        };
        if let Some(cc) = find(node, "complexContent") {
            let Some(ext) = find(cc, "extension") else {
                return Err(err(format!(
                    "complexContent restriction unsupported in {name}"
                )));
            };
            let base = local(ext.attribute("base").unwrap_or("")).1;
            ct.base = Some(base.to_string());
            self.parse_body(&mut ct, ext)?;
        } else if let Some(sc) = find(node, "simpleContent") {
            let Some(ext) = find(sc, "extension") else {
                return Err(err(format!(
                    "simpleContent restriction unsupported in {name}"
                )));
            };
            let base = ext.attribute("base").unwrap_or("");
            ct.text = Some(match self.simple_ref(base)? {
                TypeRef::Scalar(s) => s,
                _ => ScalarRef::string(),
            });
            self.parse_body(&mut ct, ext)?;
        } else {
            self.parse_body(&mut ct, node)?;
            if node.attribute("mixed") == Some("true") {
                if ct.content.is_some() {
                    return Err(err(format!(
                        "mixed content with elements unsupported in {name}"
                    )));
                }
                ct.text = Some(ScalarRef::string());
            }
        }
        Ok(ct)
    }

    /// Reads the whole schema: its simple types, complex types and root
    /// elements, then flattens inheritance.
    ///
    /// # Arguments
    ///
    /// * `root` - The xs:schema element.
    ///
    /// # Returns
    ///
    /// The schema model.
    ///
    /// # Errors
    ///
    /// Fails if the schema uses an unsupported construct or a root element
    /// isn't of a complex type.
    fn run(mut self, root: Node<'a, 'i>) -> Result<Schema, Error> {
        for node in root.children().filter(|c| c.is_element()) {
            let name = node.attribute("name").unwrap_or("").to_string();
            if is_xs(node, "simpleType") {
                self.simple_nodes.insert(name, node);
            } else if is_xs(node, "complexType") {
                self.complex_nodes.insert(name, node);
            } else if is_xs(node, "element") {
                self.element_nodes.insert(name, node);
            } else if !is_xs(node, "annotation") && !is_xs(node, "import") {
                return Err(err(format!(
                    "unsupported top-level {}",
                    tag(node)
                )));
            }
        }
        let simple: Vec<_> = self
            .simple_nodes
            .iter()
            .map(|(n, node)| (n.clone(), *node))
            .collect();
        for (name, node) in simple {
            if !self.schema.enums.contains_key(&name)
                && !self.schema.simple.contains_key(&name)
            {
                self.define_simple(&name, node)?;
            }
        }
        let complex: Vec<_> = self
            .complex_nodes
            .iter()
            .map(|(n, node)| (n.clone(), *node))
            .collect();
        for (name, node) in complex {
            let c = self.parse_complex(&name, node, false)?;
            self.raw.insert(name, c);
        }
        let elements: Vec<_> = self
            .element_nodes
            .iter()
            .map(|(n, node)| (n.clone(), *node))
            .collect();
        for (name, node) in elements {
            let TypeRef::Complex(t) = self.type_of(node, &name)? else {
                return Err(err(format!(
                    "root element {name} must be complex"
                )));
            };
            self.schema.roots.insert(name, t);
        }
        if self.schema.roots.is_empty() {
            return Err(err("the schema has no root element".to_string()));
        }
        let mut names: Vec<&String> = self.raw.keys().collect();
        names.sort();
        let mut complex = IndexMap::new();
        for name in names {
            complex.insert(name.clone(), self.flatten(name)?);
        }
        self.schema.complex = complex;
        Ok(self.schema)
    }

    /// Flattens a complex type's inheritance: its base types' attributes
    /// and content come first.
    ///
    /// # Arguments
    ///
    /// * `name` - The type's name.
    ///
    /// # Returns
    ///
    /// The type with every attribute and its full content model.
    ///
    /// # Errors
    ///
    /// Fails if a base type isn't one of the schema's complex types.
    fn flatten(&self, name: &str) -> Result<ComplexType, Error> {
        let Some(ct) = self.raw.get(name) else {
            return Err(err(format!("unknown complex type {name}")));
        };
        let Some(base_name) = &ct.base else {
            return Ok(ct.clone());
        };
        let base = self.flatten(base_name)?;
        let mut items = Vec::new();
        for c in [&base.content, &ct.content].into_iter().flatten() {
            items.extend(c.items.iter().cloned());
        }
        let mut attributes = base.attributes;
        attributes.extend(ct.attributes.iter().cloned());
        Ok(ComplexType {
            name: ct.name.clone(),
            abstract_: ct.abstract_,
            base: ct.base.clone(),
            attributes,
            content: (!items.is_empty()).then(|| Group::once(items)),
            text: ct.text.clone().or(base.text),
            doc: ct.doc.clone(),
            anonymous: ct.anonymous,
        })
    }
}

/// Reads an XTCE schema.
///
/// # Arguments
///
/// * `text` - The schema's XML, such as SpaceSystem.xsd's.
///
/// # Returns
///
/// The schema model.
///
/// # Errors
///
/// Fails if the XML is malformed, or the schema uses a construct that
/// isn't supported.
pub fn parse(text: &str) -> Result<Schema, Error> {
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(text, options)
        .map_err(|e| err(e.to_string()))?;
    let root = doc.root_element();
    let parser = Parser {
        schema: Schema {
            namespace: root
                .attribute("targetNamespace")
                .unwrap_or("")
                .to_string(),
            version: root.attribute("version").unwrap_or("").to_string(),
            enums: IndexMap::new(),
            simple: IndexMap::new(),
            facets: IndexMap::new(),
            complex: IndexMap::new(),
            roots: IndexMap::new(),
        },
        simple_nodes: IndexMap::new(),
        complex_nodes: IndexMap::new(),
        element_nodes: IndexMap::new(),
        raw: HashMap::new(),
    };
    parser.run(root)
}
