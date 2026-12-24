//! What a mission's documents say of their items beyond how they are laid
//! out: a SpaceSystem's Header classification, systemType and assetType;
//! the AncillaryData of any named item; a parameter's
//! ParameterProperties; an algorithm's thread and AlgorithmText; and, kept
//! with each type beside its Units, an integer type's own sizeInBits and
//! a string type's characterWidth.
//!
//! Each is resolved when the mission is read -- the schemas' defaults
//! filled in, a type's inheritance from its base type done -- and kept in
//! tables, so asking allocates nothing. Looking an item up by path, like
//! every other lookup, is done while setting up and may allocate.

use std::collections::HashMap;

use super::{qname, LookupError, Mission, SlotId, SpaceSystemId};
use crate::compile::xtype::XType;
use crate::compile::{child, Compiler, TypeTable};
use crate::generated as x;
use crate::model::{
    AlgorithmInfo, AncillaryData, CharacterWidth, CharacterWidthError,
    ItemKind, Key, ParameterProperties, SpaceSystemInfo,
};
use crate::SpaceSystemType;

/// A named item of a mission's documents, as [`Mission::item`] gives it
/// out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId {
    /// The mission's number.
    mission: u64,
    /// The item's place in the mission's list of items.
    index: usize,
}

/// What the documents say of one named item, resolved.
#[derive(Debug, Clone)]
struct Item {
    /// Its kind.
    kind: ItemKind,
    /// Its absolute path, such as `/Sat/Temperature`.
    path: String,
    /// The AncillaryData of its AncillaryDataSet, in document order; for a
    /// type, a container or a meta-command, as inherited: its own, then
    /// each base's, nearest first.
    ancillary: Vec<AncillaryData>,
    /// A parameter's ParameterProperties, where it gives them.
    parameter: Option<ParameterProperties>,
    /// An algorithm's thread and AlgorithmText.
    algorithm: Option<AlgorithmInfo>,
}

/// The resolved metadata of a mission.
#[derive(Debug, Clone, Default)]
pub struct Metadata {
    /// What each SpaceSystem says of itself, by its place in the
    /// mission's list of SpaceSystems; `None` for the top, which is no
    /// SpaceSystem of the documents.
    spaces: Vec<Option<SpaceSystemInfo>>,
    /// The named items.
    items: Vec<Item>,
    /// Each item's place in `items`, by its kind and key; a name a
    /// MetaCommandRef or a ParameterRef gives an item in another
    /// SpaceSystem is a key of the item it names too.
    by_key: HashMap<(ItemKind, Key), usize>,
}

/// What one container of a chain of BaseContainers gives: the key of the
/// SpaceSystem it is in, its AncillaryDataSet and its BaseContainer.
type ContainerLink<'a> = (
    Key,
    Option<&'a x::AncillaryDataSetType>,
    Option<&'a x::BaseContainerType>,
);

/// Finds a container a BaseContainer may name: one of telemetry, one of
/// a CommandContainerSet, or a meta-command's CommandContainer.
///
/// # Arguments
///
/// * `c`   - The parser, with its tables.
/// * `key` - The container's key.
///
/// # Returns
///
/// What it gives, or `None` if no container has the key.
fn container_link<'a>(
    c: &Compiler<'a>,
    key: &Key,
) -> Option<ContainerLink<'a>> {
    let sc = c.containers.get(key).or_else(|| c.tc_containers.get(key));
    if let Some((path, sc)) = sc {
        let sc: &'a x::SequenceContainerType = sc;
        return Some((
            path.clone(),
            sc.ancillary_data_set.as_ref(),
            sc.base_container.as_ref(),
        ));
    }
    let (path, mc) = c.mcs.get(c.mc_containers.get(key)?)?;
    let mc: &'a x::MetaCommandType = mc;
    let cc = mc.command_container.as_ref()?;
    Some((
        path.clone(),
        cc.ancillary_data_set.as_ref(),
        cc.base_container.as_ref(),
    ))
}

/// Gives the AncillaryData a container inherits through its chain of
/// BaseContainers: each base's own, nearest first, as the Green Book's
/// Table 4-19 prefixes a child's content to its parent's (incomplete
/// 33).
///
/// # Arguments
///
/// * `c`    - The parser, with its tables.
/// * `key`  - The container's own key.
/// * `base` - Its BaseContainer, if it has one.
/// * `path` - The key of the SpaceSystem it is in, which a relative
///            reference starts from.
///
/// # Returns
///
/// The AncillaryData, in that order. Reading the documents has refused
/// a reference that names nothing and a loop of BaseContainers before
/// this is asked, so neither stops it here.
fn base_containers_ancillary<'a>(
    c: &Compiler<'a>,
    key: &Key,
    mut base: Option<&'a x::BaseContainerType>,
    mut path: Key,
) -> Vec<AncillaryData> {
    let mut out = Vec::new();
    let mut seen = vec![key.clone()];
    while let Some(b) = base {
        let Ok(k) = c.any_container_key(&b.container_ref, &path) else {
            break;
        };
        if seen.contains(&k) {
            break;
        }
        let Some((p, set, next)) = container_link(c, &k) else {
            break;
        };
        out.extend(AncillaryData::all_of(set));
        seen.push(k);
        (base, path) = (next, p);
    }
    out
}

/// Gives the AncillaryData a meta-command inherits through its chain of
/// BaseMetaCommands: each base's own, nearest first, as the Green Book's
/// Table 4-20 prefixes a child's content to its parent's (incomplete
/// 33).
///
/// # Arguments
///
/// * `c`   - The parser, with its tables.
/// * `key` - The meta-command's own key.
///
/// # Returns
///
/// The AncillaryData, in that order. Reading the documents has refused
/// a reference that names nothing and a loop of BaseMetaCommands before
/// this is asked, so neither stops it here.
fn base_meta_commands_ancillary(
    c: &Compiler<'_>,
    key: &Key,
) -> Vec<AncillaryData> {
    let mut out = Vec::new();
    let mut seen = vec![key.clone()];
    let mut at = c.mcs.get(key).cloned();
    while let Some((path, mc)) = at {
        let Some(b) = &mc.base_meta_command else {
            break;
        };
        let Ok(k) = c.mc_key(&b.meta_command_ref, &path) else {
            break;
        };
        if seen.contains(&k) {
            break;
        }
        at = c.mcs.get(&k).cloned();
        if let Some((_, base)) = &at {
            out.extend(AncillaryData::all_of(base.ancillary_data_set.as_ref()));
        }
        seen.push(k);
    }
    out
}

/// Gives a type's AncillaryDataSet, for every kind of type.
///
/// # Arguments
///
/// * `t` - The type.
///
/// # Returns
///
/// It, if the type has one.
fn type_ancillary(t: &XType) -> Option<&x::AncillaryDataSetType> {
    use crate::compile::xtype::XRef;
    use x::ArgumentTypeSetChoice as A;
    use x::ParameterTypeSetChoice as P;
    match t.view() {
        XRef::P(P::ArrayParameterType(t)) => t.ancillary_data_set.as_ref(),
        XRef::P(P::AggregateParameterType(t)) => t.ancillary_data_set.as_ref(),
        XRef::A(A::ArrayArgumentType(t)) => t.ancillary_data_set.as_ref(),
        XRef::A(A::AggregateArgumentType(t)) => t.ancillary_data_set.as_ref(),
        _ => t.ancillary_data_set(),
    }
}

/// Gives a stream's AncillaryDataSet.
///
/// # Arguments
///
/// * `s` - The stream.
///
/// # Returns
///
/// It, if the stream has one.
fn stream_ancillary(
    s: &x::StreamSetChoice,
) -> Option<&x::AncillaryDataSetType> {
    match s {
        x::StreamSetChoice::FixedFrameStream(s) => {
            s.ancillary_data_set.as_ref()
        }
        x::StreamSetChoice::VariableFrameStream(s) => {
            s.ancillary_data_set.as_ref()
        }
        x::StreamSetChoice::CustomStream(s) => s.ancillary_data_set.as_ref(),
    }
}

/// Gives an algorithm's AncillaryDataSet.
///
/// # Arguments
///
/// * `a` - The algorithm.
///
/// # Returns
///
/// It, if the algorithm has one.
fn algorithm_ancillary(
    a: &x::AlgorithmSetChoice,
) -> Option<&x::AncillaryDataSetType> {
    match a {
        x::AlgorithmSetChoice::CustomAlgorithm(a) => {
            a.ancillary_data_set.as_ref()
        }
        x::AlgorithmSetChoice::MathAlgorithm(a) => {
            a.ancillary_data_set.as_ref()
        }
    }
}

/// Adds the SpaceSystems' items to a list, a SpaceSystem and those it
/// holds, each once.
///
/// # Arguments
///
/// * `ss`   - The SpaceSystem.
/// * `path` - The key of the SpaceSystem it is in.
/// * `out`  - The list: each SpaceSystem's key and definition.
fn add_space_items<'a>(
    ss: &'a SpaceSystemType,
    path: &[String],
    out: &mut Vec<(Key, &'a SpaceSystemType)>,
) {
    let key = child(path, &ss.name);
    if !out.iter().any(|(k, _)| *k == key) {
        out.push((key.clone(), ss));
    }
    for c in &ss.space_system {
        add_space_items(c, &key, out);
    }
}

impl Metadata {
    /// Resolves the metadata of a mission's documents.
    ///
    /// # Arguments
    ///
    /// * `c`      - The parser that compiled them, with its tables and
    ///              each document's root SpaceSystem.
    /// * `spaces` - The key of each SpaceSystem, as the mission lists
    ///              them, the top (empty) first.
    ///
    /// # Returns
    ///
    /// The metadata.
    pub fn new(c: &mut Compiler<'_>, spaces: &[Key]) -> Metadata {
        let mut m = Metadata::default();
        let mut systems = Vec::new();
        for r in c.roots.clone() {
            add_space_items(r, &[], &mut systems);
        }
        m.spaces = spaces
            .iter()
            .map(|k| {
                systems
                    .iter()
                    .find(|(sk, _)| sk == k)
                    .map(|(_, ss)| SpaceSystemInfo::from_xtce(ss))
            })
            .collect();
        for (k, ss) in &systems {
            m.add(ItemKind::SpaceSystem, k, ss.ancillary_data_set.as_ref());
        }
        for (table, kind) in [
            (TypeTable::Param, ItemKind::ParameterType),
            (TypeTable::Arg, ItemKind::ArgumentType),
        ] {
            for key in c.types(table).keys().to_vec() {
                // As inherited from its base type, as its Units are; one
                // whose inheritance can't be worked out has its own.
                let t = match c.inherited(&key, table, &[]) {
                    Ok(t) => t,
                    Err(_) => c.types(table).get(&key).unwrap().1.clone(),
                };
                m.add(kind, &key, type_ancillary(&t));
                for mb in t.member_list().iter().flat_map(|l| &l.member) {
                    m.add(
                        ItemKind::Member,
                        &child(&key, &mb.name),
                        mb.ancillary_data_set.as_ref(),
                    );
                }
            }
        }
        for (k, (_, p)) in c.params.iter() {
            let i =
                m.add(ItemKind::Parameter, k, p.ancillary_data_set.as_ref());
            m.items[i].parameter = p
                .parameter_properties
                .as_ref()
                .map(ParameterProperties::from_xtce);
        }
        for (name, to) in &c.param_imports {
            if let Some(&i) = m.by_key.get(&(ItemKind::Parameter, to.clone())) {
                m.by_key.insert((ItemKind::Parameter, name.clone()), i);
            }
        }
        for (k, (path, sc)) in c.containers.iter() {
            let sc: &x::SequenceContainerType = sc;
            let i =
                m.add(ItemKind::Container, k, sc.ancillary_data_set.as_ref());
            let inherited = base_containers_ancillary(
                c,
                k,
                sc.base_container.as_ref(),
                path.clone(),
            );
            m.items[i].ancillary.extend(inherited);
        }
        for (k, (path, sc)) in c.tc_containers.iter() {
            let telemetry = c
                .containers
                .get(k)
                .is_some_and(|(_, t)| std::ptr::eq(*t, *sc));
            if !telemetry {
                let sc: &x::SequenceContainerType = sc;
                let i = m.add(
                    ItemKind::CommandContainer,
                    k,
                    sc.ancillary_data_set.as_ref(),
                );
                let inherited = base_containers_ancillary(
                    c,
                    k,
                    sc.base_container.as_ref(),
                    path.clone(),
                );
                m.items[i].ancillary.extend(inherited);
            }
        }
        for (k, (_, mc)) in c.mcs.iter() {
            let i =
                m.add(ItemKind::MetaCommand, k, mc.ancillary_data_set.as_ref());
            m.items[i]
                .ancillary
                .extend(base_meta_commands_ancillary(c, k));
            for a in mc.argument_list.iter().flat_map(|l| &l.argument) {
                m.add(
                    ItemKind::Argument,
                    &child(k, &a.name),
                    a.ancillary_data_set.as_ref(),
                );
            }
        }
        for (name, to) in &c.mc_imports {
            if let Some(&i) = m.by_key.get(&(ItemKind::MetaCommand, to.clone()))
            {
                m.by_key.insert((ItemKind::MetaCommand, name.clone()), i);
            }
        }
        for (k, (_, b)) in c.blocks.iter() {
            m.add(ItemKind::BlockMetaCommand, k, b.ancillary_data_set.as_ref());
        }
        for (k, (_, a)) in c.algorithms.iter() {
            let i = m.add(ItemKind::Algorithm, k, algorithm_ancillary(a));
            m.items[i].algorithm = Some(AlgorithmInfo::from_xtce(a));
        }
        for (k, (_, s)) in c.streams.iter() {
            m.add(ItemKind::Stream, k, stream_ancillary(s));
        }
        for (k, (_, s)) in c.services.iter() {
            m.add(ItemKind::Service, k, s.ancillary_data_set.as_ref());
        }
        for (k, (_, s)) in c.messages.iter() {
            m.add(ItemKind::Message, k, s.ancillary_data_set.as_ref());
        }
        m
    }

    /// Adds an item, once: a second definition with the same kind and
    /// key, which reading the documents refuses, is left out.
    ///
    /// # Arguments
    ///
    /// * `kind` - Its kind.
    /// * `key`  - Its key.
    /// * `set`  - Its AncillaryDataSet, if it has one.
    ///
    /// # Returns
    ///
    /// Its place in the list.
    fn add(
        &mut self,
        kind: ItemKind,
        key: &Key,
        set: Option<&x::AncillaryDataSetType>,
    ) -> usize {
        if let Some(&i) = self.by_key.get(&(kind, key.clone())) {
            return i;
        }
        self.items.push(Item {
            kind,
            path: qname(key),
            ancillary: AncillaryData::all_of(set),
            parameter: None,
            algorithm: None,
        });
        let i = self.items.len() - 1;
        self.by_key.insert((kind, key.clone()), i);
        i
    }
}

impl Mission {
    /// Looks a named item up from a base, as the other lookups do: by its
    /// absolute path, or one relative to the base. An argument's path is
    /// its meta-command's followed by its name, and a member's its
    /// aggregate type's followed by its name.
    ///
    /// # Arguments
    ///
    /// * `base` - The SpaceSystem a relative path starts from.
    /// * `kind` - What kind of item it is.
    /// * `path` - The item's path.
    ///
    /// # Returns
    ///
    /// Its handle.
    ///
    /// # Errors
    ///
    /// A LookupError, if no item of the kind has the path, or the base is
    /// another mission's.
    pub fn item(
        &self,
        base: SpaceSystemId,
        kind: ItemKind,
        path: &str,
    ) -> Result<ItemId, LookupError> {
        let what = kind.what();
        let b = self.base(base, what, path)?;
        let index = self.find(b, path, what, |k| {
            self.meta.by_key.get(&(kind, k.clone())).copied()
        })?;
        Ok(ItemId {
            mission: self.id,
            index,
        })
    }

    /// Finds an item's record.
    ///
    /// # Arguments
    ///
    /// * `item` - The item's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The record.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    fn item_data(&self, item: ItemId) -> &Item {
        assert_eq!(item.mission, self.id, "an ItemId of another mission");
        &self.meta.items[item.index]
    }

    /// Gives an item's kind.
    ///
    /// # Arguments
    ///
    /// * `item` - The item's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// Its kind.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn item_kind(&self, item: ItemId) -> ItemKind {
        self.item_data(item).kind
    }

    /// Gives an item's absolute path.
    ///
    /// # Arguments
    ///
    /// * `item` - The item's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// Its path, such as `/Sat/Temperature`, kept since the mission was
    /// read, so nothing is allocated.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn path_of_item(&self, item: ItemId) -> &str {
        &self.item_data(item).path
    }

    /// Gives the AncillaryData of an item's AncillaryDataSet, in
    /// document order, each with the schemas' default `mimeType`,
    /// `text/plain`, where it leaves it out. A type's are as inherited
    /// from its base type: its own, then its base type's, as
    /// `--resolve-open base-type-merge` reads a type (contradictory 9). A
    /// container's, command container's or meta-command's are its own,
    /// then each base's, nearest first, as the Green Book's Tables 4-19
    /// and 4-20 have them (incomplete 33); entries of the same name are
    /// all kept. Any other item's are its own.
    ///
    /// # Arguments
    ///
    /// * `item` - The item's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The AncillaryData; none for an item with no AncillaryDataSet.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn ancillary_data(&self, item: ItemId) -> &[AncillaryData] {
        &self.item_data(item).ancillary
    }

    /// Gives a parameter's ParameterProperties, with the schemas'
    /// defaults for the attributes left out: readOnly false and
    /// persistence true.
    ///
    /// # Arguments
    ///
    /// * `item` - The item's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The properties; `None` for a parameter that gives no
    /// ParameterProperties, to which the defaults belong, and for an item
    /// that isn't a parameter.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn parameter_properties(
        &self,
        item: ItemId,
    ) -> Option<&ParameterProperties> {
        self.item_data(item).parameter.as_ref()
    }

    /// Gives an algorithm's thread and AlgorithmText, with the schemas'
    /// defaults: thread false, and an AlgorithmText's language `pseudo`.
    ///
    /// # Arguments
    ///
    /// * `item` - The item's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The information; `None` for an item that isn't an algorithm.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn algorithm_info(&self, item: ItemId) -> Option<&AlgorithmInfo> {
        self.item_data(item).algorithm.as_ref()
    }

    /// Gives what a SpaceSystem says of itself: its Header's
    /// classification and its systemType and assetType, with the XTCE
    /// 1.3 schema's defaults for those left out.
    ///
    /// # Arguments
    ///
    /// * `ss` - The SpaceSystem's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The information; `None` for the top, which is no SpaceSystem of
    /// the documents.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn space_system_info(
        &self,
        ss: SpaceSystemId,
    ) -> Option<&SpaceSystemInfo> {
        assert_eq!(ss.mission, self.id, "a SpaceSystemId of another mission");
        self.meta.spaces[ss.index].as_ref()
    }

    /// Gives the own `sizeInBits` of the integer type of a slot -- for a
    /// parameter or argument its type's, for a member or element its own
    /// type's -- as inherited from its base type, with the schemas'
    /// default, 32, where it is left out. It is the type's size, kept
    /// apart from its encoding's.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The size; `None` where the slot's type isn't an integer type.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn integer_size_in_bits(&self, slot: SlotId) -> Option<i64> {
        assert_eq!(slot.mission, self.id, "a SlotId of another mission");
        self.types[self.slot_type_index[slot.index]].size_in_bits
    }

    /// Gives the `characterWidth` of the string type of a slot -- for a
    /// parameter or argument its type's, for a member or element its own
    /// type's -- as inherited from its base type. Where the type gives
    /// none, it holds every character of Unicode, as the Green Book says
    /// (660.1-G-2, 4.3.2.4.2.5; incomplete 32), and that is reported.
    /// Nothing is allocated.
    ///
    /// # Arguments
    ///
    /// * `slot` - The slot's handle, which must be this mission's.
    ///
    /// # Returns
    ///
    /// The width.
    ///
    /// # Errors
    ///
    /// [`CharacterWidthError::NotString`] where the slot's type isn't a
    /// string type.
    ///
    /// # Panics
    ///
    /// If the handle is another mission's.
    pub fn character_width(
        &self,
        slot: SlotId,
    ) -> Result<CharacterWidth, CharacterWidthError> {
        assert_eq!(slot.mission, self.id, "a SlotId of another mission");
        match self.types[self.slot_type_index[slot.index]].character_width {
            None => Err(CharacterWidthError::NotString),
            Some(Some(bits)) => Ok(CharacterWidth::Bits(bits)),
            Some(None) => Ok(CharacterWidth::Unicode),
        }
    }

    /// Gives a handle as numbers (see [`Mission::space_system_raw`]).
    ///
    /// # Arguments
    ///
    /// * `h` - The handle.
    ///
    /// # Returns
    ///
    /// Its mission's number and its place.
    pub fn item_raw(h: ItemId) -> (u64, usize) {
        (h.mission, h.index)
    }

    /// Makes a handle of this mission from numbers, checking them.
    ///
    /// # Arguments
    ///
    /// * `mission` - Its mission's number.
    /// * `index`   - Its place.
    ///
    /// # Returns
    ///
    /// The handle, or `None` if the numbers aren't one of this mission's.
    pub fn item_from_raw(&self, mission: u64, index: usize) -> Option<ItemId> {
        (mission == self.id && index < self.meta.items.len())
            .then_some(ItemId { mission, index })
    }
}
