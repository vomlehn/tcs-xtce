//! How a type inherits from its `baseType`, as `--resolve-open base-type-merge`
//! chooses: as the Element Description's Tables 4-1 and 4-2 say
//! (`table-rules`), or as Yamcs reads it (`replace-or-merge`). The Python
//! parser's `inherited` does the same.

use crate::generated as x;

use super::xtype::XType;
use crate::model::Error;

/// What inheriting one type found to say.
pub(crate) struct Notes<'a> {
    /// What the type is, for messages.
    pub(crate) where_: &'a str,
    /// Whether it inherits as the Element Description says.
    pub(crate) green_book: bool,
    /// The warnings found, in order.
    pub(crate) warnings: Vec<String>,
    /// Whether the type gives a data encoding where its base type has
    /// none, which the Element Description doesn't allow.
    pub(crate) no_base_encoding: bool,
    /// How a data encoding the Element Description's rules don't let the
    /// type give is read (contradictory 9).
    pub(crate) derived: Derived,
    /// Whether the type's data encoding differs from its base type's,
    /// apart from its calibrators and transform algorithms, under
    /// [`Derived::Reject`], which refuses it.
    pub(crate) differs: bool,
}

/// How a data encoding that the Element Description's Table 4-1 doesn't
/// let a type give is read, under `--resolve-open
/// base-type-merge:table-rules`, as `--resolve-open derived-encoding`
/// says (contradictory 9): one that differs from its base type's, apart
/// from its calibrators and transform algorithms, or one where its base
/// type has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Derived {
    /// Refused as unsupported (`derived-encoding:reject`).
    Reject,
    /// Ignored, but for its calibrators and transform algorithms, with a
    /// warning: its base type's is used, and none where its base type
    /// has none (`derived-encoding:keep-base`).
    KeepBase,
    /// As tcs-xtce 0 read it (`derived-encoding:tcsxtce-0`): one that
    /// differs is ignored, with a warning, as under `KeepBase`, and one
    /// where its base type has none is refused.
    Version0,
}

impl Notes<'_> {
    /// Notes that a type gives an attribute it can't change.
    ///
    /// # Arguments
    ///
    /// * `xml` - The attribute's name in XTCE.
    fn fixed(&mut self, xml: &str) {
        self.warnings.push(format!(
            "{}: its {xml} isn't its base type's, which a type can't \
             change (Element Description, Table 4-2): its base type's is used",
            self.where_
        ));
    }

    /// Notes that a type gives a data encoding it can't: refused later
    /// under [`Derived::Reject`], or else warned of.
    fn encoding(&mut self) {
        if self.derived == Derived::Reject {
            self.differs = true;
            return;
        }
        self.warnings.push(format!(
            "{}: the data encoding it gives isn't its base type's, which a \
             type can't change (Element Description, Table 4-1): its base \
             type's is used",
            self.where_
        ));
    }
}

/// A data encoding, which a type inherits in parts.
trait Encoding: Clone + PartialEq {
    /// Puts what this encoding gives over another's, one by one.
    ///
    /// # Arguments
    ///
    /// * `base` - The other encoding.
    ///
    /// # Returns
    ///
    /// The other, with what this one gives.
    fn over(&self, base: &Self) -> Self;

    /// Gives the encoding without its calibrators and transform
    /// algorithms, the parts a type may change.
    ///
    /// # Returns
    ///
    /// The rest of the encoding.
    fn rest(&self) -> Self;

    /// Gives the base type's encoding with the calibrators and transform
    /// algorithms this one gives: a default calibrator or algorithm
    /// replaces the base's, and context calibrators come before the
    /// base's.
    ///
    /// # Arguments
    ///
    /// * `base` - The base type's encoding.
    ///
    /// # Returns
    ///
    /// The encoding.
    fn calibrated(&self, base: &Self) -> Self;
}

/// Implements [`Encoding`] for an integer or float encoding.
macro_rules! numeric {
    ($t:ty) => {
        impl Encoding for $t {
            fn over(&self, b: &Self) -> Self {
                Self {
                    at: self.at,
                    bit_order: self.bit_order.clone().or(b.bit_order.clone()),
                    byte_order: self
                        .byte_order
                        .clone()
                        .or(b.byte_order.clone()),
                    encoding: self.encoding.clone().or(b.encoding.clone()),
                    size_in_bits: self
                        .size_in_bits
                        .clone()
                        .or(b.size_in_bits.clone()),
                    change_threshold: self
                        .change_threshold
                        .clone()
                        .or(b.change_threshold.clone()),
                    error_detect_correct: self
                        .error_detect_correct
                        .clone()
                        .or(b.error_detect_correct.clone()),
                    default_calibrator: self
                        .default_calibrator
                        .clone()
                        .or(b.default_calibrator.clone()),
                    context_calibrator_list: self
                        .context_calibrator_list
                        .clone()
                        .or(b.context_calibrator_list.clone()),
                }
            }

            fn rest(&self) -> Self {
                Self {
                    default_calibrator: None,
                    context_calibrator_list: None,
                    ..self.clone()
                }
            }

            fn calibrated(&self, b: &Self) -> Self {
                let list = match (
                    &self.context_calibrator_list,
                    &b.context_calibrator_list,
                ) {
                    (Some(o), Some(b)) => {
                        let mut o = o.clone();
                        o.context_calibrator
                            .extend(b.context_calibrator.iter().cloned());
                        Some(o)
                    }
                    (o, b) => o.clone().or(b.clone()),
                };
                Self {
                    at: self.at,
                    default_calibrator: self
                        .default_calibrator
                        .clone()
                        .or(b.default_calibrator.clone()),
                    context_calibrator_list: list,
                    ..b.clone()
                }
            }
        }
    };
}

numeric!(x::IntegerDataEncodingType);
numeric!(x::FloatDataEncodingType);

/// Implements [`Encoding`] for a string encoding.
macro_rules! string {
    ($t:ty) => {
        impl Encoding for $t {
            fn over(&self, b: &Self) -> Self {
                Self {
                    at: self.at,
                    bit_order: self.bit_order.clone().or(b.bit_order.clone()),
                    byte_order: self
                        .byte_order
                        .clone()
                        .or(b.byte_order.clone()),
                    encoding: self.encoding.clone().or(b.encoding.clone()),
                    error_detect_correct: self
                        .error_detect_correct
                        .clone()
                        .or(b.error_detect_correct.clone()),
                    choice: self.choice.clone(),
                }
            }

            fn rest(&self) -> Self {
                self.clone()
            }

            fn calibrated(&self, b: &Self) -> Self {
                b.clone()
            }
        }
    };
}

string!(x::StringDataEncodingType);
string!(x::ArgumentStringDataEncodingType);

/// Implements [`Encoding`] for a binary encoding.
macro_rules! binary {
    ($t:ty) => {
        impl Encoding for $t {
            fn over(&self, b: &Self) -> Self {
                Self {
                    at: self.at,
                    bit_order: self.bit_order.clone().or(b.bit_order.clone()),
                    byte_order: self
                        .byte_order
                        .clone()
                        .or(b.byte_order.clone()),
                    error_detect_correct: self
                        .error_detect_correct
                        .clone()
                        .or(b.error_detect_correct.clone()),
                    size_in_bits: self.size_in_bits.clone(),
                    from_binary_transform_algorithm: self
                        .from_binary_transform_algorithm
                        .clone()
                        .or(b.from_binary_transform_algorithm.clone()),
                    to_binary_transform_algorithm: self
                        .to_binary_transform_algorithm
                        .clone()
                        .or(b.to_binary_transform_algorithm.clone()),
                }
            }

            fn rest(&self) -> Self {
                Self {
                    from_binary_transform_algorithm: None,
                    to_binary_transform_algorithm: None,
                    ..self.clone()
                }
            }

            fn calibrated(&self, b: &Self) -> Self {
                Self {
                    at: self.at,
                    from_binary_transform_algorithm: self
                        .from_binary_transform_algorithm
                        .clone()
                        .or(b.from_binary_transform_algorithm.clone()),
                    to_binary_transform_algorithm: self
                        .to_binary_transform_algorithm
                        .clone()
                        .or(b.to_binary_transform_algorithm.clone()),
                    ..b.clone()
                }
            }
        }
    };
}

binary!(x::BinaryDataEncodingType);
binary!(x::ArgumentBinaryDataEncodingType);

/// Inherits one data encoding of the same kind as the base type's.
///
/// # Arguments
///
/// * `own`   - The type's encoding.
/// * `base`  - Its base type's.
/// * `notes` - Where to note what is found.
///
/// # Returns
///
/// The encoding.
fn one<E: Encoding>(own: &E, base: &E, notes: &mut Notes) -> E {
    if !notes.green_book {
        return own.over(base);
    }
    let rest = base.rest();
    if own.rest().over(&rest) != rest {
        notes.encoding();
    }
    own.calibrated(base)
}

/// Inherits a type's choice of data encoding.
macro_rules! choice {
    ($own:expr, $base:expr, $m:ident, $notes:expr) => {{
        use x::$m as C;
        match (&$own, &$base) {
            (
                Some(C::BinaryDataEncoding(o)),
                Some(C::BinaryDataEncoding(b)),
            ) => Some(C::BinaryDataEncoding(one(o, b, $notes))),
            (Some(C::FloatDataEncoding(o)), Some(C::FloatDataEncoding(b))) => {
                Some(C::FloatDataEncoding(one(o, b, $notes)))
            }
            (
                Some(C::IntegerDataEncoding(o)),
                Some(C::IntegerDataEncoding(b)),
            ) => Some(C::IntegerDataEncoding(one(o, b, $notes))),
            (
                Some(C::StringDataEncoding(o)),
                Some(C::StringDataEncoding(b)),
            ) => Some(C::StringDataEncoding(one(o, b, $notes))),
            (Some(o), Some(b)) => {
                if $notes.green_book {
                    $notes.encoding();
                    Some(b.clone())
                } else {
                    Some(o.clone())
                }
            }
            (Some(o), None) => {
                if $notes.green_book {
                    $notes.no_base_encoding = true;
                }
                if $notes.green_book && $notes.derived == Derived::KeepBase {
                    None
                } else {
                    Some(o.clone())
                }
            }
            (None, b) => b.clone(),
        }
    }};
}

/// Gives an element unless it is empty, when the base type's is used.
///
/// # Arguments
///
/// * `own`  - The type's element, if it gives one.
/// * `base` - Its base type's.
///
/// # Returns
///
/// The element.
fn unless_empty<T: Clone + PartialEq + Default>(
    own: &Option<T>,
    base: &Option<T>,
) -> Option<T> {
    match own {
        Some(o) if *o != T::default() => Some(o.clone()),
        _ => base.clone(),
    }
}

/// Gives an attribute a type can't change: its base type's.
///
/// # Arguments
///
/// * `own`   - The type's attribute, if it gives one.
/// * `base`  - Its base type's.
/// * `xml`   - The attribute's name in XTCE.
/// * `notes` - Where to note a type that gives another.
///
/// # Returns
///
/// The base type's attribute.
fn fixed<T: Clone + PartialEq>(
    own: &Option<T>,
    base: &Option<T>,
    xml: &str,
    notes: &mut Notes,
) -> Option<T> {
    if own.is_some() && own != base {
        notes.fixed(xml);
    }
    base.clone()
}

/// Puts a type's entries of a list before its base type's.
macro_rules! prefixed {
    ($own:expr, $base:expr, $items:ident) => {
        match (&$own, &$base) {
            (Some(o), Some(b)) => {
                let mut o = o.clone();
                o.$items.extend(b.$items.iter().cloned());
                Some(o)
            }
            (o, b) => o.clone().or(b.clone()),
        }
    };
}

/// Inherits a ValidRange or ValidRangeSet: one that is empty doesn't
/// count, and its validRangeAppliesToCalibrated is the base type's.
macro_rules! valid {
    ($out:ident, $t:ident, $b:ident, $f:ident, $notes:expr) => {
        $out.$f = unless_empty(&$t.$f, &$b.$f);
        if let (Some(o), Some(b)) = (&mut $out.$f, &$b.$f) {
            let applies = &b.valid_range_applies_to_calibrated;
            o.valid_range_applies_to_calibrated = fixed(
                &o.valid_range_applies_to_calibrated,
                applies,
                "validRangeAppliesToCalibrated",
                $notes,
            );
        }
    };
}

/// Inherits what every kind of type with a baseType has, as the Element
/// Description says: a UnitSet that isn't empty, its encoding (`choice`,
/// of the kind `$m`), and its ancillary data before the base's.
macro_rules! common {
    ($out:ident, $t:ident, $b:ident, $m:ident, $notes:expr) => {{
        $out.unit_set = unless_empty(&$t.unit_set, &$b.unit_set);
        $out.ancillary_data_set = prefixed!(
            $t.ancillary_data_set,
            $b.ancillary_data_set,
            ancillary_data
        );
        $out.choice = choice!($t.choice, $b.choice, $m, $notes);
    }};
}

/// Inherits a type's context alarms, before the base's.
macro_rules! alarms {
    ($out:ident, $t:ident, $b:ident) => {
        $out.context_alarm_list = prefixed!(
            $t.context_alarm_list,
            $b.context_alarm_list,
            context_alarm
        );
    };
}

/// Inherits a type from its base type, of the same kind.
///
/// # Arguments
///
/// * `t`     - The type.
/// * `base`  - Its base type, with what it inherits filled in.
/// * `notes` - How to inherit, and where to note what is found.
///
/// # Returns
///
/// The type, with no baseType.
///
/// # Errors
///
/// Unsupported, with the Element Description's rules, if the type gives a
/// data encoding and its base type has none.
///
/// # Panics
///
/// If the base type is of another kind, which the caller checks first.
pub(crate) fn inherit(
    t: &XType,
    base: &XType,
    notes: &mut Notes,
) -> Result<XType, Error> {
    let out = t.inherit(base);
    let out = if notes.green_book {
        green_book(t, base, out, notes)
    } else {
        yamcs(t, base, out, notes)
    };
    if notes.differs {
        return crate::resolve::rejected(
            "derived-encoding",
            notes.where_,
            "the data encoding it gives isn't its base type's, apart from \
             its calibrators and transform algorithms, which the Element \
             Description's Table 4-1 says a type can't change and the \
             schema lets it (contradictory 9)",
        );
    }
    if notes.no_base_encoding {
        let what = "it gives a data encoding and its base type has none, \
                    which the Element Description's Table 4-1 doesn't allow \
                    and the schema does (contradictory 9)";
        match notes.derived {
            Derived::KeepBase => notes.warnings.push(format!(
                "{}: {what}: it has none, as its base type, as \
                 derived-encoding:keep-base reads it",
                notes.where_
            )),
            Derived::Reject => {
                return crate::resolve::rejected(
                    "derived-encoding",
                    notes.where_,
                    what,
                );
            }
            Derived::Version0 => {
                return crate::resolve::rejected_as(
                    "derived-encoding",
                    notes.where_,
                    what,
                    true,
                );
            }
        }
    }
    Ok(out)
}

/// Inherits as Yamcs does: what the type gives replaces its base type's,
/// but for an encoding of the same kind, which takes what it leaves out
/// from the base type's, and an empty enumeration list.
///
/// # Arguments
///
/// * `t`     - The type.
/// * `base`  - Its base type.
/// * `out`   - What it gives, over its base type's.
/// * `notes` - Where to note what is found.
///
/// # Returns
///
/// The type.
fn yamcs(t: &XType, base: &XType, mut out: XType, notes: &mut Notes) -> XType {
    use x::ArgumentTypeSetChoice as A;
    use x::ParameterTypeSetChoice as P;
    /// Merges the encoding and the enumerations.
    macro_rules! kind {
        ($o:ident, $t:ident, $b:ident, $m:ident) => {
            $o.choice = choice!($t.choice, $b.choice, $m, notes)
        };
        (enum $o:ident, $t:ident, $b:ident, $m:ident) => {{
            $o.choice = choice!($t.choice, $b.choice, $m, notes);
            if $t.enumeration_list.enumeration.is_empty() {
                $o.enumeration_list = $b.enumeration_list.clone();
            }
        }};
    }
    match (&mut out, t, base) {
        (XType::P(o), XType::P(t), XType::P(b)) => match (&mut **o, &**t, &**b)
        {
            (
                P::StringParameterType(o),
                P::StringParameterType(t),
                P::StringParameterType(b),
            ) => kind!(o, t, b, StringParameterChoice),
            (
                P::EnumeratedParameterType(o),
                P::EnumeratedParameterType(t),
                P::EnumeratedParameterType(b),
            ) => kind!(enum o, t, b, EnumeratedParameterChoice),
            (
                P::IntegerParameterType(o),
                P::IntegerParameterType(t),
                P::IntegerParameterType(b),
            ) => kind!(o, t, b, IntegerParameterChoice),
            (
                P::BinaryParameterType(o),
                P::BinaryParameterType(t),
                P::BinaryParameterType(b),
            ) => kind!(o, t, b, BinaryParameterChoice),
            (
                P::FloatParameterType(o),
                P::FloatParameterType(t),
                P::FloatParameterType(b),
            ) => kind!(o, t, b, FloatParameterChoice),
            (
                P::BooleanParameterType(o),
                P::BooleanParameterType(t),
                P::BooleanParameterType(b),
            ) => kind!(o, t, b, BooleanParameterChoice),
            _ => {}
        },
        (XType::A(o), XType::A(t), XType::A(b)) => match (&mut **o, &**t, &**b)
        {
            (
                A::StringArgumentType(o),
                A::StringArgumentType(t),
                A::StringArgumentType(b),
            ) => kind!(o, t, b, StringArgumentChoice),
            (
                A::EnumeratedArgumentType(o),
                A::EnumeratedArgumentType(t),
                A::EnumeratedArgumentType(b),
            ) => kind!(enum o, t, b, EnumeratedArgumentChoice),
            (
                A::IntegerArgumentType(o),
                A::IntegerArgumentType(t),
                A::IntegerArgumentType(b),
            ) => kind!(o, t, b, IntegerArgumentChoice),
            (
                A::BinaryArgumentType(o),
                A::BinaryArgumentType(t),
                A::BinaryArgumentType(b),
            ) => kind!(o, t, b, BinaryArgumentChoice),
            (
                A::FloatArgumentType(o),
                A::FloatArgumentType(t),
                A::FloatArgumentType(b),
            ) => kind!(o, t, b, FloatArgumentChoice),
            (
                A::BooleanArgumentType(o),
                A::BooleanArgumentType(t),
                A::BooleanArgumentType(b),
            ) => kind!(o, t, b, BooleanArgumentChoice),
            _ => {}
        },
        _ => {}
    }
    out
}

/// Inherits as the Element Description's Tables 4-1 and 4-2 say.
///
/// # Arguments
///
/// * `t`     - The type.
/// * `base`  - Its base type.
/// * `out`   - What it gives, over its base type's.
/// * `notes` - Where to note what is found.
///
/// # Returns
///
/// The type.
fn green_book(
    t: &XType,
    base: &XType,
    mut out: XType,
    notes: &mut Notes,
) -> XType {
    use x::ArgumentTypeSetChoice as A;
    use x::ParameterTypeSetChoice as P;
    /// A time type's Encoding: its base type's.
    macro_rules! time {
        ($o:ident, $t:ident, $b:ident) => {{
            $o.ancillary_data_set = prefixed!(
                $t.ancillary_data_set,
                $b.ancillary_data_set,
                ancillary_data
            );
            match (&$t.encoding, &$b.encoding) {
                (Some(_), None) => {
                    notes.no_base_encoding = true;
                    if notes.derived == Derived::KeepBase {
                        $o.encoding = None;
                    }
                }
                (Some(e), Some(b)) => {
                    if e != b {
                        notes.encoding();
                    }
                    $o.encoding = Some(b.clone());
                }
                _ => {}
            }
        }};
    }
    match (&mut out, t, base) {
        (XType::P(o), XType::P(t), XType::P(b)) => match (&mut **o, &**t, &**b)
        {
            (
                P::StringParameterType(o),
                P::StringParameterType(t),
                P::StringParameterType(b),
            ) => {
                common!(o, t, b, StringParameterChoice, notes);
                alarms!(o, t, b);
                o.character_width = fixed(
                    &t.character_width,
                    &b.character_width,
                    "characterWidth",
                    notes,
                );
            }
            (
                P::EnumeratedParameterType(o),
                P::EnumeratedParameterType(t),
                P::EnumeratedParameterType(b),
            ) => {
                common!(o, t, b, EnumeratedParameterChoice, notes);
                alarms!(o, t, b);
                o.enumeration_list
                    .enumeration
                    .extend(b.enumeration_list.enumeration.iter().cloned());
            }
            (
                P::IntegerParameterType(o),
                P::IntegerParameterType(t),
                P::IntegerParameterType(b),
            ) => {
                common!(o, t, b, IntegerParameterChoice, notes);
                alarms!(o, t, b);
                o.size_in_bits = fixed(
                    &t.size_in_bits,
                    &b.size_in_bits,
                    "sizeInBits",
                    notes,
                );
                o.signed = fixed(&t.signed, &b.signed, "signed", notes);
                valid!(o, t, b, valid_range, notes);
            }
            (
                P::BinaryParameterType(o),
                P::BinaryParameterType(t),
                P::BinaryParameterType(b),
            ) => {
                common!(o, t, b, BinaryParameterChoice, notes);
                alarms!(o, t, b);
            }
            (
                P::FloatParameterType(o),
                P::FloatParameterType(t),
                P::FloatParameterType(b),
            ) => {
                common!(o, t, b, FloatParameterChoice, notes);
                alarms!(o, t, b);
                o.size_in_bits = fixed(
                    &t.size_in_bits,
                    &b.size_in_bits,
                    "sizeInBits",
                    notes,
                );
                valid!(o, t, b, valid_range, notes);
            }
            (
                P::BooleanParameterType(o),
                P::BooleanParameterType(t),
                P::BooleanParameterType(b),
            ) => {
                common!(o, t, b, BooleanParameterChoice, notes);
                alarms!(o, t, b);
                o.one_string_value = fixed(
                    &t.one_string_value,
                    &b.one_string_value,
                    "oneStringValue",
                    notes,
                );
                o.zero_string_value = fixed(
                    &t.zero_string_value,
                    &b.zero_string_value,
                    "zeroStringValue",
                    notes,
                );
            }
            (
                P::RelativeTimeParameterType(o),
                P::RelativeTimeParameterType(t),
                P::RelativeTimeParameterType(b),
            ) => {
                time!(o, t, b);
                alarms!(o, t, b);
            }
            (
                P::AbsoluteTimeParameterType(o),
                P::AbsoluteTimeParameterType(t),
                P::AbsoluteTimeParameterType(b),
            ) => time!(o, t, b),
            _ => {}
        },
        (XType::A(o), XType::A(t), XType::A(b)) => match (&mut **o, &**t, &**b)
        {
            (
                A::StringArgumentType(o),
                A::StringArgumentType(t),
                A::StringArgumentType(b),
            ) => {
                common!(o, t, b, StringArgumentChoice, notes);
                o.character_width = fixed(
                    &t.character_width,
                    &b.character_width,
                    "characterWidth",
                    notes,
                );
            }
            (
                A::EnumeratedArgumentType(o),
                A::EnumeratedArgumentType(t),
                A::EnumeratedArgumentType(b),
            ) => {
                common!(o, t, b, EnumeratedArgumentChoice, notes);
                o.enumeration_list
                    .enumeration
                    .extend(b.enumeration_list.enumeration.iter().cloned());
            }
            (
                A::IntegerArgumentType(o),
                A::IntegerArgumentType(t),
                A::IntegerArgumentType(b),
            ) => {
                common!(o, t, b, IntegerArgumentChoice, notes);
                o.size_in_bits = fixed(
                    &t.size_in_bits,
                    &b.size_in_bits,
                    "sizeInBits",
                    notes,
                );
                o.signed = fixed(&t.signed, &b.signed, "signed", notes);
                valid!(o, t, b, valid_range_set, notes);
            }
            (
                A::BinaryArgumentType(o),
                A::BinaryArgumentType(t),
                A::BinaryArgumentType(b),
            ) => common!(o, t, b, BinaryArgumentChoice, notes),
            (
                A::FloatArgumentType(o),
                A::FloatArgumentType(t),
                A::FloatArgumentType(b),
            ) => {
                common!(o, t, b, FloatArgumentChoice, notes);
                o.size_in_bits = fixed(
                    &t.size_in_bits,
                    &b.size_in_bits,
                    "sizeInBits",
                    notes,
                );
                valid!(o, t, b, valid_range_set, notes);
            }
            (
                A::BooleanArgumentType(o),
                A::BooleanArgumentType(t),
                A::BooleanArgumentType(b),
            ) => {
                common!(o, t, b, BooleanArgumentChoice, notes);
                o.one_string_value = fixed(
                    &t.one_string_value,
                    &b.one_string_value,
                    "oneStringValue",
                    notes,
                );
                o.zero_string_value = fixed(
                    &t.zero_string_value,
                    &b.zero_string_value,
                    "zeroStringValue",
                    notes,
                );
            }
            (
                A::RelativeTimeArgumentType(o),
                A::RelativeTimeArgumentType(t),
                A::RelativeTimeArgumentType(b),
            ) => time!(o, t, b),
            (
                A::AbsoluteTimeArgumentType(o),
                A::AbsoluteTimeArgumentType(t),
                A::AbsoluteTimeArgumentType(b),
            ) => time!(o, t, b),
            _ => {}
        },
        _ => {}
    }
    out
}

/// Bounds an argument type's ValidRanges further by its base type's, as
/// the XTCE 1.1 schema's annotation of an argument's ValidRangeSet said,
/// "Used to further bound argument values inside the ValidRange for the
/// overall Data Type" (line 903), cited as history, as where this
/// reading comes from: 1.2 and 1.3 dropped the words (`--resolve-open
/// valid-range-inheritance:intersect`): a value is valid where it lies in
/// one of the type's ranges and in one of its base type's, so the ranges
/// become the overlap of each of the type's with each of its base's.
///
/// # Arguments
///
/// * `t`    - The type, as written.
/// * `base` - Its base type, with what it inherits filled in.
/// * `out`  - The type inherited by the base-type-merge reading, whose
///            ValidRangeSet becomes those overlaps, where both the type and
///            its base type have a ValidRangeSet.
///
/// # Returns
///
/// Whether any value is left valid: false where no range of the type
/// overlaps any of its base type's, and `out` is left with none.
pub(crate) fn intersect_valid_ranges(
    t: &XType,
    base: &XType,
    out: &mut XType,
) -> bool {
    use x::ArgumentTypeSetChoice as A;
    /// Sets `$o`'s ranges to the overlaps of `$t`'s with `$b`'s, each
    /// made by `$both`, saying whether any is left.
    macro_rules! intersect {
        ($o:ident, $t:ident, $b:ident, $both:expr) => {{
            let (Some(o), Some(t), Some(b)) = (
                &mut $o.valid_range_set,
                &$t.valid_range_set,
                &$b.valid_range_set,
            ) else {
                return true;
            };
            o.valid_range = t
                .valid_range
                .iter()
                .flat_map(|r| b.valid_range.iter().filter_map(|s| $both(r, s)))
                .collect();
            !o.valid_range.is_empty()
        }};
    }
    let (XType::A(o), XType::A(t), XType::A(b)) = (out, t, base) else {
        return true;
    };
    match (&mut **o, &**t, &**b) {
        (
            A::IntegerArgumentType(o),
            A::IntegerArgumentType(t),
            A::IntegerArgumentType(b),
        ) => intersect!(o, t, b, integer_overlap),
        (
            A::FloatArgumentType(o),
            A::FloatArgumentType(t),
            A::FloatArgumentType(b),
        ) => intersect!(o, t, b, float_overlap),
        _ => true,
    }
}

/// Gives the values two integer ranges share.
///
/// # Arguments
///
/// * `r` - One range; a bound left out is unbounded.
/// * `s` - The other.
///
/// # Returns
///
/// The range of the values in both, or `None` if there are none.
fn integer_overlap(
    r: &x::IntegerRangeType,
    s: &x::IntegerRangeType,
) -> Option<x::IntegerRangeType> {
    let lo = r.min_inclusive.max(s.min_inclusive);
    let hi = match (r.max_inclusive, s.max_inclusive) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    if let (Some(lo), Some(hi)) = (lo, hi) {
        if lo > hi {
            return None;
        }
    }
    Some(x::IntegerRangeType {
        at: r.at,
        min_inclusive: lo,
        max_inclusive: hi,
    })
}

/// Gives the values two float ranges share.
///
/// # Arguments
///
/// * `r` - One range; a bound left out is unbounded, and of two bounds
///         given on one side, the narrower holds.
/// * `s` - The other.
///
/// # Returns
///
/// The range of the values in both, or `None` if there are none.
fn float_overlap(
    r: &x::FloatRangeType,
    s: &x::FloatRangeType,
) -> Option<x::FloatRangeType> {
    // Each bound as (value, exclusive), the narrower of a range's two
    // on a side, then of both ranges'.
    let low = |a: Option<(f64, bool)>, b: Option<(f64, bool)>| match (a, b) {
        (Some(a), Some(b)) if a.0 == b.0 => Some((a.0, a.1 || b.1)),
        (Some(a), Some(b)) => Some(if a.0 > b.0 { a } else { b }),
        (a, b) => a.or(b),
    };
    let high = |a: Option<(f64, bool)>, b: Option<(f64, bool)>| match (a, b) {
        (Some(a), Some(b)) if a.0 == b.0 => Some((a.0, a.1 || b.1)),
        (Some(a), Some(b)) => Some(if a.0 < b.0 { a } else { b }),
        (a, b) => a.or(b),
    };
    let lo_of = |r: &x::FloatRangeType| {
        low(
            r.min_inclusive.map(|v| (v, false)),
            r.min_exclusive.map(|v| (v, true)),
        )
    };
    let hi_of = |r: &x::FloatRangeType| {
        high(
            r.max_inclusive.map(|v| (v, false)),
            r.max_exclusive.map(|v| (v, true)),
        )
    };
    let lo = low(lo_of(r), lo_of(s));
    let hi = high(hi_of(r), hi_of(s));
    if let (Some(l), Some(h)) = (lo, hi) {
        if l.0 > h.0 || l.0 == h.0 && (l.1 || h.1) {
            return None;
        }
    }
    Some(x::FloatRangeType {
        at: r.at,
        min_inclusive: lo.filter(|b| !b.1).map(|b| b.0),
        min_exclusive: lo.filter(|b| b.1).map(|b| b.0),
        max_inclusive: hi.filter(|b| !b.1).map(|b| b.0),
        max_exclusive: hi.filter(|b| b.1).map(|b| b.0),
    })
}

/// Puts an argument type's ValidRanges before its base type's, as the
/// Green Book's 4.4.4.2 (p. 4-161) has an argument type inherit them
/// (`--resolve-open valid-range-inheritance:prepend`), in place of the
/// override that Table 4-2 (p. 4-19) gives (`override`).
///
/// # Arguments
///
/// * `t`    - The type, as written.
/// * `base` - Its base type, with what it inherits filled in.
/// * `out`  - The type inherited by the base-type-merge reading, whose
///            ValidRangeSet becomes the type's ranges, then the base's,
///            where both have a ValidRangeSet.
///
/// # Returns
///
/// Whether that changed `out`'s ranges.
pub(crate) fn prepend_valid_ranges(
    t: &XType,
    base: &XType,
    out: &mut XType,
) -> bool {
    use x::ArgumentTypeSetChoice as A;
    /// Sets `$o`'s ranges to `$t`'s, then `$b`'s, saying whether that
    /// changed them.
    macro_rules! prepend {
        ($o:ident, $t:ident, $b:ident) => {{
            let (Some(o), Some(t), Some(b)) = (
                &mut $o.valid_range_set,
                &$t.valid_range_set,
                &$b.valid_range_set,
            ) else {
                return false;
            };
            let mut ranges = t.valid_range.clone();
            ranges.extend(b.valid_range.iter().cloned());
            let changed = o.valid_range != ranges;
            o.valid_range = ranges;
            changed
        }};
    }
    let (XType::A(o), XType::A(t), XType::A(b)) = (out, t, base) else {
        return false;
    };
    match (&mut **o, &**t, &**b) {
        (
            A::IntegerArgumentType(o),
            A::IntegerArgumentType(t),
            A::IntegerArgumentType(b),
        ) => prepend!(o, t, b),
        (
            A::FloatArgumentType(o),
            A::FloatArgumentType(t),
            A::FloatArgumentType(b),
        ) => prepend!(o, t, b),
        _ => false,
    }
}
