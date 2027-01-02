//! The expressions the generators write, put together once: which runtime
//! function computes what, from what, in what order.  Each language gives
//! only its syntax, by implementing [`Exprs`] (C, Rust and Python) and
//! [`ValueExprs`] (Rust and Python, whose calibrators and sizes are
//! expressions; C's are statements).

use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    ArrayEnc, CalCase, Calibrator, ContextCal, Count, Criterion, Custom,
    DynSize, Expr, Fixed, Local, Mission, PathStep, Records, Seek, Span,
    Spline, TailSeek, Term, Unset, Validity,
};

use super::common::{
    flt, math_value, poly_rounds_correctly, size_span, Lang, Ref,
};

/// Gives how generated code reaches a Local, as a language's `A`.
pub type PlaceOf<'a, A> = &'a (dyn Fn(&Shared<Local>) -> A + Sync + 'a);

/// Gives how the code a writer is writing reaches a value, as absent when
/// the writer reads it as withheld (see [`Exprs::holding`]) and its
/// ValidityCondition doesn't hold: the condition is written in place,
/// itself reading the other values so.
///
/// # Arguments
///
/// * `e`     - The writer.
/// * `list`  - The ValidityConditions of the values that may be withheld,
///             bound to the values `base` reaches.
/// * `base`  - Gives how the code reaches a value itself.
/// * `lc`    - The value.
///
/// # Returns
///
/// How the code reaches it.
pub fn held_place<E: Exprs + Sync>(
    e: &E,
    list: &[Validity],
    base: PlaceOf<'_, E::Acc>,
    lc: &Shared<Local>,
) -> E::Acc {
    let acc = base(lc);
    if !e.held_read(lc) {
        return acc;
    }
    let invalid = list.iter().find(|v| v.1 == *lc).map(|v| {
        let inner = e.holding(true, Some(*lc));
        let p = |x: &Shared<Local>| held_place(&inner, list, base, x);
        inner.invalid_expr(lc, &v.2, &p)
    });
    e.held_acc(acc, lc, invalid.as_deref())
}

/// A number of bits, or a count, that generated code computes: the
/// arithmetic of sizes, spans and seeks, decided once for every
/// language.
#[derive(Debug)]
pub enum Amount<'a> {
    /// A constant.
    Const(i64),
    /// The size or count a value gives.
    Dyn(&'a DynSize),
    /// The bits of a Span: its count, the bits of each element, the
    /// bits between them, and whether they are rounded up to whole bytes
    /// (padded binary data, incomplete 6).
    Span(Box<Amount<'a>>, i64, Box<Amount<'a>>, bool),
    /// An amount less a constant.
    Less(Box<Amount<'a>>, i64),
    /// A constant plus an amount.
    Plus(i64, Box<Amount<'a>>),
    /// One amount less another.
    Minus(Box<Amount<'a>>, Box<Amount<'a>>),
    /// One amount plus another.
    Sum(Box<Amount<'a>>, Box<Amount<'a>>),
}

impl<'a> Amount<'a> {
    /// Gives a count or gap: a number, or the size a value gives.
    ///
    /// # Arguments
    ///
    /// * `c` - The count.
    ///
    /// # Returns
    ///
    /// The amount.
    pub fn count(c: &'a Count) -> Self {
        match c {
            Count::Int(n) => Amount::Const(*n),
            Count::Dyn(d) => Amount::Dyn(d),
        }
    }

    /// Gives the bits a fixed value takes, all its repeats and the gaps
    /// between them.
    ///
    /// # Arguments
    ///
    /// * `f` - The fixed value.
    ///
    /// # Returns
    ///
    /// The amount.
    pub fn fixed(f: &'a Fixed) -> Self {
        Amount::Span(
            Box::new(Amount::count(&f.count)),
            f.bits,
            Box::new(Amount::count(&f.gap)),
            false,
        )
    }

    /// Gives the bits of a Span.
    ///
    /// # Arguments
    ///
    /// * `sp` - The Span.
    ///
    /// # Returns
    ///
    /// The amount.
    pub fn span(sp: &'a Span) -> Self {
        Amount::Span(
            Box::new(Amount::count(&sp.count)),
            sp.each,
            Box::new(Amount::count(&sp.gap)),
            sp.whole,
        )
    }

    /// Gives the offset of a Seek: its offset, less the bits it backs up,
    /// the bits of its span and the distance a value gives.
    ///
    /// # Arguments
    ///
    /// * `s` - The Seek.
    ///
    /// # Returns
    ///
    /// The amount, in bits.
    pub fn offset(s: &'a Seek) -> Self {
        let x = match &s.offset {
            Count::Int(o) => Amount::Const(o - s.back),
            Count::Dyn(d) if s.back != 0 => {
                Amount::Less(Box::new(Amount::Dyn(d)), s.back)
            }
            Count::Dyn(d) => Amount::Dyn(d),
        };
        let x = s.spans.iter().fold(x, |x, sp| {
            Amount::Minus(Box::new(x), Box::new(Amount::span(sp)))
        });
        s.dists.iter().fold(x, |x, d| {
            Amount::Minus(Box::new(x), Box::new(Amount::Dyn(d)))
        })
    }

    /// Gives the bits a TailSeek goes back from the end.
    ///
    /// # Arguments
    ///
    /// * `t` - The TailSeek.
    ///
    /// # Returns
    ///
    /// The amount.
    pub fn tail(t: &'a TailSeek) -> Self {
        let mut spans = t.spans.iter();
        let x = match spans.next() {
            Some(sp) => Amount::Plus(t.back, Box::new(Amount::span(sp))),
            None => Amount::Const(t.back),
        };
        let x = spans.fold(x, |x, sp| {
            Amount::Sum(Box::new(x), Box::new(Amount::span(sp)))
        });
        t.dists
            .iter()
            .fold(x, |x, d| Amount::Sum(Box::new(x), Box::new(Amount::Dyn(d))))
    }
}

/// Gives the expression rounding a number of bits up to whole bytes, the
/// same in Rust, C and Python, for binary data that occupies the rest of
/// its last byte where it is padded (incomplete 6).
///
/// # Arguments
///
/// * `bits` - The expression for the bits, a non-negative whole number.
///
/// # Returns
///
/// The expression.
pub fn up_to_byte(bits: &str) -> String {
    format!("({bits} + (8 - {bits} % 8) % 8)")
}

/// How a language writes MathOperation trees and criteria.
pub trait Exprs {
    /// How the language's code reaches a Local.
    type Acc;

    /// Gives the records of the model.
    ///
    /// # Returns
    ///
    /// The records.
    fn recs(&self) -> &Records;

    /// Gives the language.
    ///
    /// # Returns
    ///
    /// The language.
    fn lang(&self) -> Lang;

    /// Gives the compiled mission.
    ///
    /// # Returns
    ///
    /// The mission.
    fn mission(&self) -> &Mission;

    /// Gives the expression for a member or element of a Local's value.
    ///
    /// # Arguments
    ///
    /// * `lc`   - The Local.
    /// * `acc`  - How the code reaches it.
    /// * `path` - The member names and Indexes leading to the part.
    ///
    /// # Returns
    ///
    /// The expression.
    fn member(
        &self,
        lc: &Shared<Local>,
        acc: &Self::Acc,
        path: &[PathStep],
    ) -> String;

    /// Gives the expression for the raw value a value keeps beside it, or
    /// that of a member or element of it (see `Local::raw`), for a
    /// MathOperationCalibrator's operand with `useCalibratedValue` false.
    ///
    /// # Arguments
    ///
    /// * `lc`   - The value's Local.
    /// * `acc`  - How the code reaches the value, in which an element is
    ///            reached.
    /// * `path` - The member names and Indexes leading to the part; empty
    ///            for the whole value.
    ///
    /// # Returns
    ///
    /// The expression.
    fn kept_raw(
        &self,
        lc: &Shared<Local>,
        acc: &Self::Acc,
        path: &[PathStep],
    ) -> String;

    /// Gives the runtime's call computing a MathOperator that isn't plain
    /// arithmetic.
    ///
    /// # Arguments
    ///
    /// * `op` - The operator, as XTCE writes it.
    /// * `a`  - The expression for its first operand.
    /// * `b`  - The expression for its second, `0.0` for one with one.
    ///
    /// # Returns
    ///
    /// The call.
    fn math_call(&self, op: &str, a: &str, b: &str) -> String;

    /// Gives the runtime's call computing a MathOperator, `+`, `-` and `*`
    /// among them, that fails where XTCE leaves the operation undefined,
    /// as `--resolve-open undefined-arithmetic:runtime-error` asks
    /// (undefined 47).
    ///
    /// # Arguments
    ///
    /// * `op` - The operator, as XTCE writes it.
    /// * `a`  - The expression for its first operand.
    /// * `b`  - The expression for its second, `0.0` for one with one.
    /// * `f`  - The field's or algorithm's name, as a string literal, for
    ///          the error.
    ///
    /// # Returns
    ///
    /// The call, failing as the language's fallible calls do.
    fn math_call_defined(&self, op: &str, a: &str, b: &str, f: &str) -> String;

    /// Says whether an operation XTCE leaves undefined fails, as
    /// `--resolve-open undefined-arithmetic:runtime-error` asks, rather
    /// than giving its floating-point result.
    ///
    /// # Returns
    ///
    /// Whether it does.
    fn undefined_fails(&self) -> bool {
        super::common::undefined_fails(self.mission())
    }

    /// Gives a copy of the writer whose criteria read each field marked
    /// [`Local::withheld`] as absent when its ValidityCondition doesn't
    /// hold, as `--resolve-open validity-effect:withhold` reads it
    /// (undefined 119), but for one, which its own condition reads as it
    /// is; or, with `on` false, one that reads every field as it is.
    ///
    /// # Arguments
    ///
    /// * `on`     - Whether to read fields as withheld.
    /// * `except` - The field read as it is.
    ///
    /// # Returns
    ///
    /// The writer.
    fn holding(&self, on: bool, except: Option<Shared<Local>>) -> Self
    where
        Self: Sized;

    /// Says whether the criteria being written read a value as withheld
    /// when its ValidityCondition doesn't hold (see [`Exprs::holding`]).
    ///
    /// # Arguments
    ///
    /// * `lc` - The value.
    ///
    /// # Returns
    ///
    /// Whether they do.
    fn held_read(&self, lc: &Shared<Local>) -> bool;

    /// Gives how the code reaches a value that is absent when it is
    /// withheld, as an optional value is reached.
    ///
    /// # Arguments
    ///
    /// * `acc`     - How the code reaches the value itself.
    /// * `lc`      - The value.
    /// * `invalid` - The boolean expression true when its ValidityCondition
    ///               is evaluated and doesn't hold, or `None` when it has
    ///               none the packet evaluates.
    ///
    /// # Returns
    ///
    /// How the code reaches it.
    fn held_acc(
        &self,
        acc: Self::Acc,
        lc: &Shared<Local>,
        invalid: Option<&str>,
    ) -> Self::Acc;

    /// Gives the boolean expression true when a field's ValidityCondition
    /// is evaluated, the field and every value it reads present, and
    /// doesn't hold.
    ///
    /// # Arguments
    ///
    /// * `lc`    - The field.
    /// * `terms` - The condition's criteria, bound.
    /// * `place` - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The expression.
    fn invalid_expr(
        &self,
        lc: &Shared<Local>,
        terms: &[Term],
        place: PlaceOf<'_, Self::Acc>,
    ) -> String;

    /// Gives the operator joining terms of which all, or any, must hold.
    ///
    /// # Arguments
    ///
    /// * `any` - Whether any must, rather than all.
    ///
    /// # Returns
    ///
    /// The operator, with a space each side.
    fn joiner(&self, any: bool) -> &'static str;

    /// Gives the language's boolean constant.
    ///
    /// # Arguments
    ///
    /// * `b` - The value.
    ///
    /// # Returns
    ///
    /// The constant, such as `true` or `False`.
    fn truth(&self, b: bool) -> &'static str;

    /// Gives the expression for a custom criterion: false while its hook
    /// isn't set.
    ///
    /// # Arguments
    ///
    /// * `c`     - The criterion.
    /// * `place` - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The boolean expression.
    fn custom(&self, c: &Custom, place: PlaceOf<'_, Self::Acc>) -> String;

    /// Gives the expression for a comparison.
    ///
    /// # Arguments
    ///
    /// * `c`     - The criterion.
    /// * `place` - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The boolean expression. An absent value compares as
    /// `--resolve-open absent-compare` says: false, or as C++'s
    /// `std::optional` does, less than any value.
    fn criterion(&self, c: &Criterion, place: PlaceOf<'_, Self::Acc>)
        -> String;

    /// Gives the expression telling whether the packet holds a value.
    ///
    /// # Arguments
    ///
    /// * `lc`    - The value.
    /// * `place` - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The boolean expression; true for one that is always there.
    fn held(&self, lc: &Shared<Local>, place: PlaceOf<'_, Self::Acc>)
        -> String;

    /// Gives the expression that is one of two, as a condition says.
    ///
    /// # Arguments
    ///
    /// * `cond` - The boolean condition.
    /// * `a`    - The expression where it holds.
    /// * `b`    - The expression where it doesn't.
    ///
    /// # Returns
    ///
    /// The expression.
    fn either(&self, cond: &str, a: &str, b: &str) -> String;

    /// Gives the expression that fails decoding or encoding with
    /// `NoValueYet`, naming (as both the field and the parameter) a
    /// parameter that a condition reads from the table the generated code
    /// keeps, which has no value of it yet (`--resolve-open
    /// no-value-yet-decode:packet-error` or
    /// `no-value-yet-calibrator:packet-error`, undefined 129). It stands
    /// where a boolean or a number would: it fails before giving either.
    ///
    /// # Arguments
    ///
    /// * `lc` - The value read from the table.
    ///
    /// # Returns
    ///
    /// The expression.
    fn no_value_yet(&self, lc: &Shared<Local>) -> String;

    /// Gives the number a MathOperationCalibrator reads from the table the
    /// generated code keeps, its parameter's previous calibrated value
    /// (`--resolve-open calibrated-self:previous-value`), as it is there:
    /// failing with `NoValueYet` while the table has none, as
    /// `no-value-yet-calibrator:packet-error` asks, where the table may
    /// have none.
    ///
    /// # Arguments
    ///
    /// * `lc` - The value read from the table.
    /// * `x`  - The expression for the table's value of it, as the
    ///          language holds a value that may be absent.
    /// * `f`  - The name of the field being calibrated, as a string
    ///          literal, for the error.
    ///
    /// # Returns
    ///
    /// The expression for the value itself.
    fn kept_operand(&self, lc: &Shared<Local>, x: String, f: &str) -> String;

    /// Gives the expression for a comparison as [`Exprs::criterion`] does,
    /// where a value it reads from the table the generated code keeps may
    /// have no value yet, reading it as the value's no-value-yet reading
    /// says (undefined 129): the comparison not holding, holding, or the
    /// packet failing with `NoValueYet`. A value whose reading is
    /// `not-evaluated`, or that the table always has, is read as a value
    /// the packet left out is.
    ///
    /// # Arguments
    ///
    /// * `c`     - The criterion.
    /// * `place` - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The boolean expression.
    fn criterion_read(
        &self,
        c: &Criterion,
        place: PlaceOf<'_, Self::Acc>,
    ) -> String {
        let mut out = self.criterion(c, place);
        let recs = self.recs();
        for lc in std::iter::once(c.local).chain(c.other) {
            let Some(t) = &lc.get(recs).table else {
                continue;
            };
            let none = match t.unset {
                Unset::Absent => continue,
                Unset::False => self.truth(false).to_string(),
                Unset::True => self.truth(true).to_string(),
                Unset::Error => self.no_value_yet(&lc),
            };
            out = self.either(&self.held(&lc, place), &out, &none);
        }
        out
    }

    /// Gives the expression for a comparison whose sides may read other
    /// values where the packet leaves theirs out (see
    /// [`Criterion::fallback`]): the comparison of the first value of
    /// each side that the packet holds, the last where it holds none.
    ///
    /// # Arguments
    ///
    /// * `c`      - The criterion.
    /// * `locals` - The values its first side may still read, in order.
    /// * `others` - The same for its other side; `[None]` for a
    ///              comparison with a constant.
    /// * `place`  - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The boolean expression.
    fn picked(
        &self,
        c: &Criterion,
        locals: &[Shared<Local>],
        others: &[Option<Shared<Local>>],
        place: PlaceOf<'_, Self::Acc>,
    ) -> String {
        if let [first, ..] = locals {
            if locals.len() > 1 {
                let a = self.picked(c, &locals[..1], others, place);
                let b = self.picked(c, &locals[1..], others, place);
                return self.either(&self.held(first, place), &a, &b);
            }
        }
        if let [Some(first), ..] = others {
            if others.len() > 1 {
                let a = self.picked(c, locals, &others[..1], place);
                let b = self.picked(c, locals, &others[1..], place);
                return self.either(&self.held(first, place), &a, &b);
            }
        }
        self.criterion_read(&c.reading(locals[0], others[0]), place)
    }

    /// Gives the expression for a MathOperationCalibrator or MathAlgorithm
    /// tree.
    ///
    /// # Arguments
    ///
    /// * `e`     - The tree.
    /// * `x`     - The expression for the value being calibrated, which
    ///             `Raw` stands for.
    /// * `f`     - The field's or algorithm's name, as a string literal,
    ///             for the error of an operation that is undefined.
    /// * `place` - Gives how the code reaches a Local the tree uses.
    ///
    /// # Returns
    ///
    /// The expression, a double; it fails, as the language's fallible
    /// calls do, where an operation is undefined, under [`undefined_fails`]
    /// (undefined 47), and can't fail otherwise.
    ///
    /// [`undefined_fails`]: Exprs::undefined_fails
    fn math_expr(
        &self,
        e: &Expr,
        x: &str,
        f: &str,
        place: PlaceOf<'_, Self::Acc>,
    ) -> String {
        match e {
            Expr::Const(c) => format!("({})", flt(self.lang(), *c)),
            Expr::Raw => x.into(),
            // Binding makes it a value read from the table.
            Expr::Previous => self.truth(false).into(),
            Expr::Value(r) => {
                let r = r.get(self.recs());
                let lc = r.local.expect("a bound value");
                let x = if r.raw {
                    self.kept_raw(&lc, &place(&lc), &r.member)
                } else {
                    self.member(&lc, &place(&lc), &r.member)
                };
                // A calibrator's previous value, read from the table.
                let x = if lc.get(self.recs()).table.is_some() {
                    self.kept_operand(&lc, x, f)
                } else {
                    x
                };
                math_value(
                    r.vtype.as_ref().expect("a bound value's type"),
                    &x,
                    self.lang(),
                )
            }
            Expr::Op(op, a) => {
                let args: Vec<String> =
                    a.iter().map(|a| self.math_expr(a, x, f, place)).collect();
                if self.undefined_fails() {
                    let b = args.get(1).map_or("0.0", String::as_str);
                    return self.math_call_defined(op, &args[0], b, f);
                }
                if matches!(op.as_str(), "+" | "-" | "*") {
                    return format!("({} {op} {})", args[0], args[1]);
                }
                let b = args.get(1).map_or("0.0", String::as_str);
                self.math_call(op, &args[0], b)
            }
        }
    }

    /// Gives the expression for a criterion or a tree of them.
    ///
    /// # Arguments
    ///
    /// * `t`     - The term.
    /// * `place` - Gives how the code reaches a Local.
    ///
    /// # Returns
    ///
    /// The boolean expression.
    fn term(&self, t: &Term, place: PlaceOf<'_, Self::Acc>) -> String {
        let recs = self.recs();
        let join = |terms: &[Term], any: bool| {
            if terms.is_empty() {
                // All of none hold; any of none doesn't, as a Require
                // that never holds has it (undefined 178).
                return self.truth(!any).to_string();
            }
            terms
                .iter()
                .map(|x| format!("({})", self.term(x, place)))
                .collect::<Vec<_>>()
                .join(self.joiner(any))
        };
        match t {
            Term::AllOf(a) => join(&a.get(recs).terms, false),
            Term::AnyOf(a) => join(&a.get(recs).terms, true),
            Term::Custom(c) => self.custom(c.get(recs), place),
            Term::Criterion(c) => {
                let c = c.get(recs);
                if !c.picks() {
                    return self.criterion_read(c, place);
                }
                let locals: Vec<Shared<Local>> = c.tried(false).collect();
                let others: Vec<Option<Shared<Local>>> = match c.other {
                    Some(_) => c.tried(true).map(Some).collect(),
                    None => vec![None],
                };
                self.picked(c, &locals, &others, place)
            }
        }
    }
}

/// How a language whose calibrations and sizes are expressions writes
/// them.
pub trait ValueExprs: Exprs<Acc = String> + Sized + Sync {
    /// Quotes a field's name, as errors name it.
    ///
    /// # Arguments
    ///
    /// * `lc` - The field's Local.
    ///
    /// # Returns
    ///
    /// The string literal.
    fn name(&self, lc: &Shared<Local>) -> String;

    /// Gives a call of a runtime function.
    ///
    /// # Arguments
    ///
    /// * `f`    - The function's name.
    /// * `args` - The expressions for its arguments.
    ///
    /// # Returns
    ///
    /// The call.
    fn call(&self, f: &str, args: &[&str]) -> String;

    /// Gives a call that may fail, as a value.
    ///
    /// # Arguments
    ///
    /// * `x` - The call.
    ///
    /// # Returns
    ///
    /// The expression, which leaves the function with the call's error.
    fn fallible(&self, x: String) -> String;

    /// Gives a value that may be absent, failing with `Missing` when it
    /// is (`--resolve-open size-absent:runtime-error`).
    ///
    /// # Arguments
    ///
    /// * `x`      - The expression for the value, which may be absent.
    /// * `name`   - Its name, as a string literal, for the error.
    /// * `by_ref` - Whether to give it by reference, for a member to be
    ///              taken from it.
    ///
    /// # Returns
    ///
    /// The expression for the value when it is present.
    fn present(&self, x: &str, name: &str, by_ref: bool) -> String;

    /// Gives a boolean literal.
    ///
    /// # Arguments
    ///
    /// * `b` - The boolean.
    ///
    /// # Returns
    ///
    /// The literal.
    fn boolean(&self, b: bool) -> &'static str;

    /// Gives a constant sequence.
    ///
    /// # Arguments
    ///
    /// * `items` - The expressions for its items.
    ///
    /// # Returns
    ///
    /// The sequence, as the runtime takes it.
    fn list(&self, items: &[String]) -> String;

    /// Gives a double constant.
    ///
    /// # Arguments
    ///
    /// * `x` - The constant.
    ///
    /// # Returns
    ///
    /// The literal.
    fn double(&self, x: f64) -> String;

    /// Gives a 64-bit integer constant.
    ///
    /// # Arguments
    ///
    /// * `n` - The constant.
    ///
    /// # Returns
    ///
    /// The literal.
    fn int64(&self, n: i64) -> String;

    /// Gives a size or count constant.
    ///
    /// # Arguments
    ///
    /// * `n` - The constant.
    ///
    /// # Returns
    ///
    /// The literal.
    fn usize(&self, n: i64) -> String;

    /// Gives a size or count as a 64-bit integer.
    ///
    /// # Arguments
    ///
    /// * `x` - The expression for the size.
    ///
    /// # Returns
    ///
    /// The expression.
    fn to_i64(&self, x: &str) -> String;

    /// Gives a value that gives a size as a double.
    ///
    /// # Arguments
    ///
    /// * `x`    - The expression for the value.
    /// * `wide` - Whether it is an integer of more than 64 bits.
    ///
    /// # Returns
    ///
    /// The expression.
    fn to_f64(&self, x: &str, wide: bool) -> String;

    /// Gives an expression evaluating another with a name bound to a
    /// double.
    ///
    /// # Arguments
    ///
    /// * `var`  - The name.
    /// * `x`    - The expression for its value.
    /// * `body` - The expression using it.
    ///
    /// # Returns
    ///
    /// The expression.
    fn bind(&self, var: &str, x: &str, body: &str) -> String;

    /// Gives the expression failing with Calibration, for a value no
    /// context calibrator's criteria hold for, under `--resolve-open
    /// context-no-match:runtime-error` (undefined 94).
    ///
    /// # Arguments
    ///
    /// * `f` - The field's name, as a string literal.
    ///
    /// # Returns
    ///
    /// The expression.
    fn uncalibrated(&self, f: &str) -> String;

    /// Gives the expression failing with NotInvertible.
    ///
    /// # Arguments
    ///
    /// * `f` - The field's name, as a string literal.
    ///
    /// # Returns
    ///
    /// The expression.
    fn not_invertible(&self, f: &str) -> String;

    /// Joins conditions that all must hold.
    ///
    /// # Arguments
    ///
    /// * `conds` - The boolean expressions.
    ///
    /// # Returns
    ///
    /// The conjunction; true for none.
    fn all(&self, conds: &[String]) -> String;

    /// Gives an expression choosing the first value whose test holds.
    ///
    /// # Arguments
    ///
    /// * `cases`   - Each test and its value, in order.
    /// * `default` - The value when none holds.
    ///
    /// # Returns
    ///
    /// The expression.
    fn chain(&self, cases: &[(String, String)], default: &str) -> String;

    /// Makes an expression from [`ValueExprs::chain`] one that may be an
    /// operand.
    ///
    /// # Arguments
    ///
    /// * `x` - The expression.
    ///
    /// # Returns
    ///
    /// The operand.
    fn operand(&self, x: String) -> String;

    /// Gives a spline's points.
    ///
    /// # Arguments
    ///
    /// * `s` - The spline.
    ///
    /// # Returns
    ///
    /// The sequence of (raw, calibrated) pairs.
    fn points(&self, s: &Spline) -> String {
        let p: Vec<String> = s
            .points
            .iter()
            .map(|(a, b)| {
                format!("({}, {})", flt(self.lang(), *a), flt(self.lang(), *b))
            })
            .collect();
        self.list(&p)
    }

    /// Gives the expression calibrating a raw value.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The calibrator, or `None` for none.
    /// * `x`     - The expression for the raw value, a double.
    /// * `f`     - The field's name, as a string literal, for errors.
    /// * `place` - Gives the expression for a Local that the calibrator
    ///             uses.
    ///
    /// # Returns
    ///
    /// The expression for the engineering value, `x` itself without a
    /// calibrator; a spline's fails with Calibration when the value is
    /// outside it.
    fn apply_cal(
        &self,
        cal: Option<&Calibrator>,
        x: &str,
        f: &str,
        place: PlaceOf<'_, String>,
    ) -> String {
        match cal {
            None => x.into(),
            Some(Calibrator::Poly(p)) => {
                let terms: Vec<String> = p
                    .terms
                    .iter()
                    .map(|(c, e)| format!("({}, {e})", flt(self.lang(), *c)))
                    .collect();
                let f = if poly_rounds_correctly(self.mission(), &p.terms) {
                    "correctly_rounded_polynomial"
                } else {
                    "polynomial"
                };
                self.call(f, &[x, &self.list(&terms)])
            }
            Some(Calibrator::Spline(s)) => {
                let ext = self.boolean(s.extrapolate);
                let points = self.points(s);
                let call = if s.orders.is_empty() {
                    let order = s.order.to_string();
                    // Under spline-point-order:step-above (undefined 118),
                    // the earliest of points at one raw value gives it.
                    let name = if s.earlier_at_shared {
                        "spline_step_above"
                    } else {
                        "spline"
                    };
                    self.call(name, &[x, &points, &order, ext, f])
                } else {
                    let orders = self.list(
                        &s.orders
                            .iter()
                            .map(i64::to_string)
                            .collect::<Vec<_>>(),
                    );
                    self.call("spline_orders", &[x, &points, &orders, ext, f])
                };
                self.fallible(call)
            }
            Some(Calibrator::Math(m)) => {
                self.bind("x", x, &self.math_expr(&m.expr, "x", f, place))
            }
            Some(Calibrator::Context(c)) => {
                let body = self.choose(
                    c,
                    &|c| self.apply_cal(c, "x", f, place),
                    place,
                );
                self.bind("x", x, &body)
            }
            // Its curve gives the raw value, so the engineering value is
            // the curve's inverse.
            Some(Calibrator::Direct(d)) => {
                self.invert_cal(Some(&d.curve), x, f, place, false)
            }
        }
    }

    /// Gives the expression inverting a calibrator.
    ///
    /// # Arguments
    ///
    /// * `cal`    - The calibrator, or `None` for none.
    /// * `y`      - The expression for the engineering value, a double.
    /// * `f`      - The field's name, as a string literal, for errors.
    /// * `place`  - Gives the expression for a Local that the calibrator
    ///              uses.
    /// * `refuse` - Whether a calibrator the document gives is refused
    ///              rather than inverted, as `--resolve-open
    ///              calibrator-inverse:reject` asks of a telemetry type's
    ///              (undefined 158); a context calibrator's criteria are
    ///              still evaluated, and refuse only where they pick one.
    ///
    /// # Returns
    ///
    /// The expression for the raw value, `y` itself without a calibrator;
    /// for a calibrator that can't be inverted, or that `refuse` refuses,
    /// one failing with NotInvertible.
    fn invert_cal(
        &self,
        cal: Option<&Calibrator>,
        y: &str,
        f: &str,
        place: PlaceOf<'_, String>,
        refuse: bool,
    ) -> String {
        let Some(cal) = cal else {
            return y.into();
        };
        let context = matches!(cal, Calibrator::Context(_));
        if !cal.invertible() || (refuse && !context) {
            return self.not_invertible(f);
        }
        match cal {
            Calibrator::Poly(p) => self.call(
                "polynomial_inverse",
                &[
                    y,
                    &flt(self.lang(), p.intercept()),
                    &flt(self.lang(), p.slope()),
                ],
            ),
            Calibrator::Spline(s) => {
                let points = self.points(s);
                let ext = self.boolean(s.extrapolate);
                self.fallible(
                    self.call("spline_inverse", &[y, &points, ext, f]),
                )
            }
            Calibrator::Context(c) => {
                let body = self.choose(
                    c,
                    &|k| {
                        let refuse = refuse && c.given(k);
                        self.invert_cal(k, "y", f, place, refuse)
                    },
                    place,
                );
                self.bind("y", y, &body)
            }
            // Its curve gives the raw value of the engineering value.
            Calibrator::Direct(d) => {
                self.apply_cal(Some(&d.curve), y, f, place)
            }
            Calibrator::Math(_) => unreachable!("a MathOp isn't invertible"),
        }
    }

    /// Gives the expression choosing among a context calibrator's cases.
    ///
    /// # Arguments
    ///
    /// * `cal`   - The context calibrator.
    /// * `body`  - Gives the expression for one of its calibrators.
    /// * `place` - Gives the expression for a Local that the criteria use.
    ///
    /// # Returns
    ///
    /// The expression: `body` of the calibrator of the first case whose
    /// criteria hold, else of the default, or of none where there is no
    /// default, giving the raw value (undefined 94).
    fn choose(
        &self,
        cal: &ContextCal,
        body: &dyn Fn(Option<&Calibrator>) -> String,
        place: PlaceOf<'_, String>,
    ) -> String {
        // Under validity-effect:withhold-calibration the cases read a
        // value its ValidityCondition withholds as absent (undefined 119).
        let hx = self.holding(!cal.held.is_empty(), None);
        let hp = |x: &Shared<Local>| held_place(&hx, &cal.held, place, x);
        let cases: Vec<(String, String)> = cal
            .cases
            .iter()
            .map(|case| {
                let CalCase::Bound(terms, c) = case else {
                    panic!("a context calibrator bound to the packet")
                };
                let t: Vec<String> =
                    terms.iter().map(|t| hx.term(t, &hp)).collect();
                (self.all(&t), body(Some(c)))
            })
            .collect();
        self.chain(&cases, &body(cal.default.as_deref()))
    }

    /// Gives the expression for the value a bound DynSize adjusts.
    ///
    /// # Arguments
    ///
    /// * `d`     - The DynSize.
    /// * `place` - Gives the expression for a Local.
    ///
    /// # Returns
    ///
    /// A field (or a member or element of one), or for a
    /// DiscreteLookupList the first matching value, else its default.
    fn source(&self, d: &DynSize, place: PlaceOf<'_, String>) -> String {
        let Some(lookup) = &d.lookup else {
            let lc = d.local.expect("a bound DynSize");
            let mut x = place(&lc);
            if lc.get(self.recs()).optional {
                // size-absent:runtime-error.
                x = self.present(&x, &self.name(&lc), !d.path.is_empty());
            }
            return self.member(&lc, &x, &d.path);
        };
        let cases: Vec<(String, String)> = lookup
            .iter()
            .map(|(criteria, v)| {
                let t: Vec<String> =
                    criteria.iter().map(|c| self.term(c, place)).collect();
                (self.all(&t), self.int64(*v))
            })
            .collect();
        self.operand(self.chain(&cases, &self.int64(d.default)))
    }

    /// Gives the expression for a size or count that a value gives.
    ///
    /// # Arguments
    ///
    /// * `d` - The DynSize.
    /// * `r` - Gives the expression for the value a DynSize uses.
    /// * `f` - The field's name, as a string literal, for errors.
    ///
    /// # Returns
    ///
    /// The size, less the StartingIndex it subtracts, times the sizes of
    /// the other dimensions and its factor; it fails with BadSize when a
    /// size isn't one its DynSize allows.
    fn size(&self, d: &DynSize, r: Ref<'_>, f: &str) -> String {
        let (v, slope, intercept) =
            size_span(self.lang(), d, self.size_value(d, r), |m| {
                self.size_value(m, r)
            });
        let mut n = self.fallible(self.call(
            "dynamic_size",
            &[
                &v,
                &flt(self.lang(), slope),
                &flt(self.lang(), intercept),
                &d.unit.to_string(),
                &d.max.to_string(),
                f,
            ],
        ));
        if d.positive {
            n = self.fallible(self.call("positive", &[&n, f]));
        }
        for t in &d.times {
            n = format!("{n} * {}", self.size(t, r, f));
        }
        if d.factor != 1 {
            format!("{n} * {}", d.factor)
        } else {
            n
        }
    }

    /// Gives the value a size or count uses, as a double.
    ///
    /// # Arguments
    ///
    /// * `d` - The DynSize.
    /// * `r` - Gives the expression for the value a DynSize uses.
    ///
    /// # Returns
    ///
    /// The expression.
    fn size_value(&self, d: &DynSize, r: Ref<'_>) -> String {
        let x = r.call(d);
        match &d.wide_type {
            Some(vt) => math_value(vt, &x, self.lang()),
            None => self.to_f64(&x, false),
        }
    }

    /// Gives the expression for an amount.
    ///
    /// # Arguments
    ///
    /// * `a`      - The amount.
    /// * `r`      - Gives the expression for the value that a DynSize
    ///              uses.
    /// * `f`      - The field's name, as a string literal, for errors.
    /// * `signed` - Whether to give it as a 64-bit integer rather than a
    ///              size.
    ///
    /// # Returns
    ///
    /// The expression.
    fn amount(
        &self,
        a: &Amount<'_>,
        r: Ref<'_>,
        f: &str,
        signed: bool,
    ) -> String {
        let cast = |x: String| if signed { self.to_i64(&x) } else { x };
        match a {
            Amount::Const(n) => n.to_string(),
            Amount::Dyn(d) => cast(self.size(d, r, f)),
            Amount::Span(count, each, gap, whole) => {
                let bits = self.call(
                    "span_bits",
                    &[
                        &self.amount(count, r, f, false),
                        &each.to_string(),
                        &self.amount(gap, r, f, false),
                    ],
                );
                cast(if *whole { up_to_byte(&bits) } else { bits })
            }
            Amount::Less(x, n) => {
                format!("{} - {n}", self.amount(x, r, f, signed))
            }
            Amount::Plus(n, x) => {
                format!("{n} + {}", self.amount(x, r, f, signed))
            }
            Amount::Minus(x, y) => format!(
                "{} - {}",
                self.amount(x, r, f, signed),
                self.amount(y, r, f, signed)
            ),
            Amount::Sum(x, y) => format!(
                "{} + {}",
                self.amount(x, r, f, signed),
                self.amount(y, r, f, signed)
            ),
        }
    }

    /// Gives the expression for an array's count.
    ///
    /// # Arguments
    ///
    /// * `e` - The array's encoding.
    /// * `r` - Gives the expression for the value that a dynamic count
    ///         uses.
    /// * `f` - The field's name, as a string literal, for errors.
    ///
    /// # Returns
    ///
    /// The count.
    fn count(&self, e: &ArrayEnc, r: Ref<'_>, f: &str) -> String {
        match &e.count {
            Count::Dyn(d) => self.size(d, r, f),
            Count::Int(c) => self.usize(*c),
        }
    }
}
