//! Reads a BlockMetaCommand as data: each step's meta-command resolved,
//! and its arguments checked, but nothing sent, which is a commanding
//! system's work.
//!
//! A step names a concrete MetaCommand, or a MetaCommandRef, which is
//! followed to the meta-command it imports. One naming an abstract
//! meta-command is refused; one naming another BlockMetaCommand is
//! refused, or, under `block-nesting:expand`, replaced by that block's
//! steps, and a block that reaches itself so is a loop. Every argument of
//! the step's meta-command needs a value: from the step, or, as
//! `--resolve-open block-step-values:any-source` reads it, from an
//! ArgumentAssignment of the meta-command or its bases, or its
//! initialValue; a step's value for one an ArgumentAssignment fixes is
//! refused, or, under `block-step-override:step`, replaces it (undefined
//! 60). A step may give an element or member of an argument (`x.m`,
//! `x[0]`), the parts it leaves read as the argument would be, part by
//! part. A step that gives an argument, or a part, twice is read as
//! `--resolve-open assignment-repeated` says (undefined 172). A block of
//! more than one step is refused under `block-packets:reject`, as XTCE
//! doesn't say whether it is one packet or one for each step (ambiguous
//! 110).

use crate::generated as x;
use crate::model::{Block, BlockStep};
use crate::pyfmt::repr;
use crate::resolve::rejected;
use crate::xml::XmlElement;

use super::commands::{
    part_steps, steps_text, variable_array, ArgScope, Assigned,
};
use super::{invalid, qname, unsupported, Compiler, Key, Result};
use crate::model::Step;

/// What a block's step names.
enum Target {
    /// A meta-command, by its key, a MetaCommandRef followed to the one
    /// it imports.
    Command(Key),
    /// Another BlockMetaCommand, by its key.
    Block(Key),
}

impl<'a> Compiler<'a> {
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
    /// rejects, or the block has more than one step, its nested blocks'
    /// counted, under `--resolve-open block-packets:reject` (ambiguous
    /// 110).
    pub(super) fn block(&mut self, key: &Key) -> Result<Block> {
        self.refuse_block_loop(key, &mut Vec::new())?;
        let mut steps = Vec::new();
        self.block_steps(key, &mut steps)?;
        if steps.len() > 1 && self.resolve.get("block-packets") == "reject" {
            return rejected(
                "block-packets",
                &format!("BlockMetaCommand {}", qname(key)),
                &format!(
                    "it has {} steps, and XTCE doesn't say whether a block \
                     is sent as one packet holding every step's or as a \
                     packet for each step (ambiguous 110)",
                    steps.len()
                ),
            );
        }
        Ok(Block {
            key: key.clone(),
            path: qname(key),
            steps,
        })
    }

    /// Compiles a BlockMetaCommand's steps, each block a step names, under
    /// `--resolve-open block-nesting:expand`, replaced by its own.
    ///
    /// # Arguments
    ///
    /// * `key`   - The block's key.
    /// * `steps` - The steps compiled so far; grows by the block's.
    ///
    /// # Errors
    ///
    /// As [`Compiler::block`].
    fn block_steps(
        &mut self,
        key: &Key,
        steps: &mut Vec<BlockStep>,
    ) -> Result<()> {
        let (path, b) = self.blocks.get(key).unwrap().clone();
        super::refuse_own_ancillary(
            &|w| b.write_xml(w, "BlockMetaCommand"),
            &format!("BlockMetaCommand {}", qname(key)),
        )?;
        for (i, st) in b
            .meta_command_step_list
            .meta_command_step
            .iter()
            .enumerate()
        {
            let here =
                format!("BlockMetaCommand {}, step {}", qname(key), i + 1);
            let command = match self.step_target(&st.meta_command_ref, &path)? {
                Target::Command(k) => self.step_command(k, &here)?,
                Target::Block(inner) => {
                    self.nested_block(&inner, st, &here)?;
                    self.block_steps(&inner, steps)?;
                    continue;
                }
            };
            let scope = self.arg_scope(&command, &[])?;
            let fixed = self.chain_assigned(&command, &here)?;
            let mut arguments: Vec<(String, String)> = Vec::new();
            // What each of `arguments` gives a value: the argument's name
            // and the steps to the part, none for the whole argument.
            let mut given: Vec<(String, Vec<Step>)> = Vec::new();
            for a in st
                .argument_assignment_list
                .iter()
                .flat_map(|l| l.argument_assignment.iter())
            {
                let name = &a.argument_name;
                // An element or member of an argument (`x[0]`, `x.m`), as
                // an ArgumentAssignment's ExpandedNameReferenceNoPathType
                // allows, is given part by part, as `--resolve-open
                // block-step-values` reads the rest (undefined 60).
                let (base, steps) = self.assignment_ref(&scope, name, &here)?;
                self.step_part(&scope, &base, &steps, &arguments, name, &here)?;
                self.check_argument(&scope, name, &a.argument_value, &here)?;
                // The command's assignment to the argument, or to the part.
                let assigned =
                    fixed.iter().find(|f| f.name == base).and_then(|f| match f
                        .parts
                        .iter()
                        .find(|p| p.steps == steps)
                    {
                        Some(p) => Some(&p.value),
                        None if steps.is_empty() || f.parts.is_empty() => {
                            Some(&f.value)
                        }
                        None => None,
                    });
                if let (Some(v), "reject") =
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
                // The same argument, or part, given again is read as
                // `--resolve-open assignment-repeated` says (undefined
                // 172): under last-wins the later value replaces it.
                if let Some(i) =
                    given.iter().position(|(b, s)| *b == base && *s == steps)
                {
                    self.assigned_again(&here, name)?;
                    arguments[i].1.clone_from(&a.argument_value);
                    continue;
                }
                arguments.push((name.clone(), a.argument_value.clone()));
                given.push((base, steps));
            }
            self.step_sources(&command, &scope, &fixed, &arguments, &here)?;
            steps.push(BlockStep { command, arguments });
        }
        Ok(())
    }

    /// Checks a step's value for an element or member of an argument
    /// against the step's other values: what isn't yet supported is
    /// refused.
    ///
    /// # Arguments
    ///
    /// * `scope`     - The step's meta-command's arguments.
    /// * `base`      - The argument's name.
    /// * `steps`     - The steps to the part, none for the whole argument.
    /// * `arguments` - The step's values given before it.
    /// * `name`      - Its argumentName, as written.
    /// * `here`      - Which step it is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, for a part of an array argument whose size is known
    /// only when the command is sent, or a step that gives an argument
    /// both whole and by a part.
    fn step_part(
        &mut self,
        scope: &ArgScope<'a>,
        base: &str,
        steps: &[Step],
        arguments: &[(String, String)],
        name: &str,
        here: &str,
    ) -> Result<()> {
        if !steps.is_empty()
            && variable_array(&*self.arg_type(scope, base, here)?)
        {
            return unsupported(format!(
                "{here}: it gives a value to {}, an element of argument {}, \
                 an array whose size is known only when the command is \
                 sent, and a step's value for such an element isn't yet \
                 supported: give the argument's value whole",
                repr(name),
                repr(base)
            ));
        }
        for (other, _) in arguments {
            let Ok((b, s)) = self.assignment_ref(scope, other, here) else {
                continue;
            };
            if b == base && s.is_empty() != steps.is_empty() {
                return unsupported(format!(
                    "{here}: its ArgumentAssignmentList gives argument {} \
                     a value both whole and by a part, {} and {}, and a \
                     step's values for an argument and a part of it \
                     together aren't yet supported: give the argument \
                     either whole or by its parts",
                    repr(base),
                    repr(other),
                    repr(name)
                ));
            }
        }
        Ok(())
    }

    /// Checks a step that names another BlockMetaCommand, which XTCE
    /// neither allows nor forbids (undefined 60).
    ///
    /// # Arguments
    ///
    /// * `inner` - The key of the block it names.
    /// * `st`    - The step.
    /// * `here`  - Which step it is, for error messages.
    ///
    /// # Errors
    ///
    /// Unsupported, under `--resolve-open block-nesting:reject`; Invalid,
    /// under `expand`, if the step gives argument values, as a block has
    /// no arguments.
    fn nested_block(
        &self,
        inner: &Key,
        st: &x::MetaCommandStepType,
        here: &str,
    ) -> Result<()> {
        if self.resolve.is("block-nesting", "reject") {
            return rejected(
                "block-nesting",
                here,
                &format!(
                    "it names the BlockMetaCommand {}, while the schema \
                     says each step is \"a MetaCommand with associated \
                     arguments\" and doesn't say whether one may be a \
                     block (undefined 60)",
                    qname(inner)
                ),
            );
        }
        let given = st
            .argument_assignment_list
            .iter()
            .flat_map(|l| l.argument_assignment.iter())
            .count();
        if given > 0 {
            return invalid(format!(
                "{here} names the BlockMetaCommand {}, which has no \
                 arguments, but gives argument values: remove its \
                 ArgumentAssignmentList, and give the values in that \
                 block's own steps",
                qname(inner)
            ));
        }
        Ok(())
    }

    /// Refuses a BlockMetaCommand that reaches itself through steps that
    /// name blocks, whatever `--resolve-open block-nesting` says. Two
    /// paths to one block are not a loop.
    ///
    /// # Arguments
    ///
    /// * `key`   - The block's key.
    /// * `chain` - The steps followed to it, each as the key of the block
    ///             it is in and its place there, from 0; empty when called
    ///             from outside.
    ///
    /// # Errors
    ///
    /// Cycle, naming each step of the loop, at the step that closes it.
    fn refuse_block_loop(
        &self,
        key: &Key,
        chain: &mut Vec<(Key, usize)>,
    ) -> Result<()> {
        let (path, b) = self.blocks.get(key).unwrap().clone();
        for (i, st) in b
            .meta_command_step_list
            .meta_command_step
            .iter()
            .enumerate()
        {
            // A step that names nothing is refused where it is compiled.
            let Ok(Target::Block(inner)) =
                self.step_target(&st.meta_command_ref, &path)
            else {
                continue;
            };
            chain.push((key.clone(), i));
            if let Some(from) = chain.iter().position(|(k, _)| *k == inner) {
                let links: Vec<String> = chain[from..]
                    .iter()
                    .enumerate()
                    .map(|(j, (k, n))| {
                        let next =
                            chain.get(from + j + 1).map_or(&inner, |c| &c.0);
                        format!(
                            "step {} of {} names {}",
                            n + 1,
                            qname(k),
                            qname(next)
                        )
                    })
                    .collect();
                return Err(self.cycle(
                    key,
                    st.at,
                    &format!(
                        "BlockMetaCommand loop: {}: a block can't hold \
                         itself; remove one of these steps",
                        links.join(", ")
                    ),
                ));
            }
            self.refuse_block_loop(&inner, chain)?;
            chain.pop();
        }
        Ok(())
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
        &mut self,
        command: &Key,
        scope: &ArgScope<'a>,
        fixed: &Assigned,
        arguments: &[(String, String)],
        here: &str,
    ) -> Result<()> {
        // Each argument the step leaves out, with where its value comes
        // from, if anywhere, by name. An argument's initialValue, else its
        // type's, is its starting value, as the schema has the argument's
        // override the type's.
        let mut left: Vec<(String, Option<&str>)> = Vec::new();
        for (name, (_, a)) in scope {
            // The parts the step gives, none if it gives the argument
            // whole; checked as the step was read.
            let mut parts: Vec<Vec<Step>> = Vec::new();
            let mut whole = false;
            for (n, _) in arguments {
                let Ok((b, s)) = self.assignment_ref(scope, n, here) else {
                    continue;
                };
                if b == *name {
                    whole |= s.is_empty();
                    parts.push(s);
                }
            }
            if whole {
                continue;
            }
            // What the step leaves: the argument, or the parts of it it
            // doesn't give, each of which takes its value from the same
            // source as the argument would.
            let what = if parts.is_empty() {
                repr(name)
            } else {
                let vt = self.arg_type(scope, name, here)?;
                let mut all = Vec::new();
                if part_steps(&vt, &[], &mut all).is_none() {
                    return unsupported(format!(
                        "{here}: it gives parts of argument {}, whose \
                         elements another value lays out, and a step's \
                         values for parts of such an argument aren't yet \
                         supported: give the argument's value whole",
                        repr(name)
                    ));
                }
                let rest: Vec<String> = all
                    .iter()
                    .filter(|s| !parts.contains(s))
                    .map(|s| repr(&steps_text(name, s)))
                    .collect();
                if rest.is_empty() {
                    continue;
                }
                let plural = if rest.len() == 1 { "" } else { "s" };
                format!("{} (its part{plural} {})", repr(name), rest.join(", "))
            };
            let from = if fixed.iter().any(|f| f.name == *name) {
                Some("an ArgumentAssignment")
            } else if a.initial_value.is_some() {
                Some("its initialValue")
            } else if self.arg_type(scope, name, here)?.initial.is_some() {
                Some("its type's initialValue")
            } else {
                None
            };
            left.push((what, from));
        }
        left.sort_unstable();
        let missing: Vec<String> = left
            .iter()
            .filter(|(_, from)| from.is_none())
            .map(|(n, _)| n.clone())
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
            "it leaves the argument {name} of the meta-command {} to \
             {from}, while the schema says a block's argument values are \
             \"fully specified\", which may mean that the step gives \
             every one itself (undefined 60)",
            qname(command)
        );
        match self.resolve.get("block-step-values") {
            "reject" => rejected("block-step-values", here, &what),
            "step-only" => invalid(format!(
                "{here}: it leaves the argument {name} of the meta-command \
                 {} to {from}, but under \x02--resolve-open \
                 block-step-values:step-only each step gives every \
                 argument its value: give {name} a value in the step's \
                 ArgumentAssignmentList, or give \
                 block-step-values:any-source to take it from {from}",
                qname(command)
            )),
            _ => Ok(()),
        }
    }

    /// Resolves what a block's step names.
    ///
    /// # Arguments
    ///
    /// * `r`    - The step's metaCommandRef, as written.
    /// * `path` - The key of the block's SpaceSystem.
    ///
    /// # Returns
    ///
    /// The meta-command, a MetaCommandRef followed to the one it imports,
    /// or the block, it names; where a block and a meta-command share the
    /// name, under `--resolve-open block-names:separate`, the
    /// meta-command.
    ///
    /// # Errors
    ///
    /// As [`Compiler::resolve`], if it names nothing.
    fn step_target(&self, r: &str, path: &[String]) -> Result<Target> {
        let has = |k: &[String]| {
            self.mcs.contains(k)
                || self.mc_imports.contains_key(k)
                || self.blocks.contains(k)
        };
        let found = self.resolve(r, path, &has, "meta-command")?;
        if !self.mcs.contains(&found) && !self.mc_imports.contains_key(&found) {
            return Ok(Target::Block(found));
        }
        Ok(Target::Command(
            self.mc_imports.get(&found).cloned().unwrap_or(found),
        ))
    }

    /// Checks the meta-command a block's step names.
    ///
    /// # Arguments
    ///
    /// * `key`  - The meta-command's key.
    /// * `here` - Which step it is, for error messages.
    ///
    /// # Returns
    ///
    /// The meta-command's key.
    ///
    /// # Errors
    ///
    /// Unsupported, if the meta-command isn't supported, or, under
    /// `--resolve-open block-step-abstract:reject`, the one resolution, if
    /// it is abstract.
    fn step_command(&self, key: Key, here: &str) -> Result<Key> {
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
