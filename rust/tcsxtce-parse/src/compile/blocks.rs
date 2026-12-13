//! Reads a BlockMetaCommand as data: each step's meta-command resolved,
//! and its arguments checked, but nothing sent, which is a commanding
//! system's work.
//!
//! A step names a concrete MetaCommand, or a MetaCommandRef, which is
//! followed to the meta-command it imports; a BlockMetaCommand or an
//! abstract meta-command is refused. Every argument of the step's
//! meta-command needs a value: from the step, from an ArgumentAssignment
//! of the meta-command or its bases, or its initialValue; a step may not
//! give one an ArgumentAssignment fixes (undefined 60).

use crate::model::{Block, BlockStep};
use crate::pyfmt::repr;
use crate::xml::XmlElement;

use super::{invalid, qname, unsupported, Compiler, Key, Result};

impl Compiler<'_> {
    /// Compiles a BlockMetaCommand.
    ///
    /// # Arguments
    ///
    /// * `key` - The block's key.
    ///
    /// # Returns
    ///
    /// The block.
    ///
    /// # Errors
    ///
    /// Invalid, if a step names something other than a concrete
    /// meta-command, or its arguments are wrong (see the module's
    /// description); Unsupported, if a step's meta-command is, or the
    /// BlockMetaCommand holds AncillaryData kept for tcs-xtce.
    pub(super) fn block(&mut self, key: &Key) -> Result<Block> {
        let (path, b) = self.blocks.get(key).unwrap().clone();
        super::refuse_own_ancillary(
            &|w| b.write_xml(w, "BlockMetaCommand"),
            &format!("BlockMetaCommand {}", qname(key)),
        )?;
        let mut steps = Vec::new();
        for (i, st) in b
            .meta_command_step_list
            .meta_command_step
            .iter()
            .enumerate()
        {
            let here =
                format!("BlockMetaCommand {}, step {}", qname(key), i + 1);
            let command =
                self.step_command(&st.meta_command_ref, &path, &here)?;
            let scope = self.arg_scope(&command, &[])?;
            let fixed = self.chain_assigned(&command, &here)?;
            let mut arguments: Vec<(String, String)> = Vec::new();
            for a in st
                .argument_assignment_list
                .iter()
                .flat_map(|l| l.argument_assignment.iter())
            {
                let name = &a.argument_name;
                self.check_argument(&scope, name, &a.argument_value, &here)?;
                if let Some((_, _, v)) = fixed.iter().find(|f| f.1 == *name) {
                    return invalid(format!(
                        "{here}: the meta-command {} already assigns its \
                         argument {} the value {} in an ArgumentAssignment, \
                         so the step may not give it one: remove it from the \
                         step",
                        qname(&command),
                        repr(name),
                        repr(v)
                    ));
                }
                if arguments.iter().any(|(n, _)| n == name) {
                    return invalid(format!(
                        "{here}: the argument {} is given a value twice: \
                         keep one",
                        repr(name)
                    ));
                }
                arguments.push((name.clone(), a.argument_value.clone()));
            }
            let mut missing: Vec<&str> = scope
                .iter()
                .filter(|(name, (_, a))| {
                    a.initial_value.is_none()
                        && !fixed.iter().any(|f| f.1 == **name)
                        && !arguments.iter().any(|(n, _)| n == *name)
                })
                .map(|(name, _)| name.as_str())
                .collect();
            if !missing.is_empty() {
                missing.sort_unstable();
                let names: Vec<String> =
                    missing.iter().map(|n| repr(n)).collect();
                return invalid(format!(
                    "{here}: the meta-command {} has no value for its \
                     argument{} {}, which has no initialValue and no \
                     ArgumentAssignment: give {} in the step's \
                     ArgumentAssignmentList",
                    qname(&command),
                    if names.len() == 1 { "" } else { "s" },
                    names.join(", "),
                    if names.len() == 1 { "it" } else { "each" }
                ));
            }
            steps.push(BlockStep { command, arguments });
        }
        Ok(Block {
            key: key.clone(),
            path: qname(key),
            steps,
        })
    }

    /// Resolves the meta-command a block's step names.
    ///
    /// # Arguments
    ///
    /// * `r`     - The step's metaCommandRef, as written.
    /// * `path`  - The key of the block's SpaceSystem.
    /// * `here`  - Which step it is, for error messages.
    ///
    /// # Returns
    ///
    /// The meta-command's key, a MetaCommandRef followed to the one it
    /// imports.
    ///
    /// # Errors
    ///
    /// Unsupported, if it names nothing or a meta-command that isn't
    /// supported; Invalid, if it names a BlockMetaCommand or an abstract
    /// meta-command.
    fn step_command(
        &self,
        r: &str,
        path: &[String],
        here: &str,
    ) -> Result<Key> {
        let has = |k: &[String]| {
            self.mcs.contains(k)
                || self.mc_imports.contains_key(k)
                || self.blocks.contains(k)
        };
        let found = self.resolve(r, path, &has, "meta-command")?;
        if !self.mcs.contains(&found) && !self.mc_imports.contains_key(&found) {
            return invalid(format!(
                "{here} names the BlockMetaCommand {}, but a step names one \
                 MetaCommand: list that block's steps here instead",
                qname(&found)
            ));
        }
        let key = self.mc_imports.get(&found).cloned().unwrap_or(found);
        let (_, mc) = self.mcs.get(&key).unwrap();
        if mc.abstract_ == Some(true) {
            return invalid(format!(
                "{here} names the abstract meta-command {}, which can't be \
                 sent: name a concrete one derived from it",
                qname(&key)
            ));
        }
        if let Some(n) = self.nodes.get(&key) {
            if let Some(e) = &n.get(&self.recs).error {
                return unsupported(format!(
                    "{here} names the meta-command {}, which is not \
                     supported: {e}",
                    qname(&key)
                ));
            }
        }
        Ok(key)
    }
}
