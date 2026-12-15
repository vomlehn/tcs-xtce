//! Judges what a MetaCommandRef imports, which XTCE leaves undefined
//! (undefined 61): a second name for the meta-command, which is compiled
//! once, where it is defined, as `--resolve-open meta-command-ref:alias`
//! reads it, or a copy of it in the referring SpaceSystem. The two differ
//! only where a reference the meta-command makes by path would name
//! something else from there, which `meta-command-ref:reject` refuses.

use crate::pyfmt::repr;
use crate::resolve::rejected;
use crate::xml::{unescape, Event, Reader, Writer, XmlElement};

use super::{qname, types, Compiler, Error, Key, Result};

/// What a reference by path names, for finding it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named {
    /// An argument type.
    ArgumentType,
    /// A container: telemetry's, a CommandContainerSet's or a
    /// meta-command's.
    Container,
    /// A meta-command.
    MetaCommand,
    /// A message.
    Message,
    /// A parameter, or a member or element of one.
    Parameter,
    /// A parameter type.
    ParameterType,
    /// A service.
    Service,
    /// A SpaceSystem.
    SpaceSystem,
    /// A stream.
    Stream,
    /// A parameter or argument type, as the element holding it says.
    Type,
}

/// The attributes that hold a reference by path, alphabetically: those
/// of the XTCE 1.3 schema's `NameReferenceWithPathType` and
/// `ExpandedNameReferenceWithPathType`, each with what it names.
const PATH_REFS: &[(&str, Named)] = &[
    ("argumentTypeRef", Named::ArgumentType),
    ("arrayTypeRef", Named::Type),
    ("baseType", Named::Type),
    ("containerRef", Named::Container),
    ("decodedStreamRef", Named::Stream),
    ("encodedStreamRef", Named::Stream),
    ("messageRef", Named::Message),
    ("metaCommandRef", Named::MetaCommand),
    ("outputParameterRef", Named::Parameter),
    ("parameterRef", Named::Parameter),
    ("parameterTypeRef", Named::ParameterType),
    ("scopeToSpaceSystem", Named::SpaceSystem),
    ("serviceRef", Named::Service),
    ("spaceSystemAtRisk", Named::SpaceSystem),
    ("streamRef", Named::Stream),
    ("triggerContainer", Named::Container),
    ("typeRef", Named::Type),
];

impl Compiler<'_> {
    /// Refuses, under `--resolve-open meta-command-ref:reject`, each
    /// MetaCommandRef whose meta-command makes a reference by path that
    /// would name something else, or nothing, from the referring
    /// SpaceSystem than from its own: there a copy would differ from a
    /// second name (undefined 61). A chain of MetaCommandRefs is judged
    /// at each link's SpaceSystem.
    ///
    /// # Errors
    ///
    /// Unsupported, under `reject`, for the first such MetaCommandRef;
    /// Invalid, if a meta-command can't be written as XML to be read.
    pub(super) fn refuse_moved_imports(&self) -> Result<()> {
        if !self.resolve.is("meta-command-ref", "reject") {
            return Ok(());
        }
        for key in self.mc_refs.keys() {
            let Some(mc) = self.mc_imports.get(key) else {
                continue;
            };
            let (from, r, at) = self.mc_refs.get(key).unwrap().clone();
            let Some(why) = self.moved_reference(mc, &from)? else {
                continue;
            };
            return rejected(
                "meta-command-ref",
                &format!(
                    "the MetaCommandRef {} in SpaceSystem {}",
                    repr(r.trim()),
                    qname(&from)
                ),
                &format!(
                    "it imports the meta-command {}, whose {why}, so \
                     that a copy of the meta-command there would differ \
                     from a second name for it, and XTCE doesn't say which \
                     a MetaCommandRef makes (undefined 61)",
                    qname(mc)
                ),
            )
            .map_err(|e| self.locate(e, key, at));
        }
        Ok(())
    }

    /// Finds a reference by path in a meta-command that names something
    /// else from another SpaceSystem than from its own.
    ///
    /// # Arguments
    ///
    /// * `mc`   - The meta-command's key.
    /// * `from` - The other SpaceSystem's key.
    ///
    /// # Returns
    ///
    /// Words saying what the first such reference is and what it names
    /// from each, or `None` if there is none. A reference that names
    /// nothing from the meta-command's own SpaceSystem is left to the
    /// meta-command's compiling.
    ///
    /// # Errors
    ///
    /// Invalid, if the meta-command can't be written as XML to be read.
    fn moved_reference(&self, mc: &Key, from: &Key) -> Result<Option<String>> {
        let (own, m) = self.mcs.get(mc).unwrap().clone();
        let internal = |e: crate::xml::Error| {
            Error::Invalid(
                format!(
                    "meta-command {}: it can't be written as XML: {}",
                    qname(mc),
                    e.message
                )
                .into(),
            )
        };
        let mut buf = crate::Buffer::new();
        let mut w = Writer::new(&mut buf, false);
        m.write_xml(&mut w, "MetaCommand").map_err(internal)?;
        w.finish();
        let text = crate::xml::decode(buf.as_bytes()).map_err(internal)?;
        let mut r = Reader::new(&text).map_err(internal)?;
        let mut tag = r.root().map_err(internal)?;
        // How many elements are open, the root's included.
        let mut depth = 1;
        loop {
            for (name, raw) in tag.attrs().filter_map(|a| a.ok()) {
                let Some((_, named)) = PATH_REFS.iter().find(|p| p.0 == name)
                else {
                    continue;
                };
                let value = unescape(raw, true).map_err(|m| {
                    Error::Invalid(
                        format!(
                            "meta-command {}: its {name} can't be read back: \
                             {m}",
                            qname(mc)
                        )
                        .into(),
                    )
                })?;
                let Some(there) = self.resolve_by_kind(*named, &value, &own)
                else {
                    continue;
                };
                let here = self.resolve_by_kind(*named, &value, from);
                if here.as_ref() == Some(&there) {
                    continue;
                }
                let found = match here {
                    Some(k) => format!("names {}", qname(&k)),
                    None => "names nothing, or is refused,".to_string(),
                };
                return Ok(Some(format!(
                    "{} {} {} names {} from SpaceSystem {}, where it is \
                     defined, but from SpaceSystem {} it {found}",
                    tag.local_name(),
                    name,
                    repr(&value),
                    qname(&there),
                    qname(&own),
                    qname(from)
                )));
            }
            // The next start tag, past the ends and text before it.
            loop {
                match r.next_event().map_err(internal)? {
                    Event::Start(t) => {
                        tag = t;
                        depth += 1;
                        break;
                    }
                    Event::End => {
                        depth -= 1;
                        if depth == 0 {
                            return Ok(None);
                        }
                    }
                    Event::Text(_) => {}
                }
            }
        }
    }

    /// Resolves a reference by path from a SpaceSystem, as compiling it
    /// would, with the `--resolve-open` readings given.
    ///
    /// # Arguments
    ///
    /// * `named` - What it names.
    /// * `r`     - The reference, as written.
    /// * `cur`   - The key of the SpaceSystem it is read from.
    ///
    /// # Returns
    ///
    /// The key of what it names, a MetaCommandRef or a ParameterRef
    /// followed to what it imports; `None` if it names nothing or is
    /// refused.
    fn resolve_by_kind(
        &self,
        named: Named,
        r: &str,
        cur: &[String],
    ) -> Option<Key> {
        let found = match named {
            Named::ArgumentType => {
                self.resolve(r, cur, &|k| self.atypes.contains(k), "type")
            }
            Named::Container => self.any_container_key(r, cur),
            Named::MetaCommand => self.mc_key(r, cur),
            Named::Message => {
                self.resolve(r, cur, &|k| self.messages.contains(k), "message")
            }
            Named::Parameter => types::member_path(r)
                .and_then(|(base, _)| self.resolve_param(&base, cur)),
            Named::ParameterType => {
                self.resolve(r, cur, &|k| self.ptypes.contains(k), "type")
            }
            Named::Service => {
                self.resolve(r, cur, &|k| self.services.contains(k), "service")
            }
            Named::SpaceSystem => self.resolve(
                r,
                cur,
                &|k| self.space_systems.contains(k),
                "SpaceSystem",
            ),
            Named::Stream => {
                self.resolve(r, cur, &|k| self.streams.contains(k), "stream")
            }
            Named::Type => self.resolve(
                r,
                cur,
                &|k| self.ptypes.contains(k) || self.atypes.contains(k),
                "type",
            ),
        };
        found.ok()
    }
}
