//! The parser's analysis: from the XTCE documents of a mission, as the
//! `tcs-xtce` binding reads them, to the resolved model, as the Python
//! parser's `compile.py` does.
//!
//! A mission may be split across several documents, as Yamcs allows: the
//! root SpaceSystem of each document sits at the top of one tree, so a
//! reference such as `/PUS/pus-tm` in one document can name a container
//! defined in another whose root SpaceSystem is `PUS`.

mod alarms;
pub mod bind;
pub mod checks;
pub mod commands;
pub mod containers;
pub mod criteria;
pub mod inherit;
pub mod layout;
pub mod mission;
pub mod streams;
pub mod types;
pub mod xtype;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::generated as x;

use crate::dump::Shared;
use crate::model::{
    invalid, Error, Hook, Key, Node, Result, VType, MAX_FIELD_BITS,
    MAX_FIELD_BYTES_LIMIT,
};
use crate::pyfmt::repr;
use crate::xml::{Lines, Pos};
use xtype::XType;

/// The AncillaryData that marks a parameter or argument as a packet length
/// field.
pub const LENGTH_TAG: &str = "tcs-xtce.length";
/// The AncillaryData of a root SpaceSystem that gives the most bytes a
/// field whose size another value gives may take.
pub const MAX_FIELD_TAG: &str = "tcs-xtce.max-field-bytes";
/// The AncillaryData of a root SpaceSystem that names the dialect of XTCE
/// the documents follow.
pub const DIALECT_TAG: &str = "tcs-xtce.dialect";
/// The dialects the parser knows.
pub const DIALECTS: &[&str] = &["yamcs"];
/// The AncillaryData that, in the Yamcs dialect, makes binary data of
/// size -1 a complete CCSDS packet.
pub const EMBEDDED_TC_TAG: &str = "Yamcs:EmbeddedTc";
/// The most bytes a CCSDS space packet takes.
pub const CCSDS_MAX_BYTES: i64 = 65542;
/// The parameter that, in the Yamcs dialect, a string's Variable size
/// names when its LeadingSize or TerminationChar alone gives the size.
pub const YAMCS_IGNORE: &str = "_yamcs_ignore";

/// Lists the keys a reference may name, in the order they are tried:
/// an absolute path names one; an unqualified name is looked for in the
/// SpaceSystem it is written in, then in each one that encloses it; a
/// path starting with `.` or `..` is taken from that SpaceSystem only;
/// and any other relative path is looked for from it, then from each
/// one that encloses it, up to the top.
///
/// # Arguments
///
/// * `r`   - The reference, trimmed.
/// * `cur` - The key of the SpaceSystem it is written in.
///
/// # Returns
///
/// The keys, the first to try first.
pub fn candidates(r: &str, cur: &[String]) -> Vec<Key> {
    candidates_with(r, cur, true, true)
}

/// Lists the keys a reference may name, in the order they are tried:
/// an absolute path names one; an unqualified name is looked for in the
/// SpaceSystem it is written in, then, if `upward_names`, in each one that
/// encloses it; a relative path is taken from that SpaceSystem, then, if
/// `upward_paths` and it doesn't start with `.` or `..`, from each one
/// that encloses it, up to the top.
///
/// # Arguments
///
/// * `r`            - The reference, trimmed.
/// * `cur`          - The key of the SpaceSystem it is written in.
/// * `upward_names` - Whether unqualified names are looked for upward.
/// * `upward_paths` - Whether relative paths are looked for upward.
///
/// # Returns
///
/// The keys, the first to try first.
pub fn candidates_with(
    r: &str,
    cur: &[String],
    upward_names: bool,
    upward_paths: bool,
) -> Vec<Key> {
    let parts: Vec<&str> = r.split('/').collect();
    let mut out = Vec::new();
    if r.starts_with('/') {
        out.push(
            parts[1..]
                .iter()
                .filter(|p| !p.is_empty())
                .map(|p| p.to_string())
                .collect(),
        );
    } else if parts.len() == 1 {
        let top = if upward_names { 1 } else { cur.len().max(1) };
        for i in (top..=cur.len()).rev() {
            out.push(child(&cur[..i], r));
        }
    } else {
        let starts: Vec<&[String]> =
            if matches!(parts[0], "." | "..") || !upward_paths {
                vec![cur]
            } else {
                (0..=cur.len()).rev().map(|i| &cur[..i]).collect()
            };
        for start in starts {
            let mut base: Vec<String> = start.to_vec();
            for p in &parts[..parts.len() - 1] {
                if *p == ".." {
                    base.pop();
                } else if !p.is_empty() && *p != "." {
                    base.push(p.to_string());
                }
            }
            base.push(parts[parts.len() - 1].to_string());
            out.push(base);
        }
    }
    out
}

/// Writes a key as a qualified name.
///
/// # Arguments
///
/// * `key` - The key.
///
/// # Returns
///
/// `/` and its parts joined by `/`.
pub fn qname(key: &[String]) -> String {
    format!("/{}", key.join("/"))
}

/// Appends a name to a key.
///
/// # Arguments
///
/// * `path` - The key of a SpaceSystem.
/// * `name` - The name.
///
/// # Returns
///
/// The key of the name in that SpaceSystem.
pub fn child(path: &[String], name: &str) -> Key {
    let mut k = path.to_vec();
    k.push(name.to_string());
    k
}

/// The names each of XTCE's keys (the `xs:key` constraints on a
/// SpaceSystem) has seen in one SpaceSystem.
#[derive(Default)]
struct Names {
    /// What a key names, plural, -> the names seen.
    seen: HashMap<&'static str, HashSet<String>>,
}

impl Names {
    /// Checks that no other definition of a key in a SpaceSystem has a
    /// name, and records it.
    ///
    /// # Arguments
    ///
    /// * `path` - The SpaceSystem's key.
    /// * `what` - What the key names, plural, for the message.
    /// * `name` - The definition's name.
    ///
    /// # Returns
    ///
    /// The definition's key.
    ///
    /// # Errors
    ///
    /// Unsupported, if another has the name.
    fn unique(
        &mut self,
        path: &[String],
        what: &'static str,
        name: &str,
    ) -> Result<Key> {
        if !self.seen.entry(what).or_default().insert(name.to_string()) {
            return invalid(format!(
                "SpaceSystem {}: two {what} are named {}",
                qname(path),
                repr(name)
            ));
        }
        Ok(child(path, name))
    }
}

/// A table of definitions by key that keeps the order they were first
/// added in, as a Python dictionary does: adding a key again replaces its
/// value where it stands.
#[derive(Debug)]
pub struct Table<V> {
    /// The keys, in order.
    keys: Vec<Key>,
    /// Each key's value.
    map: HashMap<Key, V>,
    /// Each key's place in `keys`.
    pos: HashMap<Key, usize>,
}

impl<V> Default for Table<V> {
    fn default() -> Self {
        Table {
            keys: Vec::new(),
            map: HashMap::new(),
            pos: HashMap::new(),
        }
    }
}

impl<V> Table<V> {
    /// Adds a definition, or replaces one.
    ///
    /// # Arguments
    ///
    /// * `key`   - Its key.
    /// * `value` - The definition.
    pub fn insert(&mut self, key: Key, value: V) {
        if self.map.insert(key.clone(), value).is_none() {
            self.pos.insert(key.clone(), self.keys.len());
            self.keys.push(key);
        }
    }

    /// Adds a definition unless the key has one already.
    ///
    /// # Arguments
    ///
    /// * `key`   - Its key.
    /// * `value` - The definition.
    pub fn set_default(&mut self, key: Key, value: V) {
        if !self.map.contains_key(&key) {
            self.insert(key, value);
        }
    }

    /// Says whether a key has a definition.
    ///
    /// # Arguments
    ///
    /// * `key` - The key.
    ///
    /// # Returns
    ///
    /// Whether it has.
    pub fn contains(&self, key: &[String]) -> bool {
        self.map.contains_key(key)
    }

    /// Gives a key's definition.
    ///
    /// # Arguments
    ///
    /// * `key` - The key.
    ///
    /// # Returns
    ///
    /// The definition, if it has one.
    pub fn get(&self, key: &[String]) -> Option<&V> {
        self.map.get(key)
    }

    /// Gives a key's place in the order.
    ///
    /// # Arguments
    ///
    /// * `key` - The key.
    ///
    /// # Returns
    ///
    /// Its place, if it has a definition.
    pub fn position(&self, key: &[String]) -> Option<usize> {
        self.pos.get(key).copied()
    }

    /// Lists the keys in order.
    ///
    /// # Returns
    ///
    /// The keys.
    pub fn keys(&self) -> &[Key] {
        &self.keys
    }

    /// Lists the definitions in order.
    ///
    /// # Returns
    ///
    /// Each key and its definition.
    pub fn iter(&self) -> impl Iterator<Item = (&Key, &V)> {
        self.keys.iter().map(|k| (k, &self.map[k]))
    }
}

impl Compiler<'_> {
    /// Adds a node to its base's children in document order, which
    /// decoding tries them in, wherever it is compiled: a node is compiled
    /// when one derived from it is, which may come before it. Messages,
    /// added once every container is, come after them.
    ///
    /// # Arguments
    ///
    /// * `base` - The base's node.
    /// * `node` - The node.
    /// * `pos`  - Its place in its table, `containers` or `mcs`.
    /// * `len`  - The number of keys in that table.
    pub fn adopt(
        &mut self,
        base: &Shared<Node>,
        node: &Shared<Node>,
        pos: usize,
        len: usize,
    ) {
        self.node_pos.insert(node.index(), pos);
        let at = {
            let b = base.get(&self.recs);
            b.children
                .iter()
                .position(|c| {
                    self.node_pos.get(&c.index()).copied().unwrap_or(len) > pos
                })
                .unwrap_or(b.children.len())
        };
        base.get_mut(&mut self.recs)
            .children
            .insert(at, node.clone());
    }
}

/// Which table of types a type is in: parameter and argument types are
/// separate namespaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeTable {
    /// The parameter types, `ptypes`.
    Param,
    /// The argument types, `atypes`.
    Arg,
}

/// Reads one of an item's AncillaryData values.
///
/// # Arguments
///
/// * `ads`    - The item's AncillaryDataSet, if it has one.
/// * `tag`    - The AncillaryData name.
/// * `where_` - What the item is, for error messages.
///
/// # Returns
///
/// The value, without surrounding space, or `None` if it has none.
///
/// # Errors
///
/// Unsupported, if the item has more than one `tag`.
pub fn ancillary_str(
    ads: Option<&x::AncillaryDataSetType>,
    tag: &str,
    where_: &str,
) -> Result<Option<String>> {
    let tags: Vec<&x::AncillaryDataType> = ads
        .map(|a| a.ancillary_data.iter().filter(|d| d.name == tag).collect())
        .unwrap_or_default();
    match tags.len() {
        0 => Ok(None),
        1 => Ok(Some(tags[0].value.trim().to_string())),
        _ => invalid(format!("{where_}: more than one {tag}")),
    }
}

/// Reads one of an item's AncillaryData values as an integer.
///
/// # Arguments
///
/// * `ads`    - The item's AncillaryDataSet, if it has one.
/// * `tag`    - The AncillaryData name.
/// * `where_` - What the item is, for error messages.
///
/// # Returns
///
/// The value, or `None` if it has none.
///
/// # Errors
///
/// Unsupported, if there is more than one `tag` or it isn't an integer.
pub fn ancillary_int(
    ads: Option<&x::AncillaryDataSetType>,
    tag: &str,
    where_: &str,
) -> Result<Option<i64>> {
    match ancillary_str(ads, tag, where_)? {
        None => Ok(None),
        Some(v) => match crate::pyparse::int(&v) {
            Some(n) => Ok(Some(n)),
            None => invalid(format!(
                "{where_}: {tag} {} is not an integer",
                repr(&v)
            )),
        },
    }
}

/// A container's BinaryEncoding, if it has one: all that the checks,
/// sizes and transforms of a container, of telemetry or a command, need.
pub type Bin<'b> = Option<&'b x::ContainerBinaryDataEncodingType>;

/// The parser: the definitions of a mission's documents, indexed by

/// key, and what compiling them has made so far.
pub struct Compiler<'a> {
    /// The root SpaceSystem of each document.
    pub roots: Vec<&'a x::SpaceSystemType>,
    /// Whether `compile` leaves out what it can't compile.
    pub skip_unsupported: bool,
    /// The dialect of XTCE the documents follow, or `None`.
    pub dialect: Option<String>,
    /// How what XTCE leaves open is resolved.
    pub resolve: crate::resolve::Resolutions,
    /// The parameter types: each one's SpaceSystem and definition.
    pub ptypes: Table<(Key, XType)>,
    /// The parameters.
    pub params: Table<(Key, &'a x::ParameterType)>,
    /// The argument types.
    pub atypes: Table<(Key, XType)>,
    /// The sequence containers.
    pub containers: Table<(Key, &'a x::SequenceContainerType)>,
    /// The messages.
    pub messages: Table<(Key, &'a x::MessageType)>,
    /// The algorithms.
    pub algorithms: Table<(Key, &'a x::AlgorithmSetChoice)>,
    /// The streams.
    pub streams: Table<(Key, &'a x::StreamSetChoice)>,
    /// The services.
    pub services: Table<(Key, &'a x::ServiceType)>,
    /// The hooks for the custom algorithms used, by (kind, name).
    pub hooks: HashMap<(String, String), Shared<Hook>>,
    /// The order the hooks were made in.
    pub hook_order: Vec<Shared<Hook>>,
    /// The meta-commands.
    pub mcs: Table<(Key, &'a x::MetaCommandType)>,
    /// What the documents allow that generated code can only guess at, a
    /// warning each, once, in the order found.
    pub warnings: Vec<String>,
    /// Errors in the documents that `compile` refuses whatever
    /// `skip_unsupported` says, in the order found.
    pub invalid: Vec<String>,
    /// Each CommandContainer's meta-command.
    pub mc_containers: HashMap<Key, Key>,
    /// The containers a CommandContainer may include or extend: those of
    /// CommandContainerSets, then telemetry's.
    pub tc_containers: Table<(Key, &'a x::SequenceContainerType)>,
    /// The types compiled so far.
    pub vtypes: HashMap<(TypeTable, Key), Arc<VType>>,
    /// The last number given to a Local.
    pub ids: i64,
    /// The aggregates being compiled, to find cycles.
    pub aggregating: HashSet<(TypeTable, Key)>,
    /// Each document's name and lines, in the order of `roots`, for
    /// saying where in it something is; none, to say nothing of where.
    pub sources: Vec<SourceDocument>,
    /// Where each node that failed is, as [`Compiler::place`] gives it,
    /// by the node's index.
    pub node_at: HashMap<usize, String>,
    /// The most bits a field whose size another value gives may take.
    pub max_field_bits: i64,
    /// The nodes compiled so far, by key (a message's after `message`).
    pub nodes: Table<Shared<Node>>,
    /// The nodes in the order they were finished.
    pub order: Vec<Shared<Node>>,
    /// The ids of the Locals `check_rest` has seen.
    pub tailed: HashSet<i64>,
    /// The ids of the Locals of parameters split into segments, which may
    /// not hold a checksum.
    pub segmented: HashSet<i64>,
    /// The aggregate of each repeated container compiled so far.
    pub ctypes: HashMap<Key, Arc<VType>>,
    /// The ErrorDetectCorrect of the containers included in the node being
    /// compiled.
    pub included_checks: Vec<Included<'a>>,
    /// The records of the model being built, which its handles are
    /// indices into.
    pub recs: crate::model::Records,
    /// Each node's own container and its SpaceSystem, whose checks cover
    /// the packet, by the node's address; `None` for one whose checks are
    /// in its Transform.
    pub node_edc: HashMap<usize, Option<(Bin<'a>, Key)>>,
    /// The containers that others derive from, once found.
    pub derived: Option<HashSet<Key>>,
    /// The ErrorDetectCorrect of the containers each node includes, by
    /// the node's address.
    pub node_included: HashMap<usize, Vec<Included<'a>>>,
    /// The argument assignments of each meta-command compiled, by the
    /// node's address.
    pub node_assign: HashMap<usize, commands::Assign>,
    /// The place in its table of each container and meta-command adopted
    /// by its base, by the node's address.
    pub node_pos: HashMap<usize, usize>,
}

/// The ErrorDetectCorrect of an included container, to compile once the
/// packet is known.
#[derive(Clone)]
pub struct Included<'a> {
    /// The container's BinaryEncoding.
    pub container: Bin<'a>,
    /// The SpaceSystem it is defined in.
    pub path: Key,
    /// The Mark at its start.
    pub start: i64,
    /// The Mark at its end.
    pub end: i64,
    /// The values decoded by its end.
    pub scope: Vec<Shared<crate::model::Local>>,
    /// Its qualified name.
    pub key: String,
}

impl<'a> Compiler<'a> {
    /// Indexes the definitions of a mission's documents.
    ///
    /// # Arguments
    ///
    /// * `roots`            - The root SpaceSystem of each document.
    /// * `skip_unsupported` - Whether `compile` leaves out what it can't
    ///                        compile instead of failing.
    /// * `dialect`          - The dialect the documents follow when they don't
    ///                        say, or `None`.
    ///
    /// # Returns
    ///
    /// The parser, with nothing compiled yet.
    ///
    /// # Errors
    ///
    /// Invalid, if the dialect is unknown, two items or documents have the
    /// same name, or the roots' AncillaryData is invalid or disagrees.
    pub fn new(
        roots: Vec<&'a x::SpaceSystemType>,
        skip_unsupported: bool,
        dialect: Option<&str>,
    ) -> Result<Self> {
        Self::set_up(roots, skip_unsupported, dialect).map_err(|e| match e {
            Error::Invalid(m) => mistakes(&[m.into()]),
            e => e,
        })
    }

    /// Makes a parser for [`Compiler::new`], whose mistakes it lists as
    /// `compile` lists its own.
    ///
    /// # Arguments
    ///
    /// * `roots`            - The root SpaceSystem of each document.
    /// * `skip_unsupported` - Whether `compile` leaves out what it can't
    ///                        compile instead of failing.
    /// * `dialect`          - The dialect the documents follow when they don't
    ///                        say, or `None`.
    ///
    /// # Returns
    ///
    /// The parser, with nothing compiled yet.
    ///
    /// # Errors
    ///
    /// As [`Compiler::new`]'s, a mistake alone.
    fn set_up(
        roots: Vec<&'a x::SpaceSystemType>,
        skip_unsupported: bool,
        dialect: Option<&str>,
    ) -> Result<Self> {
        if let Some(d) = dialect {
            if !DIALECTS.contains(&d) {
                return invalid(format!(
                    "dialect {} is not one of {}",
                    repr(d),
                    DIALECTS.join(", ")
                ));
            }
        }
        let mut c = Compiler {
            roots,
            skip_unsupported,
            dialect: dialect.map(String::from),
            resolve: crate::resolve::Resolutions::default(),
            ptypes: Table::default(),
            params: Table::default(),
            atypes: Table::default(),
            containers: Table::default(),
            messages: Table::default(),
            algorithms: Table::default(),
            streams: Table::default(),
            services: Table::default(),
            hooks: HashMap::new(),
            hook_order: Vec::new(),
            mcs: Table::default(),
            warnings: Vec::new(),
            invalid: Vec::new(),
            mc_containers: HashMap::new(),
            tc_containers: Table::default(),
            vtypes: HashMap::new(),
            ids: 0,
            aggregating: HashSet::new(),
            sources: Vec::new(),
            node_at: HashMap::new(),
            max_field_bits: 0,
            nodes: Table::default(),
            order: Vec::new(),
            tailed: HashSet::new(),
            segmented: HashSet::new(),
            ctypes: HashMap::new(),
            included_checks: Vec::new(),
            recs: crate::model::Records::default(),
            node_edc: HashMap::new(),
            derived: None,
            node_included: HashMap::new(),
            node_assign: HashMap::new(),
            node_pos: HashMap::new(),
        };
        let mut seen = HashSet::new();
        for root in c.roots.clone() {
            if !seen.insert(root.name.clone()) {
                return invalid(format!(
                    "two documents have the root SpaceSystem {}",
                    repr(&root.name)
                ));
            }
            c.index(root, &[])?;
        }
        c.max_field_bits = 8 * c.max_field_bytes()?;
        c.dialect = c.root_dialect(c.dialect.clone())?;
        let tm: Vec<(Key, (Key, &'a x::SequenceContainerType))> = c
            .containers
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for (k, (p, sc)) in tm {
            c.tc_containers.set_default(k, (p, sc));
        }
        Ok(c)
    }

    /// Says where a definition is, as `file: LINE:COLUMN: `, the line and
    /// column of its start tag, as the XML reader's errors give them.
    ///
    /// # Arguments
    ///
    /// * `key` - The definition's key, whose first name is its document's
    ///           root SpaceSystem.
    /// * `at`  - Where its element starts.
    ///
    /// # Returns
    ///
    /// The text, or nothing when it isn't known.
    pub fn place(&self, key: &[String], at: Pos) -> String {
        let doc = self
            .roots
            .iter()
            .position(|r| key.first().is_some_and(|k| *k == r.name));
        let (Some(src), Some(off)) =
            (doc.and_then(|d| self.sources.get(d)), at.offset())
        else {
            return String::new();
        };
        let (line, column) = src.lines.at(off);
        format!("{}: {line}:{column}: ", src.name)
    }

    /// Notes why a node failed: a mistake goes on `invalid`, saying
    /// where the definition is, and `node_at` keeps where it is for the
    /// list of what isn't supported.
    ///
    /// # Arguments
    ///
    /// * `node` - The node.
    /// * `e`    - Why it failed.
    /// * `key`  - The key of its definition.
    /// * `at`   - Where the definition's element starts.
    ///
    /// # Returns
    ///
    /// What the error says, for the node's `error`.
    ///
    /// # Errors
    ///
    /// A Cycle, as it was.
    pub fn node_failed(
        &mut self,
        node: &Shared<crate::model::Node>,
        e: Error,
        key: &[String],
        at: Pos,
    ) -> Result<String> {
        let place = self.place(key, at);
        let m = match e {
            Error::Invalid(m) => {
                let m: String = m.into();
                self.invalid.push(format!("{place}{m}"));
                m
            }
            e => self.caught(e)?,
        };
        self.node_at.insert(node.index(), place);
        Ok(m)
    }

    /// Puts where a definition is before what an error says.
    ///
    /// # Arguments
    ///
    /// * `e`   - The error.
    /// * `key` - The definition's key.
    /// * `at`  - Where its element starts.
    ///
    /// # Returns
    ///
    /// The error, saying where; a Cycle as it was.
    pub fn locate(&self, e: Error, key: &[String], at: Pos) -> Error {
        let place = self.place(key, at);
        match e {
            Error::Unsupported(m) => {
                Error::Unsupported(format!("{place}{m}").into())
            }
            Error::Invalid(m) => Error::Invalid(format!("{place}{m}").into()),
            e => e,
        }
    }

    /// Sorts out an error caught where something the documents name is
    /// compiled: a mistake goes on `invalid`, which `compile` refuses
    /// whatever `skip_unsupported` says, and a loop goes on up.
    ///
    /// # Arguments
    ///
    /// * `e` - The error.
    ///
    /// # Returns
    ///
    /// What a mistake or something unsupported says, for what has it.
    ///
    /// # Errors
    ///
    /// Cycle, for a loop.
    pub fn caught(&mut self, e: Error) -> Result<String> {
        match e {
            Error::Unsupported(m) => Ok(m.into()),
            Error::Invalid(m) => {
                let m: String = m.into();
                self.invalid.push(m.clone());
                Ok(m)
            }
            e @ Error::Cycle(_) => Err(e),
        }
    }

    /// Finds the most bytes a field whose size another value gives may
    /// take on the wire.
    ///
    /// # Returns
    ///
    /// The roots' tcs-xtce.max-field-bytes, which all that give one must
    /// agree on, or the default.
    ///
    /// # Errors
    ///
    /// Unsupported, if a value is out of range or the roots disagree.
    fn max_field_bytes(&self) -> Result<i64> {
        let mut given: Vec<(String, i64)> = Vec::new();
        for root in &self.roots {
            let where_ = format!("SpaceSystem {}", root.name);
            let Some(n) = ancillary_int(
                root.ancillary_data_set.as_ref(),
                MAX_FIELD_TAG,
                &where_,
            )?
            else {
                continue;
            };
            if !(1..=MAX_FIELD_BYTES_LIMIT).contains(&n) {
                return invalid(format!(
                    "SpaceSystem {}: {MAX_FIELD_TAG} {n} is not from 1 to \
                     {MAX_FIELD_BYTES_LIMIT}",
                    root.name
                ));
            }
            given.push((root.name.clone(), n));
        }
        let distinct: HashSet<i64> = given.iter().map(|g| g.1).collect();
        if distinct.len() > 1 {
            let names: Vec<String> =
                given.iter().map(|(k, v)| format!("{k} ({v})")).collect();
            return invalid(format!(
                "the documents' {MAX_FIELD_TAG} differ: {}",
                names.join(", ")
            ));
        }
        Ok(given.first().map(|g| g.1).unwrap_or(MAX_FIELD_BITS / 8))
    }

    /// Finds the dialect of XTCE the documents follow.
    ///
    /// # Arguments
    ///
    /// * `default` - The dialect given to the parser, or `None`.
    ///
    /// # Returns
    ///
    /// The roots' tcs-xtce.dialect, which all that give one must agree on,
    /// and `default` too if given; or `default`.
    ///
    /// # Errors
    ///
    /// Unsupported, if a dialect is unknown or they disagree.
    fn root_dialect(&self, default: Option<String>) -> Result<Option<String>> {
        let mut given: Vec<(String, String)> = Vec::new();
        if let Some(d) = default {
            given.push(("(the dialect given)".into(), d));
        }
        for root in &self.roots {
            let where_ = format!("SpaceSystem {}", root.name);
            let Some(d) = ancillary_str(
                root.ancillary_data_set.as_ref(),
                DIALECT_TAG,
                &where_,
            )?
            else {
                continue;
            };
            if !DIALECTS.contains(&d.as_str()) {
                return invalid(format!(
                    "SpaceSystem {}: {DIALECT_TAG} {} is not one of {}",
                    root.name,
                    repr(&d),
                    DIALECTS.join(", ")
                ));
            }
            // A Python dictionary keeps one entry for each root name.
            match given.iter_mut().find(|g| g.0 == root.name) {
                Some(g) => g.1 = d,
                None => given.push((root.name.clone(), d)),
            }
        }
        let distinct: HashSet<&String> = given.iter().map(|g| &g.1).collect();
        if distinct.len() > 1 {
            let names: Vec<String> =
                given.iter().map(|(k, v)| format!("{k} ({v})")).collect();
            return invalid(format!(
                "the documents' {DIALECT_TAG} differ: {}",
                names.join(", ")
            ));
        }
        Ok(given.into_iter().next().map(|g| g.1))
    }

    /// Records the definitions of a SpaceSystem and those within it in the
    /// parser's tables, by key.
    ///
    /// # Arguments
    ///
    /// * `ss`     - The SpaceSystem.
    /// * `parent` - The key of the SpaceSystem that holds it; empty for a
    ///              document's root.
    ///
    /// # Errors
    ///
    /// Unsupported, if a SpaceSystem other than a root has tcs-xtce
    /// AncillaryData that only roots may have, or two definitions that
    /// XTCE's keys say must have different names have the same one.
    fn index(
        &mut self,
        ss: &'a x::SpaceSystemType,
        parent: &[String],
    ) -> Result<()> {
        let path = child(parent, &ss.name);
        let ads = ss.ancillary_data_set.as_ref();
        if !parent.is_empty()
            && ancillary_int(ads, MAX_FIELD_TAG, &qname(&path))?.is_some()
        {
            return invalid(format!(
                "SpaceSystem {}: {MAX_FIELD_TAG} is only read on a \
                 document's root SpaceSystem",
                qname(&path)
            ));
        }
        if !parent.is_empty()
            && ancillary_str(ads, DIALECT_TAG, &qname(&path))?.is_some()
        {
            return invalid(format!(
                "SpaceSystem {}: {DIALECT_TAG} is only read on a \
                 document's root SpaceSystem",
                qname(&path)
            ));
        }
        // The names each of XTCE's keys has seen in this SpaceSystem.
        let mut names = Names::default();
        if let Some(sset) = &ss.service_set {
            for sv in &sset.service {
                let key = names.unique(&path, "services", &sv.name)?;
                self.services.insert(key, (path.clone(), sv));
            }
        }
        let tm = ss.telemetry_meta_data.as_ref();
        let tc = ss.command_meta_data.as_ref();
        // Each holds parameter types, parameters, algorithms and streams,
        // and whether it is telemetry's.
        type Md<'b> = (
            Option<&'b x::ParameterTypeSetType>,
            Option<&'b x::ParameterSetType>,
            Option<&'b x::AlgorithmSetType>,
            Option<&'b x::StreamSetType>,
            bool,
        );
        let mds: Vec<Md<'a>> = [
            tm.map(|m| {
                (
                    m.parameter_type_set.as_ref(),
                    m.parameter_set.as_ref(),
                    m.algorithm_set.as_ref(),
                    m.stream_set.as_ref(),
                    true,
                )
            }),
            tc.map(|m| {
                (
                    m.parameter_type_set.as_ref(),
                    m.parameter_set.as_ref(),
                    m.algorithm_set.as_ref(),
                    m.stream_set.as_ref(),
                    false,
                )
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        for (pts, ps, als, sts, is_tm) in mds {
            if let Some(als) = als {
                for ch in &als.items {
                    let name = match ch {
                        x::AlgorithmSetChoice::CustomAlgorithm(a) => &a.name,
                        x::AlgorithmSetChoice::MathAlgorithm(a) => &a.name,
                    };
                    let key = names.unique(&path, "algorithms", name)?;
                    self.algorithms.insert(key, (path.clone(), ch));
                }
            }
            if let Some(pts) = pts {
                for ch in &pts.items {
                    let t = XType::P(ch.clone());
                    let key =
                        names.unique(&path, "parameter types", t.name())?;
                    self.ptypes.insert(key, (path.clone(), t));
                }
            }
            if let Some(ps) = ps {
                for ch in &ps.items {
                    if let x::ParameterSetChoice::Parameter(p) = ch {
                        let key = names.unique(&path, "parameters", &p.name)?;
                        self.params.insert(key, (path.clone(), p));
                    }
                }
            }
            if let Some(sts) = sts {
                for ch in &sts.items {
                    let name = match ch {
                        x::StreamSetChoice::FixedFrameStream(s) => &s.name,
                        x::StreamSetChoice::VariableFrameStream(s) => &s.name,
                        x::StreamSetChoice::CustomStream(s) => &s.name,
                    };
                    let key = names.unique(&path, "streams", name)?;
                    if is_tm {
                        self.streams.insert(key, (path.clone(), ch));
                    }
                }
            }
        }
        if let Some(tm) = tm {
            if let Some(ms) = &tm.message_set {
                for m in &ms.message {
                    let key = names.unique(&path, "messages", &m.name)?;
                    self.messages.insert(key, (path.clone(), m));
                }
            }
            if let Some(cs) = &tm.container_set {
                for sc in &cs.sequence_container {
                    let key = names.unique(&path, "containers", &sc.name)?;
                    self.containers.insert(key, (path.clone(), sc));
                }
            }
        }
        if let Some(tc) = tc {
            if let Some(ats) = &tc.argument_type_set {
                for ch in &ats.items {
                    let t = XType::A(ch.clone());
                    let key =
                        names.unique(&path, "argument types", t.name())?;
                    self.atypes.insert(key, (path.clone(), t));
                }
            }
            if let Some(ccs) = &tc.command_container_set {
                for c in &ccs.command_container {
                    let key = names.unique(&path, "containers", &c.name)?;
                    self.tc_containers.insert(key, (path.clone(), c));
                }
            }
            if let Some(mcs) = &tc.meta_command_set {
                for ch in &mcs.items {
                    let mc = match ch {
                        x::MetaCommandSetChoice::MetaCommand(mc) => mc,
                        x::MetaCommandSetChoice::BlockMetaCommand(b) => {
                            names.unique(
                                &path,
                                "block meta-commands",
                                &b.name,
                            )?;
                            self.warn(format!(
                                "SpaceSystem {}: BlockMetaCommand {} is \
                                 ignored",
                                qname(&path),
                                b.name
                            ));
                            continue;
                        }
                        x::MetaCommandSetChoice::MetaCommandRef(r) => {
                            self.warn(format!(
                                "SpaceSystem {}: MetaCommandRef {r} is ignored",
                                qname(&path)
                            ));
                            continue;
                        }
                    };
                    let key = names.unique(&path, "meta-commands", &mc.name)?;
                    // What changes none of its bits, in the schema's order.
                    let ignored = [
                        (
                            mc.transmission_constraint_list.is_some(),
                            "TransmissionConstraintList",
                        ),
                        (
                            mc.default_significance.is_some(),
                            "DefaultSignificance",
                        ),
                        (
                            mc.context_significance_list.is_some(),
                            "ContextSignificanceList",
                        ),
                        (mc.interlock.is_some(), "Interlock"),
                        (mc.verifier_set.is_some(), "VerifierSet"),
                        (
                            mc.parameter_to_set_list.is_some(),
                            "ParameterToSetList",
                        ),
                        (
                            mc.parameters_to_suspend_alarms_on_set.is_some(),
                            "ParametersToSuspendAlarmsOnSet",
                        ),
                    ];
                    for (has, tag) in ignored {
                        if has {
                            self.warn(format!(
                                "meta-command {}: its {tag} is ignored",
                                qname(&key)
                            ));
                        }
                    }
                    let mut seen = HashSet::new();
                    for a in
                        mc.argument_list.iter().flat_map(|l| l.argument.iter())
                    {
                        if !seen.insert(a.name.as_str()) {
                            return invalid(format!(
                                "meta-command {}: two arguments are named {}",
                                qname(&key),
                                repr(&a.name)
                            ));
                        }
                    }
                    self.mcs.insert(key.clone(), (path.clone(), mc));
                    if let Some(cc) = &mc.command_container {
                        self.mc_containers.insert(child(&path, &cc.name), key);
                    }
                }
            }
        }
        for sub in &ss.space_system {
            self.index(sub, &path)?;
        }
        Ok(())
    }

    /// Resolves an XTCE name reference relative to a SpaceSystem.
    ///
    /// Absolute paths start with `/` and the name of a document's root.
    /// Relative paths may use `.` and `..`. An unqualified name, or a
    /// relative path that doesn't start with `.` or `..`, is looked up from
    /// `cur` and then from each enclosing SpaceSystem, as Yamcs does.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `cur`  - The key of the SpaceSystem it is written in.
    /// * `has`  - Says whether a key names one of what it names.
    /// * `what` - What it names, for error messages.
    ///
    /// # Returns
    ///
    /// The key of the definition it names.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names nothing.
    pub fn resolve(
        &self,
        ref_: &str,
        cur: &[String],
        has: &dyn Fn(&[String]) -> bool,
        what: &str,
    ) -> Result<Key> {
        let r = ref_.trim();
        let upward_names = self.resolve.get("name-scope") == "upward";
        let upward_paths = self.resolve.get("name-path") == "yamcs";
        for key in candidates_with(r, cur, upward_names, upward_paths) {
            if has(&key) {
                return Ok(key);
            }
        }
        invalid(format!(
            "unresolved {what} reference {} in {}",
            repr(r),
            qname(cur)
        ))
    }

    /// Resolves a reference to a type.
    ///
    /// # Arguments
    ///
    /// * `ref_`  - The reference.
    /// * `cur`   - The key of the SpaceSystem it is written in.
    /// * `table` - The table of types it names one of.
    /// * `what`  - What it names, for error messages.
    ///
    /// # Returns
    ///
    /// The type's key.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names no type.
    pub fn resolve_type(
        &self,
        ref_: &str,
        cur: &[String],
        table: TypeTable,
        what: &str,
    ) -> Result<Key> {
        let t = self.types(table);
        self.resolve(ref_, cur, &|k| t.contains(k), what)
    }

    /// Gives a table of types.
    ///
    /// # Arguments
    ///
    /// * `table` - Which.
    ///
    /// # Returns
    ///
    /// The table.
    pub fn types(&self, table: TypeTable) -> &Table<(Key, XType)> {
        match table {
            TypeTable::Param => &self.ptypes,
            TypeTable::Arg => &self.atypes,
        }
    }

    /// Resolves a reference to a parameter, or to a member or element of
    /// one. In the Yamcs dialect a path that names no parameter may end in
    /// member names after `/`, as Yamcs allows.
    ///
    /// # Arguments
    ///
    /// * `ref_` - The reference.
    /// * `cur`  - The key of the SpaceSystem it is written in.
    ///
    /// # Returns
    ///
    /// The parameter's key and the member steps.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names no parameter.
    pub fn param_ref(
        &self,
        ref_: &str,
        cur: &[String],
    ) -> Result<(Key, Vec<crate::model::Step>)> {
        let (base, members) = types::member_path(ref_)?;
        let params = |k: &[String]| self.params.contains(k);
        match self.resolve(&base, cur, &params, "parameter") {
            Ok(k) => Ok((k, members)),
            Err(e) => {
                if self.dialect.as_deref() != Some("yamcs")
                    || !members.is_empty()
                {
                    return Err(e);
                }
                let parts: Vec<&str> = base.split('/').collect();
                for i in (1..parts.len()).rev() {
                    let head = parts[..i].join("/");
                    let steps = &parts[i..];
                    if head.trim_matches('/').is_empty()
                        || !steps.iter().all(|p| types::is_member_name(p))
                    {
                        continue;
                    }
                    if let Ok(key) =
                        self.resolve(&head, cur, &params, "parameter")
                    {
                        return Ok((
                            key,
                            steps
                                .iter()
                                .map(|s| {
                                    crate::model::Step::Name(s.to_string())
                                })
                                .collect(),
                        ));
                    }
                }
                Err(e)
            }
        }
    }

    /// Gives the next number for a Local.
    ///
    /// # Returns
    ///
    /// The number.
    pub fn next_id(&mut self) -> i64 {
        self.ids += 1;
        self.ids
    }

    /// Gets the hook for a custom algorithm, making it the first time.
    ///
    /// # Arguments
    ///
    /// * `kind`    - What it computes, such as `checksum`.
    /// * `name`    - The algorithm's qualified name.
    /// * `outputs` - How many values it gives, for an `algorithm`.
    ///
    /// # Returns
    ///
    /// The one hook for `kind` and `name`.
    pub fn hook(
        &mut self,
        kind: &str,
        name: &str,
        outputs: i64,
    ) -> Shared<Hook> {
        let k = (kind.to_string(), name.to_string());
        if let Some(h) = self.hooks.get(&k) {
            return h.clone();
        }
        let h = Shared::new(
            &mut self.recs,
            Hook {
                kind: kind.into(),
                name: name.into(),
                ident: String::new(),
                outputs,
            },
        );
        self.hooks.insert(k, h.clone());
        self.hook_order.push(h.clone());
        h
    }

    /// Notes a warning, once however often it is found.
    ///
    /// # Arguments
    ///
    /// * `message` - What to say.
    pub fn warn(&mut self, message: String) {
        if !self.warnings.contains(&message) {
            self.warnings.push(message);
        }
    }
}

/// Compiles the mission whose definitions are in several documents, as
/// the Python's `compile_documents` does.
///
/// # Arguments
///
/// * `roots`            - The root SpaceSystem of each document, in the order
///                        given.
/// * `skip_unsupported` - Whether to leave out what can't be compiled instead
///                        of failing.
/// * `dialect`          - The dialect of XTCE they follow when they don't say,
///                        or `None`.
/// * `resolve`          - How to resolve what XTCE leaves open.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Unsupported, for what can't be compiled unless `skip_unsupported`;
/// Cycle, for a loop in the documents, always.
pub fn compile_documents(
    roots: Vec<&x::SpaceSystemType>,
    skip_unsupported: bool,
    dialect: Option<&str>,
    resolve: crate::resolve::Resolutions,
) -> Result<crate::model::Mission> {
    let mut c = Compiler::new(roots, skip_unsupported, dialect)?;
    c.resolve = resolve;
    c.compile()
}

/// A document the parser reads, as messages name it.
#[derive(Debug, Clone, Default)]
pub struct SourceDocument {
    /// Its name, such as its file's.
    pub name: String,
    /// Where each of its lines starts.
    pub lines: Lines,
}

impl SourceDocument {
    /// Describes a document for messages.
    ///
    /// # Arguments
    ///
    /// * `name` - Its name, such as its file's.
    /// * `text` - Its text, as it was read.
    ///
    /// # Returns
    ///
    /// The description.
    pub fn new(name: &str, text: &[u8]) -> SourceDocument {
        SourceDocument {
            name: name.to_string(),
            lines: Lines::new(&String::from_utf8_lossy(text)),
        }
    }
}

/// Makes the error that refuses mistakes in the documents, listing each
/// once, in the order found.
///
/// # Arguments
///
/// * `errors` - What each says.
///
/// # Returns
///
/// The error.
pub fn mistakes(errors: &[String]) -> Error {
    let mut seen = HashSet::new();
    let errors: Vec<&str> = errors
        .iter()
        .map(String::as_str)
        .filter(|e| seen.insert(*e))
        .collect();
    Error::Invalid(
        format!("errors in the XTCE documents:\n  {}", errors.join("\n  "))
            .into(),
    )
}
