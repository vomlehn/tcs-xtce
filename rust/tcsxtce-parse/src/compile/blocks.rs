//! Reads a BlockMetaCommand as data: each step's meta-command resolved,
//! and its arguments checked, but nothing sent, which is a commanding
//! system's work.
//!
//! A step names a concrete MetaCommand, or a MetaCommandRef, which is
//! followed to the meta-command it imports; a BlockMetaCommand or an
//! abstract meta-command is refused. Every argument of the step's
//! meta-command needs a value: from the step, or, as `--resolve-open
//! block-step-values:any-source` reads it, from an ArgumentAssignment of
//! the meta-command or its bases, or its initialValue; a step's value
//! for one an ArgumentAssignment fixes is refused, or, under
//! `block-step-override:step`, replaces it (undefined 60).

use crate::model::{Block, BlockStep};
use crate::pyfmt::repr;
use crate::resolve::rejected;
use crate::xml::XmlElement;

use super::commands::{ArgScope, Assigned};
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
    /// description); Unsupported, if a step's meta-command is, the
    /// BlockMetaCommand holds AncillaryData kept for tcs-xtce, or a step
    /// relies on a point of undefined 60 its `--resolve-open` issue
    /// rejects.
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
                let assigned = fixed.iter().find(|f| f.1 == *name);
                if let (Some((_, _, v)), "reject") =
                    (assigned, self.resolve.get("block-step-override"))
                {
                    return rejected(
                        "block-step-override",
                        &here,
                        &format!(
                            "it gives the argument {} a value, which the \
                             meta-command {} already assigns the value {} \
                             in an ArgumentAssignment, and XTCE doesn't say \
                             whether a step may give another (undefined 60)",
                            repr(name),
                            qname(&command),
                            repr(v)
                        ),
                    );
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
            self.step_sources(&command, &scope, &fixed, &arguments, &here)?;
            steps.push(BlockStep { command, arguments });
        }
        Ok(Block {
            key: key.clone(),
            path: qname(key),
            steps,
        })
    }

    /// Checks where a step's meta-command's arguments get their values:
    /// each needs one, and one the step leaves to an ArgumentAssignment or
    /// an initialValue is read as `--resolve-open block-step-values` says,
    /// as the schema's "argument values fully specified" may mean the
    /// step gives every value itself (undefined 60).
    ///
    /// # Arguments
    ///
    /// * `command`   - The key of the step's meta-command.
    /// * `scope`     - Its arguments, with its bases'.
    /// * `fixed`     - The ArgumentAssignments that hold for it.
    /// * `arguments` - The values the step gives, as `(argument, value)`.
    /// * `here`      - Which step it is, for error messages.
    ///
    /// # Errors
    ///
    /// Invalid, for an argument with no value from anywhere, or, under
    /// `step-only`, one the step leaves to another; Unsupported, under
    /// `reject`, for one the step leaves to another.
    fn step_sources(
        &self,
        command: &Key,
        scope: &ArgScope<'_>,
        fixed: &Assigned,
        arguments: &[(String, String)],
        here: &str,
    ) -> Result<()> {
        // Each argument the step leaves out, with where its value comes
        // from, if anywhere, by name.
        let mut left: Vec<(&str, Option<&str>)> = scope
            .iter()
            .filter(|(name, _)| !arguments.iter().any(|(n, _)| n == *name))
            .map(|(name, (_, a))| {
                let from = if fixed.iter().any(|f| f.1 == **name) {
                    Some("an ArgumentAssignment")
                } else if a.initial_value.is_some() {
                    Some("its initialValue")
                } else {
                    None
                };
                (name.as_str(), from)
            })
            .collect();
        left.sort_unstable();
        let missing: Vec<String> = left
            .iter()
            .filter(|(_, from)| from.is_none())
            .map(|(n, _)| repr(n))
            .collect();
        if !missing.is_empty() {
            return invalid(format!(
                "{here}: the meta-command {} has no value for its \
                 argument{} {}, which has no initialValue and no \
                 ArgumentAssignment: give {} in the step's \
                 ArgumentAssignmentList",
                qname(command),
                if missing.len() == 1 { "" } else { "s" },
                missing.join(", "),
                if missing.len() == 1 { "it" } else { "each" }
            ));
        }
        let Some((name, Some(from))) = left.first() else {
            return Ok(());
        };
        let what = format!(
            "it leaves the argument {} of the meta-command {} to {from}, \
             while the schema says a block's argument values are \
             \"fully specified\", which may mean that the step gives \
             every one itself (undefined 60)",
            repr(name),
            qname(command)
        );
        match self.resolve.get("block-step-values") {
            "reject" => rejected("block-step-values", here, &what),
            "step-only" => invalid(format!(
                "{here}: it leaves the argument {} of the meta-command {} \
                 to {from}, but under --resolve-open \
                 block-step-values:step-only each step gives every \
                 argument its value: give {} a value in the step's \
                 ArgumentAssignmentList, or give \
                 block-step-values:any-source to take it from {from}",
                repr(name),
                qname(command),
                repr(name)
            )),
            _ => Ok(()),
        }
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
    /// Unsupported, if it names nothing, a meta-command that isn't
    /// supported, or, under `--resolve-open block-step-abstract:reject`,
    /// the one resolution, an abstract meta-command; Invalid, if it names
    /// a BlockMetaCommand.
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
            return rejected(
                "block-step-abstract",
                here,
                &format!(
                    "it names the abstract meta-command {}, which the \
                     schema says is \"not instantiated\", while a step is \
                     one to send (undefined 60); name a concrete one \
                     derived from it",
                    qname(&key)
                ),
            );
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
