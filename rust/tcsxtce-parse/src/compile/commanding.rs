//! A meta-command's verifiers and significances, read as data: what the
//! document gives, with its names resolved and its values checked, for
//! the application to evaluate. tcs-xtce evaluates none of it.

use std::sync::Arc;

use crate::generated as x;
use crate::pyfmt::repr;

use super::criteria::{
    distinct_input_names, input_name, inputs_of, literal, raw_form,
    raw_is_value, raw_literal, walk_members, xs_duration, CritRef, InputRef,
    ValueRules,
};
use super::types::member_path;
use super::{prefixed, qname, AlgorithmDef, Compiler, TypeTable};
use crate::model::{
    invalid, unsupported, AlgorithmInput, Condition, Duration, Key, Operand,
    ParamRef, Percent, Result, Significance, VType, Verifier, Window,
};

/// What a verifier's condition is, whatever its stage's element.
enum CondView<'b> {
    /// A ComparisonList.
    List(&'b x::ComparisonListType),
    /// A ContainerRef.
    Container(&'b x::ContainerRefType),
    /// A ParameterValueChange.
    Change(&'b x::ParameterValueChangeType),
    /// A CustomAlgorithm.
    Custom(&'b x::InputAlgorithmType),
    /// A BooleanExpression.
    Boolean(&'b x::BooleanExpressionType),
    /// A Comparison.
    Comparison(&'b x::ComparisonType),
}

/// When a verifier is checked, whatever its stage's element.
enum WindowView<'b> {
    /// A CheckWindow.
    Times(&'b x::CheckWindowType),
    /// CheckWindowAlgorithms.
    Algorithms(&'b x::CheckWindowAlgorithmsType),
}

/// One verifier of a VerifierSet, whatever its stage's element.
struct VerifierView<'b> {
    /// Its stage, as [`Verifier::stage`] names it.
    stage: &'static str,
    /// Its name, if it has one.
    name: Option<&'b String>,
    /// Its condition.
    cond: CondView<'b>,
    /// Its window.
    window: WindowView<'b>,
    /// Its ArgumentRestrictionList.
    args: Option<&'b x::ArgumentAssignmentListType>,
    /// A complete or failed verifier's ReturnParmRef.
    returns: Option<&'b x::ParameterRefType>,
    /// An execution verifier's PercentComplete.
    percent: Option<&'b x::PercentCompleteType>,
}

/// Views a verifier of one stage, whose element has choice types of its
/// own with the same variants as every other stage's.
macro_rules! view {
    (
        $v:expr,
        $stage:literal,
        $c1:ident,
        $c2:ident,
        $ret:expr,
        $pct:expr $(,)?
    ) => {{
        let v = $v;
        VerifierView {
            stage: $stage,
            name: v.name.as_ref(),
            cond: match &v.choice1 {
                x::$c1::ComparisonList(c) => CondView::List(c),
                x::$c1::ContainerRef(c) => CondView::Container(c),
                x::$c1::ParameterValueChange(c) => CondView::Change(c),
                x::$c1::CustomAlgorithm(c) => CondView::Custom(c),
                x::$c1::BooleanExpression(c) => CondView::Boolean(c),
                x::$c1::Comparison(c) => CondView::Comparison(c),
            },
            window: match &v.choice2 {
                x::$c2::CheckWindow(w) => WindowView::Times(w),
                x::$c2::CheckWindowAlgorithms(w) => WindowView::Algorithms(w),
            },
            args: v.argument_restriction_list.as_ref(),
            returns: $ret,
            percent: $pct,
        }
    }};
}

/// Lists the verifiers of a VerifierSet in the schema's order of stages.
///
/// # Arguments
///
/// * `set` - The VerifierSet.
///
/// # Returns
///
/// A view of each.
fn views(set: &x::VerifierSetType) -> Vec<VerifierView<'_>> {
    let mut out = Vec::new();
    if let Some(v) = &set.transferred_to_range_verifier {
        out.push(view!(
            v,
            "TransferredToRange",
            TransferredToRangeVerifierChoice1,
            TransferredToRangeVerifierChoice2,
            None,
            None
        ));
    }
    if let Some(v) = &set.sent_from_range_verifier {
        out.push(view!(
            v,
            "SentFromRange",
            SentFromRangeVerifierChoice1,
            SentFromRangeVerifierChoice2,
            None,
            None
        ));
    }
    if let Some(v) = &set.received_verifier {
        out.push(view!(
            v,
            "Received",
            ReceivedVerifierChoice1,
            ReceivedVerifierChoice2,
            None,
            None
        ));
    }
    if let Some(v) = &set.accepted_verifier {
        out.push(view!(
            v,
            "Accepted",
            AcceptedVerifierChoice1,
            AcceptedVerifierChoice2,
            None,
            None
        ));
    }
    if let Some(v) = &set.queued_verifier {
        out.push(view!(
            v,
            "Queued",
            QueuedVerifierChoice1,
            QueuedVerifierChoice2,
            None,
            None
        ));
    }
    for v in &set.execution_verifier {
        out.push(view!(
            v,
            "Execution",
            ExecutionVerifierChoice1,
            ExecutionVerifierChoice2,
            None,
            v.percent_complete.as_ref()
        ));
    }
    for v in &set.complete_verifier {
        out.push(view!(
            v,
            "Complete",
            CompleteVerifierChoice1,
            CompleteVerifierChoice2,
            v.return_parm_ref.as_ref(),
            None
        ));
    }
    if let Some(v) = &set.failed_verifier {
        out.push(view!(
            v,
            "Failed",
            FailedVerifierChoice1,
            FailedVerifierChoice2,
            v.return_parm_ref.as_ref(),
            None
        ));
    }
    out
}

/// The stages a meta-command may give several verifiers of, which
/// `--resolve-open verifier-inheritance` combines with its base's.
const LISTED: [&str; 2] = ["Execution", "Complete"];

/// The order of the stages, as the schema gives them.
const STAGES: [&str; 8] = [
    "TransferredToRange",
    "SentFromRange",
    "Received",
    "Accepted",
    "Queued",
    "Execution",
    "Complete",
    "Failed",
];

/// Combines a meta-command's own verifiers with those found so far, as
/// `--match-implementation verifier-inheritance:yamcs` copies Yamcs
/// (5.14.2's `CommandVerificationHandler.collectCmdVerifiers`, with the
/// stage `XtceStaxReader.readVerifier` gives a verifier: its `name` if it
/// has one, else its element's stage): going from the root of the
/// inheritance down, and through each meta-command's verifiers in the
/// order given, a verifier is kept only if none with the same stage so
/// named has been kept already. So a base's verifier wins over a derived
/// meta-command's, and of several Complete verifiers with no names only
/// the first is kept, against every reading of contradictory 66.
///
/// # Arguments
///
/// * `found` - The verifiers kept from the bases, nearest the root first.
/// * `own`   - The meta-command's own, in the order given.
///
/// # Returns
///
/// The verifiers kept, at most one of each stage so named, in the
/// schema's order of stages.
fn first_of_each_stage(
    found: Vec<Verifier>,
    own: Vec<Verifier>,
) -> Vec<Verifier> {
    let yamcs_stage = |v: &Verifier| {
        if v.name.is_empty() {
            v.stage.clone()
        } else {
            v.name.clone()
        }
    };
    let mut out = found;
    for v in own {
        if !out.iter().any(|w| yamcs_stage(w) == yamcs_stage(&v)) {
            out.push(v);
        }
    }
    out.sort_by_key(|v| STAGES.iter().position(|s| *s == v.stage));
    out
}

impl<'a> Compiler<'a> {
    /// Reads a meta-command's significances and verifiers, with its
    /// bases'.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key; its bases' have been read
    ///           already, as `tc_node` builds them first.
    ///
    /// # Returns
    ///
    /// The significances in force, as the Element Description's Table
    /// 4-20 gives them: its own DefaultSignificance, else its nearest
    /// base's, then every ContextSignificance, its own first and then
    /// each base's in turn; and its verifiers, its bases' combined with
    /// its own.
    ///
    /// # Errors
    ///
    /// Invalid, if a name doesn't resolve or a value doesn't fit its
    /// type; Rejected, where `--resolve-open verifier-inheritance`,
    /// `space-system-at-risk`, `significance-confirm`,
    /// `stage-without-verifier`, `set-on-failed` or
    /// `set-on-failed-unverified` is left to refuse what the document
    /// gives.
    pub(super) fn commanding(
        &mut self,
        key: &Key,
    ) -> Result<(Vec<Significance>, Vec<Verifier>, super::sending::Sending)>
    {
        let (path, _) = self.mcs.get(key).unwrap().clone();
        let mut chain = vec![key.clone()];
        loop {
            let last = chain.last().unwrap().clone();
            let (lpath, mc) = self.mcs.get(&last).unwrap().clone();
            let Some(b) = &mc.base_meta_command else {
                break;
            };
            let bkey = self.mc_key(&b.meta_command_ref, &lpath)?;
            if chain.contains(&bkey) {
                return invalid(format!(
                    "meta-command inheritance loop through {}",
                    qname(&bkey)
                ));
            }
            chain.push(bkey);
        }
        // Only what the Element Description's Table 4-20 puts in force is
        // listed: the nearest DefaultSignificance, which overrides every
        // base's, then each ContextSignificance along the chain, its own
        // first. An overridden default is still read, so an error in it is
        // still found, but it is never in force, and so it puts no
        // SpaceSystem at risk (undefined 54).
        let mut default: Option<Significance> = None;
        let mut contexts = Vec::new();
        for k in &chain {
            let (kpath, _) = self.mcs.get(k).unwrap().clone();
            for (mut s, given) in self.own_significance(k)? {
                let overridden = s.context.is_none() && default.is_some();
                if overridden {
                    continue;
                }
                if !given && kpath != path {
                    s.at_risk = self.inherited_at_risk(key, k, &s)?;
                }
                if s.context.is_none() {
                    default = Some(s);
                } else {
                    contexts.push(s);
                }
            }
        }
        let mut significance: Vec<Significance> = default.into_iter().collect();
        significance.append(&mut contexts);
        // Whether sending a command with a significance waits for someone
        // to confirm it (contradictory 91): a context's stands in for the
        // default when its context holds, so each raises the question.
        if !significance.is_empty()
            && self.resolve.is("significance-confirm", "reject")
        {
            let mut by: Vec<&str> =
                significance.iter().map(|s| s.by.as_str()).collect();
            by.dedup();
            return crate::resolve::rejected(
                "significance-confirm",
                &format!("meta-command {}", qname(key)),
                &format!(
                    "it has a significance, given by {}: the Element \
                     Description has every command with a \
                     DefaultSignificance wait for someone to confirm it \
                     before it goes out, while the specification leaves \
                     that to each commanding system (contradictory 91)",
                    by.join(", ")
                ),
            );
        }
        let mut verifiers: Vec<Verifier> = Vec::new();
        let first_found =
            self.resolve.departs("verifier-inheritance").is_some();
        for k in chain.iter().rev() {
            let own = self.own_verifiers(k)?;
            verifiers = if first_found {
                first_of_each_stage(verifiers, own)
            } else {
                self.inherit_verifiers(key, verifiers, own)?
            };
        }
        let mut sending = self.sending(&chain)?;
        self.stages_without_verifiers(key, &verifiers, &sending)?;
        self.failed_sets(key, &verifiers, &mut sending)?;
        Ok((significance, verifiers, sending))
    }

    /// Gives the SpaceSystem an inherited Significance without
    /// spaceSystemAtRisk puts at risk, its base being in another
    /// SpaceSystem, as `--resolve-open space-system-at-risk` reads it
    /// (undefined 54).
    ///
    /// # Arguments
    ///
    /// * `key`  - The meta-command whose significances are being read.
    /// * `base` - The base meta-command that gives it.
    /// * `s`    - The Significance, with the base's SpaceSystem at risk.
    ///
    /// # Returns
    ///
    /// The qualified name of the SpaceSystem at risk.
    ///
    /// # Errors
    ///
    /// Rejected, with `reject`, the default.
    fn inherited_at_risk(
        &self,
        key: &Key,
        base: &Key,
        s: &Significance,
    ) -> Result<String> {
        let (path, _) = self.mcs.get(key).unwrap().clone();
        if self.resolve.is("space-system-at-risk", "issuing") {
            return Ok(qname(&path));
        }
        if self.resolve.is("space-system-at-risk", "defining") {
            return Ok(s.at_risk.clone());
        }
        crate::resolve::rejected(
            "space-system-at-risk",
            &format!("meta-command {}", qname(key)),
            &format!(
                "it inherits a Significance without spaceSystemAtRisk from \
                 meta-command {} in SpaceSystem {}, and which SpaceSystem \
                 is \"the current SpaceSystem\" there, the base's or this \
                 command's {}, XTCE doesn't say (undefined 54)",
                qname(base),
                s.at_risk,
                qname(&path)
            ),
        )
    }

    /// Reads a meta-command's own DefaultSignificance and
    /// ContextSignificances.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key.
    ///
    /// # Returns
    ///
    /// Each, default first, with whether it gives spaceSystemAtRisk;
    /// without one, its SpaceSystem at risk is the meta-command's.
    ///
    /// # Errors
    ///
    /// Invalid, if a name doesn't resolve or a value doesn't fit its
    /// type.
    fn own_significance(
        &mut self,
        key: &Key,
    ) -> Result<Vec<(Significance, bool)>> {
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let where_ = format!("meta-command {}", qname(key));
        let mut out = Vec::new();
        if let Some(s) = &mc.default_significance {
            out.push(self.significance(s, None, key, &path, &where_)?);
        }
        for c in mc
            .context_significance_list
            .iter()
            .flat_map(|l| l.context_significance.iter())
        {
            let here = format!("{where_}: ContextSignificance");
            let cond = self.condition(
                CritRef::context(&c.context_match),
                &path,
                &here,
            )?;
            out.push(self.significance(
                &c.significance,
                Some(cond),
                key,
                &path,
                &here,
            )?);
        }
        Ok(out)
    }

    /// Reads one Significance.
    ///
    /// # Arguments
    ///
    /// * `s`       - The Significance.
    /// * `context` - The condition it holds in, for a context's.
    /// * `key`     - The meta-command that gives it.
    /// * `path`    - The SpaceSystem it is written in.
    /// * `where_`  - Where it is, for error messages.
    ///
    /// # Returns
    ///
    /// It, and whether it gives spaceSystemAtRisk.
    ///
    /// # Errors
    ///
    /// Invalid, if spaceSystemAtRisk names no SpaceSystem.
    fn significance(
        &self,
        s: &x::SignificanceType,
        context: Option<Condition>,
        key: &Key,
        path: &Key,
        where_: &str,
    ) -> Result<(Significance, bool)> {
        let at_risk = match &s.space_system_at_risk {
            Some(r) => {
                let has = |k: &[String]| self.space_systems.contains(k);
                let k = self
                    .resolve(r, path, &has, "SpaceSystem")
                    .map_err(|e| prefixed(e, &format!("{where_}: ")))?;
                qname(&k)
            }
            None => qname(path),
        };
        Ok((
            Significance {
                by: qname(key),
                context,
                reason: s.reason_for_warning.clone(),
                level: s
                    .consequence_level
                    .unwrap_or_default()
                    .as_str()
                    .to_string(),
                at_risk,
                confirm_required: self
                    .resolve
                    .is("significance-confirm", "confirm-required"),
            },
            s.space_system_at_risk.is_some(),
        ))
    }

    /// Reads a meta-command's own verifiers.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key.
    ///
    /// # Returns
    ///
    /// Each, in the schema's order of stages.
    ///
    /// # Errors
    ///
    /// Invalid, if a name doesn't resolve or a value doesn't fit its
    /// type.
    fn own_verifiers(&mut self, key: &Key) -> Result<Vec<Verifier>> {
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let Some(set) = &mc.verifier_set else {
            return Ok(Vec::new());
        };
        let scope = self.arg_scope(key, &[])?;
        let mut out = Vec::new();
        for v in views(set) {
            let where_ = format!(
                "meta-command {}: {}Verifier{}",
                qname(key),
                v.stage,
                v.name.map(|n| format!(" {}", repr(n))).unwrap_or_default()
            );
            let condition = match v.cond {
                CondView::List(c) => {
                    self.condition(CritRef::List(c), &path, &where_)?
                }
                CondView::Comparison(c) => {
                    self.condition(CritRef::Comparison(c), &path, &where_)?
                }
                CondView::Boolean(c) => {
                    self.condition(CritRef::Boolean(c), &path, &where_)?
                }
                CondView::Custom(c) => {
                    self.condition(CritRef::Custom(c), &path, &where_)?
                }
                CondView::Container(c) => Condition::Container(qname(
                    &self
                        .container_key(&c.container_ref, &path)
                        .map_err(|e| prefixed(e, &format!("{where_}: ")))?,
                )),
                CondView::Change(c) => {
                    let (parameter, vt) = self.param_data(
                        &c.parameter_ref.parameter_ref,
                        0,
                        true,
                        &path,
                        &where_,
                    )?;
                    if let Some(vt) = &vt {
                        numeric(vt, &parameter, &where_)?;
                    }
                    Condition::Change {
                        parameter,
                        delta: c.change.value,
                    }
                }
            };
            let window = match v.window {
                WindowView::Times(w) => {
                    let start = match &w.time_to_start_checking {
                        Some(d) => duration(d, "timeToStartChecking", &where_)?,
                        // The schema gives timeToStartChecking no default
                        // (undefined 144).
                        None if self
                            .resolve
                            .is("check-window-start", "window-origin") =>
                        {
                            duration("PT0S", "timeToStartChecking", &where_)?
                        }
                        None => {
                            return crate::resolve::rejected(
                                "check-window-start",
                                &where_,
                                "its CheckWindow has no \
                                 timeToStartChecking, which the schema \
                                 makes optional without saying when \
                                 checking starts then (undefined 144); \
                                 give timeToStartChecking, such as PT0S",
                            );
                        }
                    };
                    Window::Times {
                        start: Some(start),
                        stop: duration(
                            &w.time_to_stop_checking,
                            "timeToStopChecking",
                            &where_,
                        )?,
                        relative_to: w
                            .time_window_is_relative_to
                            .unwrap_or_default()
                            .as_str()
                            .to_string(),
                    }
                }
                WindowView::Algorithms(w) => {
                    let (start, start_inputs) = self.algorithm_data(
                        &w.start_check,
                        "check_start",
                        &path,
                        &format!("{where_}: StartCheck"),
                    )?;
                    let (stop, stop_inputs) = self.algorithm_data(
                        &w.stop_time,
                        "check_stop",
                        &path,
                        &format!("{where_}: StopTime"),
                    )?;
                    Window::Algorithms {
                        start,
                        stop,
                        start_inputs,
                        stop_inputs,
                    }
                }
            };
            let mut arguments = Vec::new();
            for a in v.args.iter().flat_map(|l| l.argument_assignment.iter()) {
                self.check_argument(
                    &scope,
                    &a.argument_name,
                    &a.argument_value,
                    &where_,
                )?;
                arguments
                    .push((a.argument_name.clone(), a.argument_value.clone()));
            }
            let returns = match v.returns {
                Some(r) => Some(
                    self.param_data(&r.parameter_ref, 0, true, &path, &where_)?
                        .0,
                ),
                None => None,
            };
            let percent = match v.percent.map(|p| &p.choice) {
                None => None,
                Some(x::PercentCompleteChoice::FixedValue(f)) => {
                    Some(Percent::Fixed(*f))
                }
                Some(x::PercentCompleteChoice::DynamicValue(d)) => {
                    let r = &d.parameter_instance_ref;
                    let (parameter, vt) = self.param_data(
                        &r.parameter_ref,
                        r.instance.unwrap_or(0),
                        r.use_calibrated_value.unwrap_or(true),
                        &path,
                        &where_,
                    )?;
                    if let Some(vt) = &vt {
                        numeric(vt, &parameter, &where_)?;
                    }
                    let adj = d.linear_adjustment.as_ref();
                    Some(Percent::Parameter {
                        parameter,
                        slope: adj.and_then(|a| a.slope).unwrap_or(1.0),
                        intercept: adj.and_then(|a| a.intercept).unwrap_or(0.0),
                    })
                }
            };
            out.push(Verifier {
                stage: v.stage.to_string(),
                name: v.name.cloned().unwrap_or_default(),
                by: qname(key),
                condition,
                window,
                arguments,
                returns,
                percent,
            });
        }
        Ok(out)
    }

    /// Combines a meta-command's own verifiers with its base's, as
    /// `--resolve-open verifier-inheritance` reads it (contradictory
    /// 66). A stage of one verifier takes the meta-command's own over its
    /// base's, as every reading does.
    ///
    /// # Arguments
    ///
    /// * `key`  - The meta-command whose verifiers are being read.
    /// * `base` - The base's verifiers, combined with its own bases'.
    /// * `own`  - The meta-command's own.
    ///
    /// # Returns
    ///
    /// The verifiers, in the schema's order of stages.
    ///
    /// # Errors
    ///
    /// Rejected, with `reject`, the default, where both give Complete
    /// verifiers or both give Execution verifiers.
    fn inherit_verifiers(
        &self,
        key: &Key,
        base: Vec<Verifier>,
        own: Vec<Verifier>,
    ) -> Result<Vec<Verifier>> {
        let r = |s: &str| self.resolve.is("verifier-inheritance", s);
        let mut out = Vec::new();
        for stage in STAGES {
            let b: Vec<&Verifier> =
                base.iter().filter(|v| v.stage == stage).collect();
            let o: Vec<&Verifier> =
                own.iter().filter(|v| v.stage == stage).collect();
            let picked: Vec<&Verifier> = if b.is_empty() || o.is_empty() {
                b.into_iter().chain(o).collect()
            } else if !LISTED.contains(&stage) {
                o
            } else if r("base-first-all")
                || (r("base-first-complete") && stage == "Complete")
            {
                // "added to" the base's, its own after them.
                b.into_iter().chain(o).collect()
            } else if r("base-first-complete") {
                o
            } else if r("own-first-complete") && stage == "Complete" {
                // Its own first; a base's of the same name is overridden.
                let named = |v: &Verifier| {
                    !v.name.is_empty() && o.iter().any(|w| w.name == v.name)
                };
                o.iter()
                    .copied()
                    .chain(b.into_iter().filter(|v| !named(v)))
                    .collect()
            } else if r("own-first-complete") {
                o
            } else {
                return crate::resolve::rejected(
                    "verifier-inheritance",
                    &format!("meta-command {}", qname(key)),
                    &format!(
                        "it and its base meta-command {} both give {stage} \
                         verifiers, which the schema adds to the base's, \
                         the specification {} and the Green Book {} \
                         (contradictory 66)",
                        b[0].by,
                        if stage == "Complete" {
                            "adds to the base's"
                        } else {
                            "puts in place of the base's"
                        },
                        if stage == "Complete" {
                            "puts first, overriding those of the same name"
                        } else {
                            "puts in place of the base's"
                        }
                    ),
                );
            };
            out.extend(picked.into_iter().cloned());
        }
        Ok(out)
    }

    /// Checks a verifier's argument restriction: that the meta-command has
    /// the argument, or the element or member of it that the name gives
    /// (`x[0]`, `x.m`), and the value fits its type.
    ///
    /// # Arguments
    ///
    /// * `scope`  - The meta-command's arguments, with its bases'.
    /// * `name`   - The argument's name, or the argumentName of a part.
    /// * `value`  - The value, as written.
    /// * `where_` - Where it is, for error messages.
    ///
    /// # Errors
    ///
    /// Invalid, if it has no such argument or part, or the value doesn't
    /// fit; Unsupported, for an element of an array whose size another
    /// value gives.
    pub(super) fn check_argument(
        &mut self,
        scope: &super::commands::ArgScope<'a>,
        name: &str,
        value: &str,
        where_: &str,
    ) -> Result<()> {
        // An argument's name, a NameType, holds none of these.
        let vt = if name.contains(['.', '[', ']']) {
            let (base, steps) = self.assignment_ref(scope, name, where_)?;
            let vt =
                self.assignment_part(scope, &base, name, &steps, where_)?;
            super::criteria::walk_members(&vt, &steps, where_)?.1
        } else {
            self.arg_type(scope, name, where_)?
        };
        literal(
            &vt,
            value,
            false,
            &format!("{where_}: argument {}", repr(name)),
            ValueRules {
                leap: &self.leap,
                resolve: &self.resolve,
            },
        )?;
        Ok(())
    }

    /// Gives the type of one of a meta-command's arguments.
    ///
    /// # Arguments
    ///
    /// * `scope`  - The meta-command's arguments, with its bases'.
    /// * `name`   - The argument's name.
    /// * `where_` - Where it is named, for error messages.
    ///
    /// # Returns
    ///
    /// Its type.
    ///
    /// # Errors
    ///
    /// Invalid, if the meta-command has no such argument, or its type
    /// doesn't resolve.
    pub(super) fn arg_type(
        &mut self,
        scope: &super::commands::ArgScope<'a>,
        name: &str,
        where_: &str,
    ) -> Result<Arc<VType>> {
        let Some((owner, a)) = scope.get(name).cloned() else {
            return invalid(format!(
                "{where_}: names argument {}, which the meta-command hasn't",
                repr(name)
            ));
        };
        let opath = self.mcs.get(&owner).unwrap().0.clone();
        let tkey = self.resolve_type(
            &a.argument_type_ref,
            &opath,
            TypeTable::Arg,
            "argument type",
        )?;
        self.vtype(&tkey, TypeTable::Arg)
    }

    /// Reads a condition as data.
    ///
    /// # Arguments
    ///
    /// * `c`      - The condition.
    /// * `path`   - The SpaceSystem it is written in.
    /// * `where_` - Where it is, for error messages.
    ///
    /// # Returns
    ///
    /// The condition.
    ///
    /// # Errors
    ///
    /// Invalid, if a name doesn't resolve or a value doesn't fit its
    /// type.
    pub(super) fn condition(
        &mut self,
        c: CritRef<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<Condition> {
        match c {
            CritRef::Comparison(c) => self.compare(
                (&c.parameter_ref, c.instance, c.use_calibrated_value),
                c.comparison_operator.unwrap_or_default().as_str(),
                Right::Value(&c.value),
                path,
                where_,
            ),
            CritRef::List(l) => Ok(Condition::All(
                l.comparison
                    .iter()
                    .map(|c| {
                        self.condition(CritRef::Comparison(c), path, where_)
                    })
                    .collect::<Result<_>>()?,
            )),
            CritRef::Boolean(b) => match &b.choice {
                x::BooleanExpressionChoice::Condition(c) => {
                    self.comparison_check(c, path, where_)
                }
                x::BooleanExpressionChoice::ANDedConditions(a) => {
                    self.anded(a, path, where_)
                }
                x::BooleanExpressionChoice::ORedConditions(o) => {
                    self.ored(o, path, where_)
                }
            },
            CritRef::Custom(a) => {
                let (name, inputs) =
                    self.algorithm_data(a, "condition", path, where_)?;
                Ok(Condition::Algorithm { name, inputs })
            }
            _ => unreachable!("a parameter's criteria"),
        }
    }

    /// Reads a custom algorithm that a verifier, a significance's context
    /// or a transmission constraint names, as data: its name, and what its
    /// InputSet gives it, its parameters resolved. Under
    /// `--resolve-open external-algorithms:reject` its
    /// ExternalAlgorithmSet must agree with those of the other
    /// definitions of its name (ambiguous 17).
    ///
    /// # Arguments
    ///
    /// * `a`      - The algorithm.
    /// * `kind`   - What it gives: `condition`, `check_start` or
    ///              `check_stop`.
    /// * `path`   - The SpaceSystem it is written in.
    /// * `where_` - Where it is, for error messages.
    ///
    /// # Returns
    ///
    /// Its name, as written, and its inputs, in order.
    ///
    /// # Errors
    ///
    /// Invalid, if an input names no parameter, two inputs have one name,
    /// or under `reject` its external algorithms differ from another
    /// definition's; Unsupported, for an input of an instance yet to
    /// come.
    fn algorithm_data(
        &mut self,
        a: &x::InputAlgorithmType,
        kind: &str,
        path: &Key,
        where_: &str,
    ) -> Result<(String, Vec<AlgorithmInput>)> {
        self.check_external(&AlgorithmDef {
            kind,
            name: &a.name,
            path,
            def: format!("element {:p}", a),
            external: a.external_algorithm_set.as_ref(),
            where_,
        })?;
        let refs = inputs_of(a);
        distinct_input_names(
            &refs,
            &format!("CustomAlgorithm {}", a.name),
            where_,
        )?;
        let mut inputs = Vec::new();
        for i in refs {
            inputs.push(match i {
                InputRef::Const(c) => AlgorithmInput::Constant {
                    name: c.constant_name.clone(),
                    value: c.value.clone(),
                },
                InputRef::Param(p) => AlgorithmInput::Parameter {
                    name: input_name(&i),
                    parameter: self
                        .param_data(
                            &p.parameter_ref,
                            p.instance.unwrap_or(0),
                            p.use_calibrated_value.unwrap_or(true),
                            path,
                            &format!("{where_}: CustomAlgorithm {}", a.name),
                        )?
                        .0,
                },
                InputRef::Arg(_) => unreachable!("a telemetry InputSet"),
            });
        }
        Ok((a.name.clone(), inputs))
    }

    /// Reads ANDedConditions.
    ///
    /// # Arguments
    ///
    /// * `a`      - The conditions.
    /// * `path`   - The SpaceSystem they are written in.
    /// * `where_` - Where they are, for error messages.
    ///
    /// # Returns
    ///
    /// The condition.
    ///
    /// # Errors
    ///
    /// As [`Compiler::condition`].
    fn anded(
        &mut self,
        a: &x::ANDedConditionsType,
        path: &Key,
        where_: &str,
    ) -> Result<Condition> {
        let mut all = Vec::new();
        for i in &a.items {
            all.push(match i {
                x::ANDedConditionsChoice::Condition(c) => {
                    self.comparison_check(c, path, where_)?
                }
                x::ANDedConditionsChoice::ORedConditions(o) => {
                    self.ored(o, path, where_)?
                }
            });
        }
        Ok(Condition::All(all))
    }

    /// Reads ORedConditions.
    ///
    /// # Arguments
    ///
    /// * `o`      - The conditions.
    /// * `path`   - The SpaceSystem they are written in.
    /// * `where_` - Where they are, for error messages.
    ///
    /// # Returns
    ///
    /// The condition.
    ///
    /// # Errors
    ///
    /// As [`Compiler::condition`].
    fn ored(
        &mut self,
        o: &x::ORedConditionsType,
        path: &Key,
        where_: &str,
    ) -> Result<Condition> {
        let mut any = Vec::new();
        for i in &o.items {
            any.push(match i {
                x::ORedConditionsChoice::Condition(c) => {
                    self.comparison_check(c, path, where_)?
                }
                x::ORedConditionsChoice::ANDedConditions(a) => {
                    self.anded(a, path, where_)?
                }
            });
        }
        Ok(Condition::Any(any))
    }

    /// Reads a BooleanExpression's Condition.
    ///
    /// # Arguments
    ///
    /// * `c`      - The Condition.
    /// * `path`   - The SpaceSystem it is written in.
    /// * `where_` - Where it is, for error messages.
    ///
    /// # Returns
    ///
    /// The condition.
    ///
    /// # Errors
    ///
    /// As [`Compiler::condition`].
    fn comparison_check(
        &mut self,
        c: &x::ComparisonCheckType,
        path: &Key,
        where_: &str,
    ) -> Result<Condition> {
        let l = &c.parameter_instance_ref;
        let right = match &c.choice {
            x::ComparisonCheckChoice::Value(v) => Right::Value(v),
            x::ComparisonCheckChoice::ParameterInstanceRef(r) => {
                Right::Param(r)
            }
        };
        self.compare(
            (&l.parameter_ref, l.instance, l.use_calibrated_value),
            c.comparison_operator.as_str(),
            right,
            path,
            where_,
        )
    }

    /// Reads a comparison, checking its value against the parameter's
    /// type, or that two parameters' types can be compared.
    ///
    /// # Arguments
    ///
    /// * `left`   - The parameter compared: its reference, instance and
    ///              useCalibratedValue.
    /// * `op`     - The operator.
    /// * `right`  - What it is compared with.
    /// * `path`   - The SpaceSystem it is written in.
    /// * `where_` - Where it is, for error messages.
    ///
    /// # Returns
    ///
    /// The condition.
    ///
    /// # Errors
    ///
    /// Invalid, if a name doesn't resolve, the value doesn't fit or the
    /// two types can't be compared.
    fn compare(
        &mut self,
        left: (&String, Option<i64>, Option<bool>),
        op: &str,
        right: Right<'_>,
        path: &Key,
        where_: &str,
    ) -> Result<Condition> {
        let calibrated = left.2.unwrap_or(true);
        let (lref, lvt) = self.param_data(
            left.0,
            left.1.unwrap_or(0),
            calibrated,
            path,
            where_,
        )?;
        let right = match right {
            Right::Value(v) => {
                let here =
                    format!("{where_}: comparison with {}", lref.parameter);
                if let Some(lvt) = &lvt {
                    check_value(lvt, lref.calibrated, v, &lref, &here, self)?;
                }
                Operand::Value(v.clone())
            }
            Right::Param(r) => {
                let (rref, rvt) = self.param_data(
                    &r.parameter_ref,
                    r.instance.unwrap_or(0),
                    r.use_calibrated_value.unwrap_or(true),
                    path,
                    where_,
                )?;
                if let (Some(a), Some(b)) = (&lvt, &rvt) {
                    comparable(a, b, &lref, &rref, where_)?;
                }
                Operand::Parameter(rref)
            }
        };
        Ok(Condition::Compare {
            left: lref,
            op: op.to_string(),
            right,
        })
    }
}

/// Checks that a value written in a comparison fits the parameter's type,
/// or its raw value's when the raw value is compared.
///
/// # Arguments
///
/// * `vt`         - The parameter's type.
/// * `calibrated` - Whether its calibrated value is compared.
/// * `v`          - The value, as written.
/// * `p`          - The parameter, for error messages.
/// * `here`       - Where the value is, for error messages.
/// * `c`          - The compiler, for its leap seconds and resolutions.
///
/// # Errors
///
/// Invalid, if it doesn't fit.
pub(super) fn check_value(
    vt: &VType,
    calibrated: bool,
    v: &str,
    p: &ParamRef,
    here: &str,
    c: &Compiler<'_>,
) -> Result<()> {
    if calibrated || raw_is_value(vt, &c.resolve) {
        literal(
            vt,
            v,
            false,
            here,
            ValueRules {
                leap: &c.leap,
                resolve: &c.resolve,
            },
        )?;
    } else {
        let form = raw_form(vt, &p.parameter, here)?;
        raw_literal(vt, &form, v, here, &c.resolve)?;
    }
    Ok(())
}

impl<'a> Compiler<'a> {
    /// Resolves a parameter reference of a condition.
    ///
    /// # Arguments
    ///
    /// * `r`          - The reference, perhaps with members and indexes.
    /// * `instance`   - Its instance.
    /// * `calibrated` - Whether its calibrated value is read.
    /// * `path`       - The SpaceSystem it is written in.
    /// * `where_`     - Where it is, for error messages.
    ///
    /// # Returns
    ///
    /// The reference, and the type of the value it reads (the raw
    /// value's, when its raw value is read): none for one of Yamcs's
    /// system parameters, which `--match-implementation
    /// system-parameters:yamcs` reports by its name alone.
    ///
    /// # Errors
    ///
    /// Invalid, if it names nothing, or its instance is positive, a value
    /// yet to come; unsupported if it is negative, where `instance-past`'s
    /// readings may differ (see [`super::criteria::check_past`]).
    pub(super) fn param_data(
        &mut self,
        r: &str,
        instance: i64,
        calibrated: bool,
        path: &Key,
        where_: &str,
    ) -> Result<(ParamRef, Option<Arc<VType>>)> {
        if instance > 0 {
            return unsupported(format!(
                "{where_}: instance {instance} of {}, a value yet to come",
                r.trim()
            ));
        }
        super::criteria::check_past(instance, r.trim(), where_, &self.resolve)?;
        // `--match-implementation system-parameters:yamcs`: a name under
        // `/yamcs/` that the documents don't define is one of Yamcs's own
        // system parameters, reported by its name alone.
        if self.resolve.departs("system-parameters").is_some()
            && r.trim().starts_with("/yamcs/")
            && self.param_ref(r, path).is_err()
        {
            return Ok((
                ParamRef {
                    parameter: r.trim().to_string(),
                    path: String::new(),
                    instance,
                    calibrated,
                },
                None,
            ));
        }
        let (pkey, members) = self
            .param_ref(r, path)
            .map_err(|e| prefixed(e, &format!("{where_}: ")))?;
        // A value read needs no encoding where no packet lays the
        // parameter out.
        let (vt, _) = self.param_value_parts(&pkey)?;
        let (_, at) = walk_members(&vt, &members, where_)?;
        // A raw value is what an encoding holds, and XTCE doesn't say what
        // one without an encoding has (incomplete 31): under
        // raw-no-encoding:calibrated-as-raw nothing converts it, and so
        // its raw value is its calibrated value.
        let unencoded = !calibrated && self.unencoded_value(&at);
        if unencoded && !self.resolve.is("raw-no-encoding", "calibrated-as-raw")
        {
            return crate::resolve::rejected(
                "raw-no-encoding",
                where_,
                &format!(
                    "a raw comparison (useCalibratedValue=\"false\") of \
                     {}, whose type {} has no data encoding, and so no raw \
                     value: XTCE makes a raw value what an encoding holds, \
                     and doesn't say what a value without an encoding has \
                     (incomplete 31); compare its calibrated value (leave \
                     useCalibratedValue out, or make it \"true\"), or give \
                     the type a data encoding",
                    r.trim(),
                    at.key
                ),
            );
        }
        let calibrated = calibrated || unencoded;
        let (base, _) = member_path(r)?;
        let rest = r.trim()[base.trim().len()..].to_string();
        Ok((
            ParamRef {
                parameter: qname(&pkey),
                path: rest,
                instance,
                calibrated,
            },
            Some(at),
        ))
    }
}

/// What a comparison compares its parameter with, as written.
enum Right<'b> {
    /// A value.
    Value(&'b String),
    /// Another parameter.
    Param(&'b x::ParameterInstanceRefType),
}

/// Reads an `xs:duration` that an XTCE document gives as a length of
/// time: a CheckWindow's times, a timeOut or a suspenseTime.
///
/// Its parts are read exactly: each must be below 2^64, its seconds'
/// fraction must end within nine digits (nanoseconds), and its hours,
/// minutes and seconds together must come to less than 2^63 seconds.
/// These are limitations of tcs-xtce, not of XML Schema, which sets no
/// bound on them; a duration beyond them is refused rather than rounded.
///
/// # Arguments
///
/// * `d`      - The duration, as written.
/// * `attr`   - The attribute that gives it, such as `timeOut`.
/// * `where_` - Where it is, for error messages.
///
/// # Returns
///
/// The duration.
///
/// # Errors
///
/// Invalid, if it isn't an `xs:duration`; unsupported, if it is one
/// beyond the limits above.
pub(super) fn duration(d: &str, attr: &str, where_: &str) -> Result<Duration> {
    let Some((negative, parts, secs)) = xs_duration(d) else {
        return invalid(format!(
            "{where_}: {attr} {} is not an xs:duration, a length of time \
             such as PT10S or PT1M30.5S: write P, then any of years (Y), \
             months (M) and days (D), then T and any of hours (H), \
             minutes (M) and seconds (S), each after its number",
            repr(d)
        ));
    };
    let too_large = |what: &str, limit: &str| {
        unsupported(format!(
            "{where_}: {attr} {} has {what}, which is too large: tcs-xtce \
             takes {limit}, a limitation of its own; write a shorter \
             duration",
            repr(d)
        ))
    };
    let mut n = [0u64; 6];
    let names = ["years", "months", "days", "hours", "minutes"];
    for ((p, v), name) in parts.iter().zip(n.iter_mut()).zip(names) {
        if let Some(p) = p {
            let Ok(x) = p.parse::<u64>() else {
                return too_large(
                    &format!("{p} {name}"),
                    "each part of a duration only below 2^64",
                );
            };
            *v = x;
        }
    }
    let mut nanoseconds = 0u32;
    if let Some(s) = secs {
        let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
        if !whole.is_empty() {
            let Ok(x) = whole.parse::<u64>() else {
                return too_large(
                    &format!("{whole} seconds"),
                    "each part of a duration only below 2^64",
                );
            };
            n[5] = x;
        }
        let (ns, rest) = frac.split_at(frac.len().min(9));
        if rest.bytes().any(|c| c != b'0') {
            return unsupported(format!(
                "{where_}: {attr} {} gives its seconds to more than nine \
                 decimal places: tcs-xtce takes a duration only to the \
                 nanosecond, a limitation of its own, and doesn't round \
                 it; give the seconds to nine places or fewer",
                repr(d)
            ));
        }
        nanoseconds = format!("{ns:0<9}").parse().expect("nine digits");
    }
    let fixed =
        i128::from(n[3]) * 3600 + i128::from(n[4]) * 60 + i128::from(n[5]);
    if fixed >= 1i128 << 63 {
        return too_large(
            &format!("hours, minutes and seconds of {fixed} seconds"),
            "them only below 2^63 seconds, about 292 billion years",
        );
    }
    Ok(Duration {
        text: d.to_string(),
        negative,
        years: n[0],
        months: n[1],
        days: n[2],
        hours: n[3],
        minutes: n[4],
        seconds: n[5],
        nanoseconds,
    })
}

/// Checks that a parameter's value is a number, as a change in it or a
/// percentage from it needs.
///
/// # Arguments
///
/// * `vt`     - The type of its value.
/// * `p`      - The parameter.
/// * `where_` - Where it is, for error messages.
///
/// # Errors
///
/// Invalid, if it isn't an integer or a float.
fn numeric(vt: &VType, p: &ParamRef, where_: &str) -> Result<()> {
    if !matches!(vt.kind.as_str(), "int" | "float") {
        return invalid(format!(
            "{where_}: {}{} is a {} value, where a number is needed",
            p.parameter, p.path, vt.kind
        ));
    }
    Ok(())
}

/// Checks that two parameters' values can be compared: numbers with
/// numbers, and otherwise values of one kind.
///
/// # Arguments
///
/// * `a`      - The type of the first one's value.
/// * `b`      - The type of the second one's value.
/// * `ar`     - The first parameter, for error messages.
/// * `br`     - The second parameter, for error messages.
/// * `where_` - Where they are, for error messages.
///
/// # Errors
///
/// Invalid, if they can't.
fn comparable(
    a: &VType,
    b: &VType,
    ar: &ParamRef,
    br: &ParamRef,
    where_: &str,
) -> Result<()> {
    let num = |k: &str| matches!(k, "int" | "float");
    if a.kind == b.kind || (num(&a.kind) && num(&b.kind)) {
        return Ok(());
    }
    invalid(format!(
        "{where_}: {}{} is a {} value and {}{} a {} value, which can't be \
         compared",
        ar.parameter, ar.path, a.kind, br.parameter, br.path, b.kind
    ))
}
