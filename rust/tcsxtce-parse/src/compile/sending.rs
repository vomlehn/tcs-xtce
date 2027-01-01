//! Reads a meta-command's transmission constraints, Interlock, parameters
//! to set and parameters whose alarms it suspends, as data: resolved and
//! checked, but never acted on, which is a commanding system's work.
//!
//! How each combines with a base meta-command's: the Interlock and alarm
//! suspensions as the Element Description's Table 4-20 settles it where
//! the specification and schema leave it open (undefined 57), the
//! Interlock the nearest one's and the derived command's suspensions
//! first, one replacing a base's for the same parameter; transmission
//! constraints and parameters to set appended to the base's, as the
//! specification and the schema say (contradictory 90 and 75).

use crate::generated as x;
use crate::model::{
    AlarmSuspension, Constraint, Duration, Encoding, FailedWhen, Interlock,
    ParamRef, ParameterToSet, Postfix, SetValue, VType, Verifier,
};
use crate::resolve::{refused_under, rejected};

use super::commanding::{check_value, duration};
use super::criteria::CritRef;
use super::types::MItem;
use super::{prefixed, qname, Compiler, Key, Result};

/// What a meta-command gives about sending it, with its bases'.
#[derive(Debug, Default)]
pub(super) struct Sending {
    /// Its transmission constraints, each base's before its own, the
    /// furthest base's first (contradictory 90).
    pub(crate) constraints: Vec<Constraint>,
    /// Its Interlock, its own or its nearest base's.
    pub(crate) interlock: Option<Interlock>,
    /// Its parameters to set.
    pub(crate) to_set: Vec<ParameterToSet>,
    /// Its parameters whose alarms it suspends.
    pub(crate) suspensions: Vec<AlarmSuspension>,
}

/// Reads an `xs:duration` that a command gives as a length of time to
/// wait, a TransmissionConstraint's timeOut or a
/// ParameterToSuspendAlarmsOn's suspenseTime, as [`duration`] does, and
/// refuses a negative one under `--resolve-open negative-duration:reject`,
/// its only resolution (incomplete 37): `xs:duration` allows a sign, and
/// nothing says what waiting for a negative time would be. A negative
/// zero, such as `-PT0S`, is zero, as XML Schema makes it, and is kept.
///
/// # Arguments
///
/// * `d`      - The duration, as written.
/// * `attr`   - The attribute that gives it, `timeOut` or `suspenseTime`.
/// * `where_` - Where it is, for error messages.
///
/// # Returns
///
/// The duration.
///
/// # Errors
///
/// As [`duration`]; and Unsupported, naming `negative-duration`, for a
/// negative duration other than zero.
fn length(d: &str, attr: &str, where_: &str) -> Result<Duration> {
    let got = duration(d, attr, where_)?;
    let zero = got.years == 0
        && got.months == 0
        && got.days == 0
        && got.hours == 0
        && got.minutes == 0
        && got.seconds == 0
        && got.nanoseconds == 0;
    if got.negative && !zero {
        return crate::resolve::rejected_only(
            "negative-duration",
            where_,
            &format!(
                "its {attr} {} is a negative length of time, which \
                 xs:duration allows and nothing in XTCE gives a meaning \
                 (incomplete 37); give a duration of 0 or more",
                crate::pyfmt::repr(d)
            ),
        );
    }
    Ok(got)
}

/// The stages verificationProgressPercentage applies to, as the schema's
/// annotation names them.
const PERCENT_STAGES: [x::VerifierEnumerationType; 2] = [
    x::VerifierEnumerationType::Queued,
    x::VerifierEnumerationType::Executing,
];

impl<'a> Compiler<'a> {
    /// Reads what a meta-command gives about sending it, with its bases'.
    ///
    /// # Arguments
    ///
    /// * `chain` - The meta-command's key, then each base's in turn.
    ///
    /// # Returns
    ///
    /// Its constraints, Interlock, parameters to set and alarm
    /// suspensions.
    ///
    /// # Errors
    ///
    /// Unsupported, if a name doesn't resolve (see [`super::unresolved`]);
    /// Invalid, if a value doesn't fit its type; Rejected, where
    /// `--resolve-open interlock-scope` is left to refuse what the document
    /// gives.
    pub(super) fn sending(&mut self, chain: &[Key]) -> Result<Sending> {
        let mut out = Sending::default();
        // A derived meta-command's constraints are "Appended to the
        // TramsmissionConstraint List of the base command" (XTCE 1.3
        // schema, line 2394), the furthest base's first; the Element
        // Description's Table 4-20, which puts them first, is informative
        // (contradictory 90).
        for k in chain.iter().rev() {
            out.constraints.extend(self.constraints(k)?);
        }
        out.interlock = self.interlock(chain)?;
        let mut lists = Vec::new();
        for k in chain {
            lists.push(self.own_to_set(k)?);
        }
        out.to_set = Self::inherit_to_set(lists);
        for k in chain {
            for s in self.own_suspensions(k)? {
                if !out
                    .suspensions
                    .iter()
                    .any(|o| same(&o.parameter, &s.parameter))
                {
                    out.suspensions.push(s);
                }
            }
        }
        Ok(out)
    }

    /// Reads a meta-command's own transmission constraints.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key.
    ///
    /// # Returns
    ///
    /// Each, in order.
    ///
    /// # Errors
    ///
    /// Unsupported, if a name doesn't resolve (see [`super::unresolved`]);
    /// Invalid, if a value doesn't fit its type or a timeOut isn't a
    /// duration.
    fn constraints(&mut self, key: &Key) -> Result<Vec<Constraint>> {
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let Some(list) = &mc.transmission_constraint_list else {
            return Ok(Vec::new());
        };
        // The specification and the schema hold the command while the
        // condition is true (XTCE 1.3, 6.1.3.2.4, p. 15; XTCE 1.3 schema,
        // line 2367; contradictory 64); Yamcs holds it until it is true.
        let send_when_true = self.resolve.departs("constraint-sense").is_some();
        let scope = self.arg_scope(key, &[])?;
        let mut out = Vec::new();
        for (i, c) in list.transmission_constraint.iter().enumerate() {
            let where_ = format!(
                "meta-command {}: TransmissionConstraint {}",
                qname(key),
                i + 1
            );
            let condition =
                self.condition(CritRef::transmission(c), &path, &where_)?;
            let time_out = match &c.time_out {
                Some(d) => Some(length(d, "timeOut", &where_)?),
                None => None,
            };
            let mut arguments = Vec::new();
            for a in c
                .argument_restriction_list
                .iter()
                .flat_map(|l| l.argument_assignment.iter())
            {
                self.check_argument(
                    &scope,
                    &a.argument_name,
                    &a.argument_value,
                    &where_,
                )?;
                arguments
                    .push((a.argument_name.clone(), a.argument_value.clone()));
            }
            out.push(Constraint {
                by: qname(key),
                condition,
                arguments,
                time_out,
                suspendable: c.suspendable.unwrap_or(false),
                send_when_true,
            });
        }
        Ok(out)
    }

    /// Reads the Interlock of a meta-command or its nearest base that
    /// gives one, which the Element Description's Table 4-20 says a
    /// derived command's replaces.
    ///
    /// # Arguments
    ///
    /// * `chain` - The meta-command's key, then each base's in turn.
    ///
    /// # Returns
    ///
    /// The Interlock, if any gives one.
    ///
    /// # Errors
    ///
    /// Unsupported, if scopeToSpaceSystem names no SpaceSystem (see
    /// "References that name nothing" in the manual); Rejected, for
    /// an inherited one without it from another SpaceSystem, under
    /// `--resolve-open interlock-scope:reject`, the default, and for a
    /// verificationProgressPercentage at queued, under
    /// `interlock-progress-queued:reject`, its only resolution. A
    /// percentage at a stage other than queued or executing has no
    /// effect (XTCE 1.3 schema, line 2244), and is left out with a
    /// warning.
    fn interlock(&mut self, chain: &[Key]) -> Result<Option<Interlock>> {
        let key = &chain[0];
        let Some((k, il)) = chain.iter().find_map(|k| {
            let mc = &self.mcs.get(k).unwrap().1;
            mc.interlock.clone().map(|il| (k.clone(), il))
        }) else {
            return Ok(None);
        };
        let kpath = self.mcs.get(&k).unwrap().0.clone();
        let path = self.mcs.get(key).unwrap().0.clone();
        let where_ = format!("meta-command {}: Interlock", qname(&k));
        let scope = match &il.scope_to_space_system {
            Some(r) => {
                let has = |s: &[String]| self.space_systems.contains(s);
                let s = self
                    .resolve(r, &kpath, &has, "SpaceSystem")
                    .map_err(|e| prefixed(e, &format!("{where_}: ")))?;
                qname(&s)
            }
            None if kpath == path => qname(&path),
            None if self.resolve.is("interlock-scope", "issuing") => {
                qname(&path)
            }
            None if self.resolve.is("interlock-scope", "defining") => {
                qname(&kpath)
            }
            None => {
                return rejected(
                    "interlock-scope",
                    &format!("meta-command {}", qname(key)),
                    &format!(
                        "it inherits an Interlock without scopeToSpaceSystem \
                         from meta-command {} in SpaceSystem {}, and which \
                         SpaceSystem \"this SpaceSystem\" is there, the \
                         base's or this command's {}, XTCE doesn't say \
                         (undefined 58)",
                        qname(&k),
                        qname(&kpath),
                        qname(&path)
                    ),
                )
            }
        };
        let wait = il
            .verification_to_wait_for
            .unwrap_or(x::VerifierEnumerationType::Complete);
        if il.verification_progress_percentage.is_some()
            && wait == x::VerifierEnumerationType::Queued
        {
            return crate::resolve::rejected_only(
                "interlock-progress-queued",
                &format!("meta-command {}", qname(key)),
                &format!(
                    "the Interlock of meta-command {} has a \
                     verificationProgressPercentage with \
                     verificationToWaitFor queued, which the schema allows, \
                     but a percentage complete belongs to the \
                     ExecutionVerifier alone, and a command in the queue \
                     has no progress to measure it against (contradictory \
                     93); leave out verificationProgressPercentage, or wait \
                     for a later stage",
                    qname(&k)
                ),
            );
        }
        // The schema's annotation says the percentage "Only applies when
        // the verificationToWaitFor attribute is 'queued' or
        // 'executing'" (XTCE 1.3 schema, line 2244; contradictory 67): at
        // another stage it has no effect, so it isn't reported.
        let applies = PERCENT_STAGES.contains(&wait);
        if il.verification_progress_percentage.is_some() && !applies {
            self.warn(format!(
                "{where_}: verificationProgressPercentage with \
                 verificationToWaitFor {}, where the schema says it applies \
                 only to queued or executing; it has no effect, and is left \
                 out",
                wait.as_str()
            ));
        }
        Ok(Some(Interlock {
            by: qname(&k),
            scope,
            wait_for: wait.as_str().to_string(),
            percent: il.verification_progress_percentage.filter(|_| applies),
            suspendable: il.suspendable.unwrap_or(false),
        }))
    }

    /// Reads a meta-command's own parameters to set.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key.
    ///
    /// # Returns
    ///
    /// Each, in order.
    ///
    /// # Errors
    ///
    /// Unsupported, if a name doesn't resolve (see [`super::unresolved`]);
    /// Invalid, if a NewValue doesn't fit its
    /// parameter's type (one of an enumerated type that names no label of
    /// it among them), or a Derivation is malformed or uses a value
    /// that isn't a number; Unsupported, under `--resolve-open
    /// command-alarm-check:reject`, the default, for one that sets a
    /// value whose type, one a CommandMetaData defines, has an alarm
    /// (undefined 153).
    fn own_to_set(&mut self, key: &Key) -> Result<Vec<ParameterToSet>> {
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let Some(list) = &mc.parameter_to_set_list else {
            return Ok(Vec::new());
        };
        let scope = self.arg_scope(key, &[])?;
        let mut out = Vec::new();
        for p in &list.parameter_to_set {
            let where_ = format!(
                "meta-command {}: ParameterToSet {}",
                qname(key),
                p.parameter_ref.trim()
            );
            let (parameter, vt) =
                self.param_data(&p.parameter_ref, 0, true, &path, &where_)?;
            self.check_read_only(&parameter, &where_)?;
            let alarmed = vt.as_deref().is_some_and(command_alarm);
            if alarmed && self.resolve.is("command-alarm-check", "reject") {
                return rejected(
                    "command-alarm-check",
                    &where_,
                    "it sets a value whose type is a parameter type of \
                     CommandMetaData with an alarm, and XTCE doesn't say \
                     whether the alarm of a value set rather than decoded \
                     is checked (undefined 153)",
                );
            }
            if vt.as_deref().is_some_and(command_custom)
                && self.resolve.is("command-alarm-check", "decode-only")
            {
                return decode_only_custom(&where_, "it sets");
            }
            let check_alarm =
                alarmed && self.resolve.is("command-alarm-check", "on-set");
            let value = match &p.choice {
                x::ParameterToSetChoice::NewValue(v) => {
                    if let Some(vt) = &vt {
                        let here = format!("{where_}: NewValue");
                        // The value's type must match the parameter's,
                        // as the appinfo of ParameterToSetType makes a
                        // rule (XTCE 1.3 schema, line 2256), so a value
                        // of an enumerated type that is no label of it
                        // is invalid (contradictory 10).
                        let label = tcsxtce::numtext::xml_trim(v);
                        if vt.kind == "enum"
                            && !vt.labels.iter().any(|l| l.label == label)
                        {
                            return crate::model::invalid(
                                super::criteria::not_a_label(vt, v, &here),
                            );
                        }
                        check_value(vt, true, v, &parameter, &here, self)?;
                    }
                    SetValue::Value(v.clone())
                }
                x::ParameterToSetChoice::Derivation(d) => {
                    let here = format!("{where_}: Derivation");
                    SetValue::Derivation(self.derivation(
                        d,
                        (&parameter, vt.as_deref()),
                        &scope,
                        &path,
                        &here,
                    )?)
                }
            };
            out.push(ParameterToSet {
                by: qname(key),
                parameter,
                value,
                set_on: p
                    .set_on_verification
                    .unwrap_or(x::VerifierEnumerationType::Complete)
                    .as_str()
                    .to_string(),
                // Filled in by failed_sets, once the meta-command's
                // verifiers are known.
                failed_when: None,
                check_alarm,
            });
        }
        Ok(out)
    }

    /// Refuses a ParameterToSet of a parameter whose `readOnly` is true,
    /// under `--resolve-open read-only-set:reject`, the only reading
    /// (incomplete 28): the schema says such a parameter is not settable
    /// by anything that doesn't represent its data source, and the user
    /// decided (2026-12-25, Q473) that a meta-command's ParameterToSet
    /// doesn't, so that no reading accepting it is reasonable.
    ///
    /// # Arguments
    ///
    /// * `parameter` - The parameter set.
    /// * `where_`    - The ParameterToSet, for the message.
    ///
    /// # Errors
    ///
    /// Unsupported, if the parameter's `readOnly` is true.
    fn check_read_only(
        &self,
        parameter: &ParamRef,
        where_: &str,
    ) -> Result<()> {
        let key = super::unqname(&parameter.parameter);
        let read_only = self.params.get(&key).is_some_and(|(_, p)| {
            p.parameter_properties
                .as_ref()
                .and_then(|pp| pp.read_only)
                .unwrap_or(false)
        });
        if !read_only {
            return Ok(());
        }
        crate::resolve::rejected_only(
            "read-only-set",
            where_,
            &format!(
                "it sets parameter {}, whose readOnly is true; the XTCE \
                 schema says such a parameter can't be set by anything \
                 that doesn't represent its data source, and a command's \
                 ParameterToSet doesn't (incomplete 28); remove the \
                 ParameterToSet, or make the parameter's readOnly false",
                parameter.parameter
            ),
        )
    }

    /// Reads a ParameterToSet's Derivation, checking its shape as a
    /// MathOperation's is checked and that each value it uses is a number
    /// (undefined 56).
    ///
    /// # Arguments
    ///
    /// * `d`      - The Derivation.
    /// * `set`    - The parameter being set, and its type, which a
    ///              ThisParameterOperand uses.
    /// * `scope`  - The meta-command's arguments, with its bases'.
    /// * `path`   - The SpaceSystem it is written in.
    /// * `where_` - Where it is, for error messages.
    ///
    /// # Returns
    ///
    /// Its items, in order.
    ///
    /// # Errors
    ///
    /// Unsupported, if a name doesn't resolve (see [`super::unresolved`]);
    /// Invalid, if it is malformed or a value isn't a number.
    fn derivation(
        &mut self,
        d: &x::ArgumentMathOperationType,
        set: (&ParamRef, Option<&crate::model::VType>),
        scope: &super::commands::ArgScope<'a>,
        path: &Key,
        where_: &str,
    ) -> Result<Vec<Postfix>> {
        use x::ArgumentMathOperationChoice as A;
        let mut shape = Vec::new();
        let mut out = Vec::new();
        for item in &d.items {
            match item {
                A::ValueOperand(v) => {
                    shape.push(MItem::Value(v));
                    out.push(Postfix::Value(v.clone()));
                }
                A::ThisParameterOperand(_) => {
                    if let Some(vt) = set.1 {
                        self.math_operand(vt, true, &set.0.parameter, where_)?;
                    }
                    shape.push(MItem::Operand);
                    out.push(Postfix::This);
                }
                A::Operator(o) => {
                    shape.push(MItem::Op(o.as_str()));
                    out.push(Postfix::Operator(o.as_str().to_string()));
                }
                A::ParameterInstanceRefOperand(r) => {
                    let calibrated = r.use_calibrated_value.unwrap_or(true);
                    let (pref, vt) = self.param_data(
                        &r.parameter_ref,
                        r.instance.unwrap_or(0),
                        calibrated,
                        path,
                        where_,
                    )?;
                    if let Some(vt) = &vt {
                        self.math_operand(
                            vt,
                            calibrated,
                            &pref.parameter,
                            where_,
                        )?;
                    }
                    shape.push(MItem::Operand);
                    out.push(Postfix::Parameter(pref));
                }
                A::ArgumentInstanceRefOperand(r) => {
                    let name = r.argument_ref.trim();
                    let vt = self.arg_type(scope, name, where_)?;
                    let calibrated = r.use_calibrated_value.unwrap_or(true);
                    self.math_operand(&vt, calibrated, name, where_)?;
                    shape.push(MItem::Operand);
                    out.push(Postfix::Argument(name.to_string()));
                }
            }
        }
        self.math_operation(&shape, path, where_)?;
        Ok(out)
    }

    /// Combines the parameters to set along a meta-command's chain
    /// (contradictory 75): "New Parameters to Set are appended to the Base
    /// Command list" (XTCE 1.3, 6.1.3.2.9, p. 15; XTCE 1.3 schema, line
    /// 2282), the root's first. A derived command's entry for a parameter
    /// a base sets overrides the base's, as the Element Description's
    /// Table 4-20 says (660.1-G-2, p. 4-165), where the normative texts
    /// say nothing of it; being the derived command's, it goes among the
    /// derived command's entries, the base's dropped.
    ///
    /// # Arguments
    ///
    /// * `lists` - Each one's own, the meta-command's first and then each
    ///             base's in turn.
    ///
    /// # Returns
    ///
    /// The combined list.
    fn inherit_to_set(lists: Vec<Vec<ParameterToSet>>) -> Vec<ParameterToSet> {
        let mut out: Vec<ParameterToSet> = Vec::new();
        for level in lists.into_iter().rev() {
            // The bases' entries, which this level's may override.
            let mut before = out.len();
            for p in level {
                let at = out[..before]
                    .iter()
                    .position(|o| same(&o.parameter, &p.parameter));
                if let Some(i) = at {
                    out.remove(i);
                    before -= 1;
                }
                out.push(p);
            }
        }
        out
    }

    /// Reads a meta-command's own parameters whose alarms it suspends.
    ///
    /// # Arguments
    ///
    /// * `key` - The meta-command's key.
    ///
    /// # Returns
    ///
    /// Each, in order.
    ///
    /// # Errors
    ///
    /// Unsupported, if a name doesn't resolve (see [`super::unresolved`]);
    /// Invalid, if suspenseTime isn't a duration.
    fn own_suspensions(&mut self, key: &Key) -> Result<Vec<AlarmSuspension>> {
        let (path, mc) = self.mcs.get(key).unwrap().clone();
        let Some(list) = &mc.parameters_to_suspend_alarms_on_set else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for p in &list.parameter_to_suspend_alarms_on {
            let where_ = format!(
                "meta-command {}: ParameterToSuspendAlarmsOn {}",
                qname(key),
                p.parameter_ref.trim()
            );
            let (parameter, _) =
                self.param_data(&p.parameter_ref, 0, true, &path, &where_)?;
            let time = length(&p.suspense_time, "suspenseTime", &where_)?;
            out.push(AlarmSuspension {
                by: qname(key),
                parameter,
                time,
                trigger_on: p
                    .verifier_to_trigger_on
                    .unwrap_or_default()
                    .as_str()
                    .to_string(),
            });
        }
        Ok(out)
    }

    /// Rejects, as `--resolve-open stage-without-verifier:reject` asks,
    /// an Interlock or an alarm suspension that waits for a stage which
    /// none of the meta-command's verifiers, with its bases', checks
    /// (incomplete 12), and a parameter to set at such a stage other than
    /// `complete` on a meta-command that has some verifiers (the user,
    /// 2026-12-27, Q-180-1, and 2026-12-31, Q-dp-3), and, as
    /// `verifier-restricted:reject` asks, an Interlock or an alarm
    /// suspension whose stage is reached as a verifier with an
    /// ArgumentRestrictionList says (undefined 156), and, under
    /// `verifier-restricted:present-always`, as
    /// `restricted-stage-empty:reject` asks, the same one, as nothing
    /// says what the wait does when the command is sent with argument
    /// values every such verifier's list leaves out (undefined 157), and
    /// both of these for a parameter to set at such a stage too (the
    /// user, 2026-12-30, Q-asv-1 and Q-asv-2). The
    /// Element Description takes a stage with no verifier as completed
    /// for a parameter to set (660.1-G-2 4.4.5.3.7), but doesn't say
    /// when; under `stage-without-verifier:assumed` it is reached when the
    /// stage before it is. A parameter to set on a meta-command with no
    /// verifiers at all is never refused here, as the Element Description
    /// takes such a command to have completed; nor is one at `complete`
    /// on a meta-command with verifiers but no CompleteVerifier, which
    /// the schema sets once all the command's verifications have passed
    /// (`ParameterToSetType`, XTCE 1.3 lines 2255 and 2274; the user,
    /// 2026-12-31, Q-dp-3), a FailedVerifier, which isn't a step in the
    /// order of stages, not counting. It is walked back like an
    /// `assumed` one, for the restricted verifiers of the stages before
    /// it. `release`, which
    /// no verifier checks, and `failed`, which isn't a step in the order
    /// of stages, are never refused here; nor is an alarm suspension of a
    /// meta-command with no verifiers at all, its bases' included, which
    /// the Element Description takes to have been released (660.1-G-2
    /// 4.4.5.3.8), and so starts at its release. The Interlock of such a
    /// meta-command is refused like any other (the user, 2026-12-25,
    /// Q478): the Element Description says nothing of an Interlock
    /// waiting for a stage with no verifier, and has the Interlock "tied
    /// to a verifier" (4.4.5.3.5.5); under
    /// `stage-without-verifier:assumed` it is released when the command
    /// is, each stage being reached in turn from release.
    ///
    /// Under `stage-without-verifier:failed-windows-close` (the user,
    /// 2027-01-01, Q-dp-15) a parameter to set at `complete` on a
    /// meta-command whose only verifiers, its bases' included, are
    /// FailedVerifiers is set once every FailedVerifier's check window has
    /// closed without its condition holding, and not at all if one holds,
    /// as the command then failed; where a FailedVerifier has an
    /// ArgumentRestrictionList, `verifier-restricted` is reached, as
    /// whether its window is waited for depends on it. Everything else
    /// is refused under it as under `reject`.
    ///
    /// A stage is reached as a restricted verifier says where every
    /// verifier of it has an ArgumentRestrictionList; under
    /// `stage-without-verifier:assumed` a stage with no verifier is
    /// reached when the stage before it is, and so the stages before it
    /// are looked at in turn, back to the first that has a verifier.
    ///
    /// # Arguments
    ///
    /// * `key`       - The meta-command's key.
    /// * `verifiers` - Its verifiers, its bases' combined with its own.
    /// * `sending`   - What it gives about sending it, with its bases'.
    ///
    /// # Errors
    ///
    /// Unsupported, if one is rejected.
    pub(super) fn stages_without_verifiers(
        &self,
        key: &Key,
        verifiers: &[Verifier],
        sending: &Sending,
    ) -> Result<()> {
        // failed-windows-close reads only a parameter to set at complete
        // on a meta-command whose only verifiers are FailedVerifiers, and
        // refuses everything else as reject does.
        let windows = self
            .resolve
            .is("stage-without-verifier", "failed-windows-close");
        let missing_refused =
            self.resolve.is("stage-without-verifier", "reject") || windows;
        // A meta-command with no verifiers at all is taken to have been
        // released, as the Element Description settles for its alarm
        // suspensions (4.4.5.3.8), which so start at release. Its
        // Interlock is still looked at below.
        let unverified = verifiers.is_empty();
        // Each wait: what waits, its attribute, the stage, and whether it
        // is a parameter to set.
        let mut waiting: Vec<(String, &str, &str, bool)> = Vec::new();
        if let Some(il) = &sending.interlock {
            waiting.push((
                format!("its Interlock (given by {})", il.by),
                "verificationToWaitFor",
                &il.wait_for,
                false,
            ));
        }
        let suspensions: &[AlarmSuspension] = if unverified {
            &[]
        } else {
            &sending.suspensions
        };
        for s in suspensions {
            waiting.push((
                format!(
                    "its ParameterToSuspendAlarmsOn {} (given by {})",
                    s.parameter.parameter, s.by
                ),
                "verifierToTriggerOn",
                &s.trigger_on,
                false,
            ));
        }
        // A parameter to set on a meta-command with no verifiers at all is
        // the Element Description's (4.4.5.3.7), set as the command is
        // taken to complete; on one with some, the point is the user's
        // (2026-12-27, Q-180-1).
        let to_set: &[ParameterToSet] =
            if unverified { &[] } else { &sending.to_set };
        for s in to_set {
            waiting.push((
                format!(
                    "its ParameterToSet {} (given by {})",
                    s.parameter.parameter, s.by
                ),
                "setOnVerification",
                &s.set_on,
                true,
            ));
        }
        // Whether the meta-command has a verifier of a stage in the order,
        // which a parameter to set at complete waits for.
        let staged = verifiers.iter().any(|v| v.stage != "Failed");
        // Its FailedVerifiers, when they are its only verifiers.
        let only_failed: Vec<&Verifier> = if staged {
            Vec::new()
        } else {
            verifiers.iter().filter(|v| v.stage == "Failed").collect()
        };
        for (what, attribute, stage, setting) in waiting {
            if windows
                && setting
                && stage == "complete"
                && !only_failed.is_empty()
            {
                // Set once every FailedVerifier's window has closed
                // without its condition holding (Q-dp-15); which windows
                // are waited for depends on whether a restricted one is
                // present (undefined 156).
                let restricted =
                    only_failed.iter().find(|v| !v.arguments.is_empty());
                if let Some(v) = restricted {
                    if self.resolve.is("verifier-restricted", "reject") {
                        return rejected(
                            "verifier-restricted",
                            &format!("meta-command {}", qname(key)),
                            &format!(
                                "{what} is made at the stage \
                                 {attribute}=\"{stage}\", which under \
                                 stage-without-verifier:failed-windows-close \
                                 is reached once every FailedVerifier's \
                                 check window has closed, but its \
                                 FailedVerifier (given by {}) has an \
                                 ArgumentRestrictionList, and XTCE doesn't \
                                 say whether the command has that verifier \
                                 when it is sent with argument values the \
                                 list leaves out (undefined 156)",
                                v.by
                            ),
                        );
                    }
                }
                continue;
            }
            let Some(mut at) = STAGES.iter().position(|(s, _)| *s == stage)
            else {
                continue;
            };
            // A parameter to set at complete is set once the command's
            // verifications have all passed, as the schema says
            // (incomplete 12; the user, 2026-12-31, Q-dp-3): no missing
            // verifier refuses it.
            let missing_refused =
                missing_refused && !(setting && stage == "complete" && staged);
            loop {
                let element = STAGES[at].1;
                let stage_of = &element[..element.len() - "Verifier".len()];
                let of: Vec<&Verifier> =
                    verifiers.iter().filter(|v| v.stage == stage_of).collect();
                if of.iter().any(|v| v.arguments.is_empty()) {
                    break;
                }
                if !of.is_empty() {
                    // How the message names what is at the stage, and what
                    // XTCE leaves unsaid of it.
                    let (verb, unsaid) = if setting {
                        (
                            "is made at",
                            "whether or when the parameter is set if",
                        )
                    } else {
                        ("waits for", "what the wait does when")
                    };
                    if self.resolve.is("verifier-restricted", "reject") {
                        return rejected(
                            "verifier-restricted",
                            &format!("meta-command {}", qname(key)),
                            &format!(
                                "{what} {verb} the stage \
                                 {attribute}=\"{stage}\", which is reached \
                                 as its {element} (given by {}) says, but \
                                 that verifier has an \
                                 ArgumentRestrictionList, and XTCE doesn't \
                                 say whether the command has the verifier \
                                 when it is sent with argument values the \
                                 list leaves out (undefined 156)",
                                of[0].by
                            ),
                        );
                    }
                    // Under present-always the verifiers count as present,
                    // and undefined 157 is reached: what the wait does, or
                    // whether the parameter is set, when the values sent
                    // leave every one of them out.
                    // never-reached and released-at-timeout aren't built
                    // yet, so reject, the only one taken, refuses it.
                    return rejected(
                        "restricted-stage-empty",
                        &format!("meta-command {}", qname(key)),
                        &format!(
                            "{what} {verb} the stage \
                             {attribute}=\"{stage}\", which is reached as \
                             its {element} (given by {}) says, and every \
                             verifier of that stage has an \
                             ArgumentRestrictionList; under \
                             verifier-restricted:present-always each still \
                             counts, but XTCE doesn't say {unsaid} the \
                             command is sent with argument values \
                             every such list leaves out (undefined 157). Its \
                             readings never-reached and released-at-timeout \
                             aren't built yet; to read the document, give \
                             the stage a verifier with no \
                             ArgumentRestrictionList",
                            of[0].by
                        ),
                    );
                }
                if missing_refused && unverified {
                    return self.stage_refused(
                        key,
                        &["assumed"],
                        &format!(
                            "{what} waits for the stage \
                             {attribute}=\"{stage}\", but neither the \
                             meta-command nor any base it extends gives a \
                             VerifierSet with any verifier, so nothing \
                             tells when that stage is reached; the Element \
                             Description takes a command with no verifiers \
                             to have been released, but says nothing of an \
                             Interlock waiting for a later stage \
                             (incomplete 12). Give the meta-command a \
                             {element}, or have its Interlock wait for \
                             release"
                        ),
                    );
                }
                if missing_refused && setting {
                    // failed-windows-close reads a parameter to set at
                    // complete on a meta-command with FailedVerifiers
                    // alone.
                    let offered: &[&str] =
                        if stage == "complete" && !only_failed.is_empty() {
                            &["assumed", "failed-windows-close"]
                        } else {
                            &["assumed"]
                        };
                    return self.stage_refused(
                        key,
                        offered,
                        &format!(
                            "{what} is made at the stage \
                             {attribute}=\"{stage}\", but neither the \
                             meta-command nor any base it extends gives a \
                             {element}, so nothing tells when that stage \
                             is reached; the Element Description takes \
                             such a stage as completed, but doesn't say \
                             when (incomplete 12). Give the meta-command a \
                             {element}, or set the parameter at a stage a \
                             verifier checks"
                        ),
                    );
                }
                if missing_refused {
                    return self.stage_refused(
                        key,
                        &["assumed"],
                        &format!(
                            "{what} waits for the stage \
                             {attribute}=\"{stage}\", but neither the \
                             meta-command nor any base it extends gives a \
                             {element}, so nothing tells when that stage \
                             is reached; XTCE takes such a stage as \
                             completed only for a parameter to set, and \
                             doesn't say when (incomplete 12)"
                        ),
                    );
                }
                // Under stage-without-verifier:assumed, the stage is
                // reached when the one before it is; the first is reached
                // when release is.
                if at == 0 {
                    break;
                }
                at -= 1;
            }
        }
        Ok(())
    }

    /// Refuses a wait or a parameter to set at a stage no verifier
    /// checks, as `--resolve-open stage-without-verifier:reject` does, and
    /// `failed-windows-close` does for everything but the one case it
    /// reads, offering the resolutions that read it.
    ///
    /// # Arguments
    ///
    /// * `key`     - The meta-command's key.
    /// * `offered` - The resolutions that read it: `assumed`, with
    ///               `failed-windows-close` for the case that reads.
    /// * `what`    - What is refused, and why.
    ///
    /// # Returns
    ///
    /// Never.
    ///
    /// # Errors
    ///
    /// Always Unsupported, naming the resolution given and `assumed`.
    fn stage_refused(
        &self,
        key: &Key,
        offered: &[&str],
        what: &str,
    ) -> Result<()> {
        let tag = "stage-without-verifier";
        let where_ = format!("meta-command {}", qname(key));
        refused_under(&self.resolve, tag, &where_, what, offered)
    }

    /// Says when each of a meta-command's parameters to set whose
    /// setOnVerification is `failed` is made, as `--resolve-open
    /// set-on-failed` (undefined 154) and `set-on-failed-unverified`
    /// (undefined 155) read it, refusing it where either is left to
    /// refuse it. set-on-failed is reached by every such parameter to
    /// set; set-on-failed-unverified by one on a meta-command that has no
    /// FailedVerifier, its bases' included. Where every FailedVerifier
    /// has an ArgumentRestrictionList, `verifier-restricted` (undefined
    /// 156) is reached too: refused under its reject, and under
    /// present-always the FailedVerifier counts whatever its list, as a
    /// verifier of a stage does for `stage-without-verifier`.
    ///
    /// # Arguments
    ///
    /// * `key`       - The meta-command's key.
    /// * `verifiers` - Its verifiers, its bases' combined with its own.
    /// * `sending`   - What it gives about sending it, with its bases',
    ///                 whose parameters to set get their `failed_when`.
    ///
    /// # Errors
    ///
    /// Unsupported, under `set-on-failed:reject`, the default, for any
    /// parameter to set at `failed`, and under
    /// `set-on-failed-unverified:reject`, the default, for one on a
    /// meta-command without a FailedVerifier, and under
    /// `verifier-restricted:reject`, the default, for one on a
    /// meta-command whose every FailedVerifier has an
    /// ArgumentRestrictionList.
    pub(super) fn failed_sets(
        &self,
        key: &Key,
        verifiers: &[Verifier],
        sending: &mut Sending,
    ) -> Result<()> {
        let failed: Vec<&Verifier> =
            verifiers.iter().filter(|v| v.stage == "Failed").collect();
        let has_failed = !failed.is_empty();
        let restricted =
            has_failed && failed.iter().all(|v| !v.arguments.is_empty());
        for s in sending.to_set.iter_mut().filter(|s| s.set_on == "failed") {
            let what = format!(
                "its ParameterToSet {} (given by {}) has \
                 setOnVerification=\"failed\"",
                s.parameter.parameter, s.by
            );
            if self.resolve.is("set-on-failed", "reject") {
                return rejected(
                    "set-on-failed",
                    &format!("meta-command {}", qname(key)),
                    &format!(
                        "{what}, and XTCE doesn't say whether the failed \
                         stage is reached only when the command's \
                         FailedVerifier passes or whenever its \
                         verification ends failed (undefined 154)"
                    ),
                );
            }
            if restricted && self.resolve.is("verifier-restricted", "reject") {
                return rejected(
                    "verifier-restricted",
                    &format!("meta-command {}", qname(key)),
                    &format!(
                        "{what}, and its FailedVerifier (given by {}) has an \
                         ArgumentRestrictionList, and XTCE doesn't say \
                         whether the command has that verifier when it is \
                         sent with argument values the list leaves out \
                         (undefined 156)",
                        failed[0].by
                    ),
                );
            }
            // Only set-on-failed:failed-verifier is built besides reject.
            // Its any-failure reading, to come with end-on-timeout's fails
            // reading, would give FailedWhen::AnyFailure here, where the
            // command has a FailedVerifier, and under
            // set-on-failed-unverified:never where it hasn't.
            s.failed_when = Some(if has_failed {
                FailedWhen::FailedVerifier
            } else if self.resolve.is("set-on-failed-unverified", "never") {
                FailedWhen::Never
            } else if self.resolve.is("set-on-failed-unverified", "assumed") {
                FailedWhen::AtRelease
            } else {
                return rejected(
                    "set-on-failed-unverified",
                    &format!("meta-command {}", qname(key)),
                    &format!(
                        "{what}, but neither the meta-command nor any base \
                         it extends gives a FailedVerifier, and the Element \
                         Description takes the stage of a missing verifier \
                         to be reached, which would set it on a command \
                         that is also taken to complete (undefined 155)"
                    ),
                );
            });
        }
        Ok(())
    }
}

/// The stages a verifier checks, in the order the schema's
/// VerifierSetType gives them and a command reaches them: each as a
/// VerifierEnumerationType value names it, with the element of the
/// verifier that checks it. `release`, which comes before them and no
/// verifier checks, and `failed`, which isn't a step in this order, are
/// left out.
const STAGES: [(&str, &str); 7] = [
    ("transferredToRange", "TransferredToRangeVerifier"),
    ("sentFromRange", "SentFromRangeVerifier"),
    ("received", "ReceivedVerifier"),
    ("accepted", "AcceptedVerifier"),
    ("queued", "QueuedVerifier"),
    ("executing", "ExecutionVerifier"),
    ("complete", "CompleteVerifier"),
];

/// Says whether a value has an alarm of a parameter type a CommandMetaData
/// defines, its own or a member's or element's: one whose alarm on a value
/// set rather than decoded `--resolve-open command-alarm-check` reads
/// (undefined 153).
///
/// # Arguments
///
/// * `vt` - The value's type.
///
/// # Returns
///
/// Whether it has.
fn command_alarm(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Array(e) => command_alarm(&e.elem),
        Encoding::Aggregate(e) => {
            e.members.iter().any(|m| command_alarm(&m.vtype))
        }
        _ => vt.alarm.as_ref().is_some_and(|a| a.command),
    }
}

/// Tells whether a value of a type has a CustomAlarm that a parameter
/// type of CommandMetaData defines, one of its members' or elements'
/// too.
///
/// # Arguments
///
/// * `vt` - The value's type.
///
/// # Returns
///
/// Whether it does.
fn command_custom(vt: &VType) -> bool {
    match &vt.enc {
        Encoding::Array(e) => command_custom(&e.elem),
        Encoding::Aggregate(e) => {
            e.members.iter().any(|m| command_custom(&m.vtype))
        }
        _ => vt
            .alarm
            .as_ref()
            .is_some_and(|a| a.command && a.has_custom()),
    }
}

/// Refuses, under `--resolve-open command-alarm-check:decode-only`, a
/// value set rather than decoded whose type's alarm is a CustomAlarm:
/// the XTCE schema says a CustomAlarm "Will trigger on changes to the
/// containing Parameter" (XTCE 1.3 schema, line 5813; 1.2, line 5434),
/// and a value set changes it, so checking it only on a value decoded
/// contradicts the schema (undefined 153).
///
/// # Arguments
///
/// * `where_` - What sets the value, for the message.
/// * `does`   - What it does to the value, such as "it sets".
///
/// # Returns
///
/// Never.
///
/// # Errors
///
/// Unsupported, always, naming `on-set`, which reads it.
pub(super) fn decode_only_custom<T>(where_: &str, does: &str) -> Result<T> {
    crate::model::unsupported(format!(
        "{where_}: {does} a value whose type is a parameter type of \
         CommandMetaData with a CustomAlarm, which the XTCE schema says \
         triggers on changes to the parameter, so \x02--resolve-open \
         command-alarm-check:decode-only, which checks an alarm only on a \
         value decoded, can't read it (undefined 153); give \x01--resolve-open \
         command-alarm-check:on-set, which checks it each time the value is \
         set"
    ))
}

/// Tells whether two references name the same value.
///
/// # Arguments
///
/// * `a` - One.
/// * `b` - The other.
///
/// # Returns
///
/// Whether they name the same parameter and member path.
fn same(a: &ParamRef, b: &ParamRef) -> bool {
    a.parameter == b.parameter && a.path == b.path
}
