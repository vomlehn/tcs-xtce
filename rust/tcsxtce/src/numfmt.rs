//! A parameter's or argument's value shown as text, as its type's XTCE
//! `ToString` element asks through its `NumberFormat` (XTCE 1.3 schema,
//! `NumberFormatType`): the number base, the least and most integer and
//! fraction digits, the prefixes and suffixes of negative and positive
//! values, thousands grouping and notation.
//!
//! What XTCE leaves open about it is read as the `--resolve-open`
//! settings say, which a [`NumberFormat`] carries, each as an enumeration
//! of its readings: `number-format-rounding` and `number-format-negative`
//! (incomplete 11), `number-format-symbols` (undefined 124: the
//! characters of the fraction's separator, the thousands groups, NaN and
//! the infinities, and the digits of another base),
//! `number-format-exponent` (undefined 125: scientific and engineering
//! notation), `number-format-zero` (undefined 126: zero's and negative
//! zero's prefixes and suffixes), `number-format-unbounded` (ambiguous
//! 103: a fraction with no `maximumFractionDigits`),
//! `number-format-overflow` (incomplete 13: more integer digits than
//! `maximumIntegerDigits`), `number-format-no-integer` (incomplete 14: a
//! `minimumIntegerDigits` of 0) and `number-format-twos-affixes`
//! (incomplete 15: the prefixes and suffixes of a two's complement). The
//! `reject` reading of each refuses a value that reaches its point, with
//! `Unformattable`.
//!
//! A float is shown from its exact binary value, every digit of it worked
//! out, and rounded from that, not from its shortest decimal form: 2.675,
//! whose double is just below it, is 2.67 to two places.
//!
//! Nothing here allocates: the text is written into the caller's buffer,
//! and the integers and digits worked on are held in fixed arrays.

use core::fmt::Write as _;

use crate::packet::{PacketError, Result};

/// The number base a value is shown in: XTCE's `RadixType`, in the
/// schema's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Radix {
    /// Base 10, `Decimal`: the schema's default.
    #[default]
    Decimal,
    /// Base 16, `Hexadecimal`.
    Hexadecimal,
    /// Base 8, `Octal`.
    Octal,
    /// Base 2, `Binary`.
    Binary,
}

impl Radix {
    /// Gives the base as a number.
    ///
    /// # Returns
    ///
    /// 10, 16, 8 or 2.
    pub const fn base(self) -> u32 {
        match self {
            Radix::Decimal => 10,
            Radix::Hexadecimal => 16,
            Radix::Octal => 8,
            Radix::Binary => 2,
        }
    }
}

/// The notation a value is shown in: XTCE's `FloatingPointNotationType`,
/// in the schema's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Notation {
    /// Traditional decimal notation, `normal`: the schema's default.
    #[default]
    Normal,
    /// Scientific notation, `scientific`: one or more integer digits, as
    /// `minimumIntegerDigits` asks, and a power of ten, written as
    /// [`ExponentForm`] says.
    Scientific,
    /// Engineering notation, `engineering`: one to three integer digits
    /// and a power of ten that is a multiple of three, written as
    /// [`ExponentForm`] says.
    Engineering,
}

/// How a value with more fraction digits than `maximumFractionDigits`
/// allows is shown: `--resolve-open number-format-rounding` (incomplete
/// 11), in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum FractionRounding {
    /// `reject`: such a value is refused (`Unformattable`); a document
    /// whose type can have one is refused when it is read.
    #[default]
    Reject,
    /// `half-even`: rounded to the nearest, a tie to an even last digit.
    HalfEven,
    /// `half-up`: rounded to the nearest, a tie towards positive
    /// infinity, so 2.5 shows as 3 and -2.5 as -2, as `half-up` rounds in
    /// `calibrated-rounding`.
    HalfUp,
    /// `truncate`: the digits beyond are dropped, which rounds towards
    /// zero.
    Truncate,
}

/// How a negative value is shown in a hexadecimal, octal or binary
/// number base: `--resolve-open number-format-negative` (incomplete 11),
/// in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum NegativeBase {
    /// `reject`: such a value is refused (`Unformattable`); a document
    /// whose type can have one is refused when it is read.
    #[default]
    Reject,
    /// `sign-magnitude`: the negative prefix and suffix around the
    /// digits of the value's magnitude, as in base 10.
    SignMagnitude,
    /// `twos-complement`: the digits of the value's two's complement at
    /// [`NumberFormat::size_in_bits`].
    TwosComplement,
}

/// Which characters the text uses where XTCE leaves them to the locale
/// or doesn't say: `--resolve-open number-format-symbols` (undefined
/// 124), in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Symbols {
    /// `reject`: a value whose text would show one of them is refused
    /// (`Unformattable`): a fraction, a thousands group, NaN or an
    /// infinity, or a number base other than 10.
    #[default]
    Reject,
    /// `period-comma-lower`: a period before the fraction, a comma
    /// between groups of three integer digits in base 10, `NaN`, `INF`
    /// and `-INF`, hexadecimal digits from 10 to 15 as `a` to `f`, and no
    /// mark of the base, such as `0x`.
    PeriodCommaLower,
}

/// How scientific and engineering notation are written: `--resolve-open
/// number-format-exponent` (undefined 125), in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ExponentForm {
    /// `reject`: a value in either notation is refused
    /// (`Unformattable`).
    #[default]
    Reject,
    /// `e-notation`: the digits, then `E`, then the power of ten, with a
    /// `-` before it if it is negative, as Java's `DecimalFormat` writes
    /// it: 12300 in scientific notation is `1.23E4`, and zero `0E0`.
    ENotation,
}

/// Which fraction digits are shown where there is no
/// `maximumFractionDigits`: `--resolve-open number-format-unbounded`
/// (ambiguous 103), in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum UnboundedFraction {
    /// `reject`: a float whose fewest digits that read back as it differ
    /// from its exact digits is refused (`Unformattable`).
    #[default]
    Reject,
    /// `shortest`: the fewest digits that read back as the same double,
    /// so that 0.1 shows as `0.1`, not as its double's exact value.
    Shortest,
}

/// Which prefix and suffix zero takes: `--resolve-open
/// number-format-zero` (undefined 126), in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ZeroSign {
    /// `reject`: zero is refused (`Unformattable`) where its format has a
    /// positive prefix or suffix, and negative zero, or a negative value
    /// shown as zero, where it has any.
    #[default]
    Reject,
    /// `by-sign`: zero takes the positive prefix and suffix, and negative
    /// zero, or a negative value shown as zero, the negative ones, so
    /// that it shows as `-0`.
    BySign,
}

/// What a value with more integer digits than `maximumIntegerDigits`
/// shows: `--resolve-open number-format-overflow` (incomplete 13), in the
/// order of its readings. No reading drops digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum IntegerOverflow {
    /// `reject`: such a value is refused (`Unformattable`); a document
    /// whose type can have one is refused when it is read.
    #[default]
    Reject,
    /// `value-error`: the document is read, and such a value is refused
    /// where it is shown (`Unformattable`).
    ValueError,
    /// `all-digits`: every integer digit is shown.
    AllDigits,
}

/// What a value whose integer part is zero shows where
/// `minimumIntegerDigits` is 0: `--resolve-open number-format-no-integer`
/// (incomplete 14), in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum NoInteger {
    /// `reject`: such a value is refused (`Unformattable`).
    #[default]
    Reject,
    /// `bare-fraction`: no integer digit, so that 0.5 shows as `.5`; zero
    /// itself shows as `0`.
    BareFraction,
}

/// Whether a negative value shown as its two's complement takes a
/// prefix or suffix: `--resolve-open number-format-twos-affixes`
/// (incomplete 15), in the order of its readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum TwosAffixes {
    /// `reject`: such a value is refused (`Unformattable`) where its
    /// format has any prefix or suffix.
    #[default]
    Reject,
    /// `digits-only`: its digits alone, with no prefix or suffix.
    DigitsOnly,
}

/// Gives an enumeration of this module the names XTCE or the
/// `--resolve-open` setting gives its values, so that the bridges and the
/// generated code take and write the same names.
macro_rules! named {
    ($t:ident { $($v:ident => $n:literal),+ $(,)? }) => {
        impl $t {
            /// Every value, in order.
            pub const ALL: &'static [Self] = &[$(Self::$v),+];

            /// Gives the value's name, as XTCE or `--resolve-open` writes
            /// it.
            ///
            /// # Returns
            ///
            /// The name.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$v => $n),+
                }
            }

            /// Gives the value a name names.
            ///
            /// # Arguments
            ///
            /// * `name` - The name, as XTCE or `--resolve-open` writes it.
            ///
            /// # Returns
            ///
            /// The value, or `None` for a name of none.
            pub fn from_name(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.name() == name)
            }
        }
    };
}

named!(Radix {
    Decimal => "Decimal",
    Hexadecimal => "Hexadecimal",
    Octal => "Octal",
    Binary => "Binary",
});
named!(Notation {
    Normal => "normal",
    Scientific => "scientific",
    Engineering => "engineering",
});
named!(FractionRounding {
    Reject => "reject",
    HalfEven => "half-even",
    HalfUp => "half-up",
    Truncate => "truncate",
});
named!(NegativeBase {
    Reject => "reject",
    SignMagnitude => "sign-magnitude",
    TwosComplement => "twos-complement",
});
named!(Symbols {
    Reject => "reject",
    PeriodCommaLower => "period-comma-lower",
});
named!(ExponentForm {
    Reject => "reject",
    ENotation => "e-notation",
});
named!(UnboundedFraction {
    Reject => "reject",
    Shortest => "shortest",
});
named!(ZeroSign {
    Reject => "reject",
    BySign => "by-sign",
});
named!(IntegerOverflow {
    Reject => "reject",
    ValueError => "value-error",
    AllDigits => "all-digits",
});
named!(NoInteger {
    Reject => "reject",
    BareFraction => "bare-fraction",
});
named!(TwosAffixes {
    Reject => "reject",
    DigitsOnly => "digits-only",
});

/// How a value is shown as text: an XTCE `NumberFormat`, each attribute
/// with the schema's default where the document leaves it out, and the
/// readings of what XTCE leaves open about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NumberFormat<'a> {
    /// `numberBase`: the base the digits are in.
    pub number_base: Radix,
    /// `minimumFractionDigits`: the fewest digits after the integer
    /// part.
    pub minimum_fraction_digits: u64,
    /// `maximumFractionDigits`: the most digits after the integer part;
    /// `None` for no upper bound.
    pub maximum_fraction_digits: Option<u64>,
    /// `minimumIntegerDigits`: the fewest digits of the integer part,
    /// padded with zeros in front.
    pub minimum_integer_digits: u64,
    /// `maximumIntegerDigits`: the most digits of the integer part;
    /// `None` for no upper bound.
    pub maximum_integer_digits: Option<u64>,
    /// `negativeSuffix`: what follows the digits of a negative value.
    pub negative_suffix: &'a str,
    /// `positiveSuffix`: what follows the digits of a positive value.
    pub positive_suffix: &'a str,
    /// `negativePrefix`: what comes before the digits of a negative
    /// value.
    pub negative_prefix: &'a str,
    /// `positivePrefix`: what comes before the digits of a positive
    /// value.
    pub positive_prefix: &'a str,
    /// `showThousandsGrouping`: whether the integer digits are grouped.
    pub show_thousands_grouping: bool,
    /// `notation`: normal, scientific or engineering.
    pub notation: Notation,
    /// How digits beyond `maximumFractionDigits` are dropped.
    pub rounding: FractionRounding,
    /// How a negative value is shown in a base other than 10.
    pub negative: NegativeBase,
    /// Which characters the text uses where XTCE doesn't say.
    pub symbols: Symbols,
    /// How scientific and engineering notation are written.
    pub exponent: ExponentForm,
    /// Which fraction digits show where there is no
    /// `maximumFractionDigits`.
    pub unbounded: UnboundedFraction,
    /// Which prefix and suffix zero and negative zero take.
    pub zero: ZeroSign,
    /// What more integer digits than `maximumIntegerDigits` show.
    pub overflow: IntegerOverflow,
    /// What a zero integer part shows where `minimumIntegerDigits` is 0.
    pub no_integer: NoInteger,
    /// Whether a two's complement takes a prefix or suffix.
    pub twos_affixes: TwosAffixes,
    /// The size in bits that [`NegativeBase::TwosComplement`] shows a
    /// negative value's two's complement at: the size of the type's
    /// integer encoding, or under `--resolve-open
    /// number-format-twos-size:type-size` the type's own `sizeInBits`; 0
    /// where there is none.
    pub size_in_bits: u32,
    /// The size in bits of the float a value of the type is: 32 where
    /// it is a single precision (32-bit IEEE 754) value, whose shortest
    /// digits under [`UnboundedFraction::Shortest`] are those of that
    /// size, so that 0.1 shows as 0.1; any other size takes a double's.
    pub float_bits: u32,
}

impl NumberFormat<'static> {
    /// A `NumberFormat` with every attribute left out: each the schema's
    /// default, with the `reject` readings and no size.
    pub const DEFAULT: Self = Self {
        number_base: Radix::Decimal,
        minimum_fraction_digits: 0,
        maximum_fraction_digits: None,
        minimum_integer_digits: 1,
        maximum_integer_digits: None,
        negative_suffix: "",
        positive_suffix: "",
        negative_prefix: "-",
        positive_prefix: "",
        show_thousands_grouping: false,
        notation: Notation::Normal,
        rounding: FractionRounding::Reject,
        negative: NegativeBase::Reject,
        symbols: Symbols::Reject,
        exponent: ExponentForm::Reject,
        unbounded: UnboundedFraction::Reject,
        zero: ZeroSign::Reject,
        overflow: IntegerOverflow::Reject,
        no_integer: NoInteger::Reject,
        twos_affixes: TwosAffixes::Reject,
        size_in_bits: 0,
        float_bits: 64,
    };
}

impl Default for NumberFormat<'static> {
    /// Gives [`NumberFormat::DEFAULT`].
    ///
    /// # Returns
    ///
    /// The schema's defaults.
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Defines why a value is refused: a constant for the text of each
/// reason, and [`REASONS`], which lists them all.
macro_rules! reasons {
    ($($(#[$doc:meta])* $name:ident = $text:literal;)*) => {
        $($(#[$doc])* pub const $name: &str = $text;)*

        /// Every reason a value is refused, each with its text ending in
        /// a NUL, for C.
        pub const REASONS: [(&str, &str); [$($name),*].len()] =
            [$(($text, concat!($text, "\0"))),*];
    };
}

reasons! {
    /// Why a value with more fraction digits than `maximumFractionDigits`
    /// allows is refused under `number-format-rounding:reject`.
    CUT_DIGITS = "it has more fraction digits than its \
        NumberFormat's maximumFractionDigits allows, and XTCE doesn't say how \
        the rest are dropped (incomplete 11); \u{1}--resolve-open \
        number-format-rounding:half-even rounds it half to even, and half-up \
        and truncate are the other readings";
    /// Why a negative value is refused in a base other than 10 under
    /// `number-format-negative:reject`.
    NEGATIVE_IN_BASE = "it is negative, and its NumberFormat's \
        numberBase is hexadecimal, octal or binary, for which XTCE doesn't say \
        how a negative value is shown (incomplete 11); \u{1}--resolve-open \
        number-format-negative:sign-magnitude shows the negative prefix and \
        the magnitude's digits, and twos-complement the digits of its two's \
        complement at the encoding's size";
    /// Why a fraction is refused in a base other than 10.
    FRACTION_IN_BASE = "it would show a fraction in a \
        hexadecimal, octal or binary numberBase, which tcs-xtce doesn't \
        support: give the NumberFormat a maximumFractionDigits of 0 and no \
        minimumFractionDigits, or a Decimal numberBase";
    /// Why a least number of digits above the most is refused: no valid
    /// NumberFormat has one.
    MIN_ABOVE_MAX = "its NumberFormat's minimumIntegerDigits or \
        minimumFractionDigits is above the matching maximum, which makes the \
        NumberFormat invalid: make each minimum no more than its maximum";
    /// Why a value that would show digits after the integer part is
    /// refused under `number-format-symbols:reject`.
    SYMBOL_POINT = "it would show digits after the integer part, \
        and XTCE leaves the character that separates them to the locale \
        (undefined 124); \u{1}--resolve-open \
        number-format-symbols:period-comma-lower shows a period";
    /// Why grouped digits are refused under `number-format-symbols:reject`.
    SYMBOL_GROUPING = "its NumberFormat's showThousandsGrouping is \
        true, and it has more than three integer digits, and XTCE leaves the \
        grouping character to the locale (undefined 124); \u{1}--resolve-open \
        number-format-symbols:period-comma-lower shows a comma between groups \
        of three, counting zeros added in front";
    /// Why NaN and the infinities are refused under
    /// `number-format-symbols:reject`.
    SYMBOL_NOT_FINITE = "it is NaN or infinite, which XTCE doesn't \
        say how to show (undefined 124); \u{1}--resolve-open \
        number-format-symbols:period-comma-lower shows NaN, INF or -INF, \
        with no prefix or suffix";
    /// Why a value in a base other than 10 is refused under
    /// `number-format-symbols:reject`.
    SYMBOL_BASE = "its NumberFormat's numberBase is hexadecimal, \
        octal or binary, and XTCE says neither whether a mark of the base, \
        such as 0x, shows, nor whether hexadecimal digits from 10 to 15 are \
        upper or lower case (undefined 124); \u{1}--resolve-open \
        number-format-symbols:period-comma-lower shows no mark, and a to f";
    /// Why grouped digits are refused in a base other than 10.
    GROUPING_IN_BASE = "its NumberFormat's showThousandsGrouping is \
        true, and it has more than three integer digits in a hexadecimal, \
        octal or binary numberBase, whose grouping tcs-xtce doesn't support: \
        give the NumberFormat a showThousandsGrouping of false, or a Decimal \
        numberBase";
    /// Why scientific and engineering notation are refused under
    /// `number-format-exponent:reject`.
    EXPONENT = "its NumberFormat's notation is scientific or \
        engineering, whose form XTCE leaves to the locale (undefined 125); \
        \u{1}--resolve-open number-format-exponent:e-notation writes it as \
        1.23E4, grouping and limiting the digits before its point as \
        those of a value in normal notation";
    /// Why scientific and engineering notation are refused in a base
    /// other than 10.
    EXPONENT_IN_BASE = "its NumberFormat's notation is scientific \
        or engineering in a hexadecimal, octal or binary numberBase, which \
        tcs-xtce doesn't support: give the NumberFormat a normal notation, \
        or a Decimal numberBase";
    /// Why scientific notation with no integer digit, and engineering
    /// notation with other than one least integer digit or with a
    /// `maximumFractionDigits`, are refused: what they show has no reading
    /// yet.
    EXPONENT_DIGITS = "its NumberFormat's notation is scientific \
        with a minimumIntegerDigits of 0, or engineering with a \
        minimumIntegerDigits other than 1 or with a maximumFractionDigits, \
        whose digits tcs-xtce has no reading of yet: change the NumberFormat";
    /// Why a fraction with no `maximumFractionDigits` is refused under
    /// `number-format-unbounded:reject`.
    UNBOUNDED = "its NumberFormat has no maximumFractionDigits, \
        and the fewest digits that read back as its value differ from its \
        exact digits, and XTCE asks for the digits that \"fully characterize \
        the value\" without saying which (ambiguous 103); \u{1}--resolve-open \
        number-format-unbounded:shortest shows the fewest";
    /// Why zero is refused under `number-format-zero:reject`.
    ZERO = "it is zero, or a negative value shown as zero, and \
        its NumberFormat has a prefix or suffix, which XTCE leaves to the \
        implementation for zero (undefined 126); \u{1}--resolve-open \
        number-format-zero:by-sign shows zero with the positive ones and \
        negative zero with the negative ones";
    /// Why more integer digits than `maximumIntegerDigits` are refused
    /// under `number-format-overflow:reject`.
    OVERFLOW = "it has more integer digits than its NumberFormat's \
        maximumIntegerDigits allows, and XTCE doesn't say what is shown then \
        (incomplete 13); \u{1}--resolve-open \
        number-format-overflow:all-digits shows them all, and value-error \
        refuses only such a value";
    /// Why more integer digits than `maximumIntegerDigits` are refused
    /// under `number-format-overflow:value-error`.
    TOO_MANY_DIGITS = "it has more integer digits than its \
        NumberFormat's maximumIntegerDigits allows, which \u{2}--resolve-open \
        number-format-overflow:value-error refuses; \u{1}--resolve-open \
        number-format-overflow:all-digits shows them all";
    /// Why a zero integer part is refused under
    /// `number-format-no-integer:reject`.
    NO_INTEGER = "its integer part is zero, and its \
        NumberFormat's minimumIntegerDigits is 0, and XTCE doesn't say \
        whether a digit shows (incomplete 14); \u{1}--resolve-open \
        number-format-no-integer:bare-fraction shows none, as .5, and 0 for \
        zero";
    /// Why a two's complement value is refused under
    /// `number-format-twos-affixes:reject`.
    TWOS_AFFIXES = "under number-format-negative:twos-complement \
        it is negative, and its NumberFormat has a prefix or suffix, and XTCE \
        doesn't say which, if any, a two's complement value shows (incomplete \
        15); \u{1}--resolve-open number-format-twos-affixes:digits-only shows \
        its digits alone";
    /// Why a positive value is refused under
    /// `number-format-twos-affixes:reject` in a format that shows negative
    /// values as their two's complement.
    TWOS_POSITIVE = "under number-format-negative:twos-complement \
        its NumberFormat shows a negative value as its two's complement, and \
        has a positivePrefix or positiveSuffix, and XTCE doesn't say whether \
        a positive value then shows them (incomplete 15); \u{1}--resolve-open \
        number-format-twos-affixes:digits-only shows them, and a negative \
        value's digits alone";
    /// Why a two's complement value is refused where the format gives no
    /// size to take it at.
    TWOS_NO_SIZE = "under number-format-negative:twos-complement \
        it is negative, and its NumberFormat gives no size to take its two's \
        complement at: give the NumberFormat a size in bits";
}
/// The 32-bit words of the integers worked on: enough for the integer
/// part of the largest double (1024 bits) and the fraction of the
/// smallest (1074 bits), with room to multiply it by 10.
const WORDS: usize = 36;

/// An unsigned integer of up to `WORDS` 32-bit words, least significant
/// first: a value's integer part, or the numerator of its fraction.
#[derive(Clone, Copy)]
struct Big {
    /// The words, least significant first.
    w: [u32; WORDS],
}

impl Big {
    /// Makes an integer of a `u128`.
    ///
    /// # Arguments
    ///
    /// * `v` - The value.
    ///
    /// # Returns
    ///
    /// The integer.
    fn from_u128(v: u128) -> Big {
        let mut w = [0u32; WORDS];
        for (i, x) in w.iter_mut().take(4).enumerate() {
            *x = (v >> (32 * i)) as u32;
        }
        Big { w }
    }

    /// Says whether the integer is zero.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn is_zero(&self) -> bool {
        self.w.iter().all(|&x| x == 0)
    }

    /// Says whether the integer is odd.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn is_odd(&self) -> bool {
        self.w[0] & 1 == 1
    }

    /// Gives bit `n` of the integer.
    ///
    /// # Arguments
    ///
    /// * `n` - The bit, 0 the least significant.
    ///
    /// # Returns
    ///
    /// Whether it is set.
    fn bit(&self, n: u32) -> bool {
        let i = (n / 32) as usize;
        i < WORDS && (self.w[i] >> (n % 32)) & 1 == 1
    }

    /// Counts the bits the integer needs.
    ///
    /// # Returns
    ///
    /// The place of its highest set bit, plus one; 0 for zero.
    fn bit_len(&self) -> u32 {
        for i in (0..WORDS).rev() {
            if self.w[i] != 0 {
                return 32 * i as u32 + (32 - self.w[i].leading_zeros());
            }
        }
        0
    }

    /// Shifts the integer left, dropping what goes past the top word.
    ///
    /// # Arguments
    ///
    /// * `n` - The number of bits.
    fn shl(&mut self, n: u32) {
        let (words, bits) = ((n / 32) as usize, n % 32);
        let mut out = [0u32; WORDS];
        for i in (words..WORDS).rev() {
            let lo = self.w[i - words];
            let mut x = lo << bits;
            if bits != 0 && i > words {
                x |= self.w[i - words - 1] >> (32 - bits);
            }
            out[i] = x;
        }
        self.w = out;
    }

    /// Adds one.
    fn increment(&mut self) {
        for x in self.w.iter_mut() {
            let (y, carry) = x.overflowing_add(1);
            *x = y;
            if !carry {
                return;
            }
        }
    }

    /// Multiplies the integer by a small number, dropping what goes past
    /// the top word, which no caller reaches.
    ///
    /// # Arguments
    ///
    /// * `m` - The multiplier.
    fn mul_small(&mut self, m: u32) {
        let mut carry = 0u64;
        for x in self.w.iter_mut() {
            let y = u64::from(*x) * u64::from(m) + carry;
            *x = y as u32;
            carry = y >> 32;
        }
    }

    /// Divides the integer by a small number in place.
    ///
    /// # Arguments
    ///
    /// * `d` - The divisor, not 0.
    ///
    /// # Returns
    ///
    /// The remainder.
    fn div_small(&mut self, d: u32) -> u32 {
        let mut rem = 0u64;
        for x in self.w.iter_mut().rev() {
            let y = (rem << 32) | u64::from(*x);
            *x = (y / u64::from(d)) as u32;
            rem = y % u64::from(d);
        }
        rem as u32
    }

    /// Takes the bits from `k` up out of the integer, leaving the bits
    /// below.
    ///
    /// # Arguments
    ///
    /// * `k` - The first bit taken.
    ///
    /// # Returns
    ///
    /// The bits taken, as a number, which callers keep below 16.
    fn take_from(&mut self, k: u32) -> u32 {
        let (i, b) = ((k / 32) as usize, k % 32);
        let mut v = u64::from(self.w[i]) >> b;
        if i + 1 < WORDS {
            v |= u64::from(self.w[i + 1]) << (32 - b);
        }
        self.w[i] &= (1u32 << b).wrapping_sub(1);
        for x in self.w.iter_mut().skip(i + 1) {
            *x = 0;
        }
        v as u32
    }

    /// Gives the integer's two's complement at a size: 2 to the `bits`
    /// minus it.
    ///
    /// # Arguments
    ///
    /// * `bits` - The size, below `32 * WORDS`.
    ///
    /// # Returns
    ///
    /// The two's complement.
    fn twos_complement(&self, bits: u32) -> Big {
        let mut out = Big { w: [0; WORDS] };
        for (o, x) in out.w.iter_mut().zip(self.w.iter()) {
            *o = !x;
        }
        out.increment();
        let (i, b) = ((bits / 32) as usize, bits % 32);
        if i < WORDS {
            out.w[i] &= (1u32 << b).wrapping_sub(1);
            for x in out.w.iter_mut().skip(i + 1) {
                *x = 0;
            }
        }
        out
    }
}

/// The most digits a value's text is worked out in, integer and
/// fraction together, with one spare in front for a carry: the 1152
/// binary digits of the largest two's complement, or the 347 integer and
/// 1074 fraction digits of a double in base 10.
const DIGITS: usize = 1500;

/// A finite value to show: the sign, the integer part, and the fraction
/// as a numerator over 2 to the `k`.
struct Parts {
    /// Whether the value is negative, negative zero included.
    negative: bool,
    /// The magnitude's integer part.
    int: Big,
    /// The numerator of the magnitude's fraction.
    frac: Big,
    /// The power of 2 the fraction's denominator is; 0 for an integer.
    k: u32,
}

/// A value's digits, most significant first: the integer digits up to
/// `point`, then the fraction's. Digit 0 is a spare zero in front, which
/// a carry out of rounding fills.
struct Digits {
    /// The digits, each from 0 to the base less one.
    d: [u8; DIGITS],
    /// How many of `d` are in use; every one past them is zero.
    len: usize,
    /// Where the fraction starts.
    point: usize,
}

/// A float's fewest decimal digits that read back as it: `sig[..n]`,
/// the first of them times 10 to the `exp`.
struct Short {
    /// The digits, most significant first.
    sig: [u8; 17],
    /// How many there are.
    n: usize,
    /// The power of ten of the first.
    exp: i64,
}

/// A fixed buffer that `core::fmt` writes into, for the text of a
/// double.
struct Buf {
    /// The text.
    b: [u8; 40],
    /// Its length.
    n: usize,
}

impl core::fmt::Write for Buf {
    /// Adds text, failing where it doesn't fit.
    ///
    /// # Arguments
    ///
    /// * `s` - The text.
    ///
    /// # Returns
    ///
    /// Whether it fitted.
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.n + s.len();
        self.b
            .get_mut(self.n..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.n = end;
        Ok(())
    }
}

/// Finds a float's fewest decimal digits that read back as it, with
/// Rust's own shortest form (its `{:e}` formatting): a single
/// precision value's where the value is one, a double's otherwise.
///
/// # Arguments
///
/// * `x`    - The value, finite.
/// * `bits` - The size of the float it is: 32 for single precision.
///
/// # Returns
///
/// The digits of its magnitude.
fn shortest(x: f64, bits: u32) -> Short {
    let mut b = Buf { b: [0; 40], n: 0 };
    // The longest text of a double is 24 characters, so this never fails.
    // A value that isn't a single precision one, which a caller can pass
    // a format of 32 bits, is shown as the double it is.
    let single = x as f32;
    let _ = if bits == 32 && f64::from(single) == x {
        write!(b, "{:e}", single.abs())
    } else {
        write!(b, "{:e}", x.abs())
    };
    let mut s = Short {
        sig: [0; 17],
        n: 0,
        exp: 0,
    };
    let text = &b.b[..b.n];
    let e = text.iter().position(|&c| c == b'e').unwrap_or(text.len());
    for &c in &text[..e] {
        if c.is_ascii_digit() && s.n < s.sig.len() {
            s.sig[s.n] = c - b'0';
            s.n += 1;
        }
    }
    let (neg, digits) = match text.get(e + 1..) {
        Some([b'-', rest @ ..]) => (true, rest),
        Some(rest) => (false, rest),
        None => (false, &[][..]),
    };
    let mut exp = 0i64;
    for &c in digits {
        exp = exp * 10 + i64::from(c - b'0');
    }
    s.exp = if neg { -exp } else { exp };
    // Trailing zeros of the digits, as of 1e1's "1e1", are none; but a
    // zero value gives the one digit 0.
    while s.n > 1 && s.sig[s.n - 1] == 0 {
        s.n -= 1;
    }
    s
}

impl Digits {
    /// Makes an empty set of digits: the spare zero alone.
    ///
    /// # Returns
    ///
    /// The digits.
    fn new() -> Digits {
        Digits {
            d: [0; DIGITS],
            len: 1,
            point: 1,
        }
    }

    /// Gives a digit, zero past those in use.
    ///
    /// # Arguments
    ///
    /// * `i` - Its place.
    ///
    /// # Returns
    ///
    /// The digit.
    fn at(&self, i: usize) -> u8 {
        if i < self.len {
            self.d[i]
        } else {
            0
        }
    }

    /// Writes an integer's digits in a base after the spare zero, and
    /// leaves no fraction.
    ///
    /// # Arguments
    ///
    /// * `int`  - The integer.
    /// * `base` - The base, 2, 8, 10 or 16.
    fn integer(&mut self, mut int: Big, base: u32) {
        let mut at = 1;
        while !int.is_zero() && at < DIGITS {
            self.d[at] = int.div_small(base) as u8;
            at += 1;
        }
        self.d[1..at].reverse();
        self.len = at;
        self.point = at;
    }

    /// Writes a value's exact digits in base 10: its integer part's, and
    /// every digit of its binary fraction.
    ///
    /// # Arguments
    ///
    /// * `p` - The value.
    fn decimal(&mut self, p: &Parts) {
        self.integer(p.int, 10);
        let mut frac = p.frac;
        while p.k != 0 && !frac.is_zero() && self.len < DIGITS {
            frac.mul_small(10);
            self.d[self.len] = frac.take_from(p.k) as u8;
            self.len += 1;
        }
    }

    /// Gives the place of the first digit that isn't zero.
    ///
    /// # Returns
    ///
    /// Its place; `None` where every digit is zero.
    fn first(&self) -> Option<usize> {
        self.d[..self.len].iter().position(|&x| x != 0)
    }

    /// Gives the place after the last digit that isn't zero.
    ///
    /// # Returns
    ///
    /// The place; 0 where every digit is zero.
    fn end(&self) -> usize {
        self.d[..self.len]
            .iter()
            .rposition(|&x| x != 0)
            .map_or(0, |i| i + 1)
    }

    /// Says whether the digits are a double's fewest that read back as
    /// it: whether its exact digits are its shortest.
    ///
    /// # Arguments
    ///
    /// * `s` - The shortest digits.
    ///
    /// # Returns
    ///
    /// Whether they are the same.
    fn same_as(&self, s: &Short) -> bool {
        let Some(first) = self.first() else {
            return true;
        };
        let end = self.end();
        let exp = self.point as i64 - 1 - first as i64;
        exp == s.exp && self.d[first..end] == s.sig[..s.n]
    }

    /// Replaces the digits with a double's shortest.
    ///
    /// # Arguments
    ///
    /// * `s` - The shortest digits.
    fn set_shortest(&mut self, s: &Short) {
        self.d[..self.len].fill(0);
        if s.exp >= 0 {
            // The integer digits are the first exp + 1 of them, padded
            // with zeros, and the rest the fraction.
            self.point = 2 + s.exp as usize;
            self.d[1..1 + s.n].copy_from_slice(&s.sig[..s.n]);
            self.len = self.point.max(1 + s.n);
        } else {
            self.point = 1;
            let start = self.point + (-s.exp - 1) as usize;
            self.d[start..start + s.n].copy_from_slice(&s.sig[..s.n]);
            self.len = start + s.n;
        }
    }

    /// Drops the digits from `cut` on, rounding as a reading of
    /// `number-format-rounding` says: the integer digits among them become
    /// zeros, and the fraction digits go.
    ///
    /// # Arguments
    ///
    /// * `cut`      - The first digit dropped, at least 1.
    /// * `mode`     - The reading.
    /// * `negative` - Whether the value is negative.
    /// * `field`    - The parameter or argument, for errors.
    ///
    /// # Errors
    ///
    /// `Unformattable` with [`CUT_DIGITS`] where a digit that isn't zero
    /// is dropped under `reject`.
    fn round_at(
        &mut self,
        cut: usize,
        mode: FractionRounding,
        negative: bool,
        field: &'static str,
    ) -> Result<()> {
        use core::cmp::Ordering;
        if cut >= self.len {
            return Ok(());
        }
        let dropped = &self.d[cut..self.len];
        if dropped.iter().any(|&x| x != 0) {
            if mode == FractionRounding::Reject {
                return Err(unformattable(field, CUT_DIGITS));
            }
            let rest = dropped[1..].iter().any(|&x| x != 0);
            let how = match dropped[0].cmp(&5) {
                Ordering::Equal if rest => Ordering::Greater,
                o => o,
            };
            let odd = self.d[cut - 1] % 2 == 1;
            if rounds_up(mode, how, odd, negative) {
                let mut i = cut;
                while i > 0 {
                    i -= 1;
                    if self.d[i] == 9 {
                        self.d[i] = 0;
                    } else {
                        self.d[i] += 1;
                        break;
                    }
                }
            }
        }
        self.d[cut..self.len].fill(0);
        self.len = cut.max(self.point);
        Ok(())
    }
}

/// Shows an integer as text, as its type's NumberFormat asks.
///
/// # Arguments
///
/// * `format` - The type's NumberFormat, with its readings.
/// * `v`      - The value.
/// * `field`  - The parameter or argument, for errors.
/// * `out`    - Where the text goes, in UTF-8.
///
/// # Returns
///
/// The length of the text, in bytes.
///
/// # Errors
///
/// `Unformattable` where the format can't show the value (the reason is
/// one of this module's constants); `OutOfRange` where a negative value
/// is beyond its two's complement size; `NoSpace` where `out` is too
/// small.
pub fn format_int(
    format: &NumberFormat<'_>,
    v: i128,
    field: &'static str,
    out: &mut [u8],
) -> Result<usize> {
    let parts = Parts {
        negative: v < 0,
        int: Big::from_u128(v.unsigned_abs()),
        frac: Big::from_u128(0),
        k: 0,
    };
    render(format, parts, None, field, out)
}

/// Shows an unsigned integer as text, as [`format_int`] shows a signed
/// one: for the values of a 128-bit unsigned type that an `i128` can't
/// hold.
///
/// # Arguments
///
/// * `format` - The type's NumberFormat, with its readings.
/// * `v`      - The value.
/// * `field`  - The parameter or argument, for errors.
/// * `out`    - Where the text goes, in UTF-8.
///
/// # Returns
///
/// The length of the text, in bytes.
///
/// # Errors
///
/// As [`format_int`].
pub fn format_uint(
    format: &NumberFormat<'_>,
    v: u128,
    field: &'static str,
    out: &mut [u8],
) -> Result<usize> {
    let parts = Parts {
        negative: false,
        int: Big::from_u128(v),
        frac: Big::from_u128(0),
        k: 0,
    };
    render(format, parts, None, field, out)
}

/// Shows a float as text, as its type's NumberFormat asks: its exact
/// value, the double's own binary fraction worked out in full, or under
/// `number-format-unbounded:shortest` the fewest digits that read back as
/// it where no `maximumFractionDigits` bounds them.
///
/// # Arguments
///
/// * `format` - The type's NumberFormat, with its readings.
/// * `x`      - The value.
/// * `field`  - The parameter or argument, for errors.
/// * `out`    - Where the text goes, in UTF-8.
///
/// # Returns
///
/// The length of the text, in bytes.
///
/// # Errors
///
/// As [`format_int`].
pub fn format_float(
    format: &NumberFormat<'_>,
    x: f64,
    field: &'static str,
    out: &mut [u8],
) -> Result<usize> {
    if !x.is_finite() {
        valid(format, field)?;
        if format.symbols == Symbols::Reject {
            return Err(unformattable(field, SYMBOL_NOT_FINITE));
        }
        let text: &[u8] = if x.is_nan() {
            b"NaN"
        } else if x > 0.0 {
            b"INF"
        } else {
            b"-INF"
        };
        let mut w = Writer { out, at: 0, field };
        w.put(text)?;
        return Ok(w.at);
    }
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32;
    let man = bits & ((1u64 << 52) - 1);
    // x is m times 2 to the e.
    let (m, e) = if exp == 0 {
        (man, -1074)
    } else {
        (man | (1u64 << 52), exp - 1075)
    };
    let (int, frac, k) = if e >= 0 {
        let mut int = Big::from_u128(u128::from(m));
        int.shl(e as u32);
        (int, Big::from_u128(0), 0)
    } else if e > -64 {
        // The integer part is m shifted right, the fraction its low bits.
        let k = (-e) as u32;
        let int = Big::from_u128(u128::from(m >> k));
        (int, Big::from_u128(u128::from(m & ((1u64 << k) - 1))), k)
    } else {
        (
            Big::from_u128(0),
            Big::from_u128(u128::from(m)),
            (-e) as u32,
        )
    };
    let parts = Parts {
        negative: x.is_sign_negative(),
        int,
        frac,
        k,
    };
    render(format, parts, Some(x), field, out)
}

/// Makes the error that refuses a value.
///
/// # Arguments
///
/// * `field`  - The parameter or argument.
/// * `reason` - Why, one of this module's constants.
///
/// # Returns
///
/// The error.
fn unformattable(field: &'static str, reason: &'static str) -> PacketError {
    PacketError::Unformattable { field, reason }
}

/// Refuses a format that no document may give: a least number of digits
/// above the most.
///
/// # Arguments
///
/// * `format` - The format.
/// * `field`  - The parameter or argument, for errors.
///
/// # Errors
///
/// `Unformattable` with [`MIN_ABOVE_MAX`].
fn valid(format: &NumberFormat<'_>, field: &'static str) -> Result<()> {
    let above = |lo: u64, hi: Option<u64>| hi.is_some_and(|h| lo > h);
    if above(format.minimum_integer_digits, format.maximum_integer_digits)
        || above(
            format.minimum_fraction_digits,
            format.maximum_fraction_digits,
        )
    {
        return Err(unformattable(field, MIN_ABOVE_MAX));
    }
    Ok(())
}

/// Says whether a fraction of `frac` over 2 to the `k` is more than,
/// exactly or less than a half.
///
/// # Arguments
///
/// * `frac` - The numerator, below 2 to the `k`.
/// * `k`    - The power of 2 of the denominator, at least 1.
///
/// # Returns
///
/// How it compares with a half.
fn against_half(frac: &Big, k: u32) -> core::cmp::Ordering {
    use core::cmp::Ordering;
    if !frac.bit(k - 1) {
        return Ordering::Less;
    }
    let mut rest = *frac;
    rest.take_from(k - 1);
    if rest.is_zero() {
        Ordering::Equal
    } else {
        Ordering::Greater
    }
}

/// Says whether dropping digits rounds the kept ones up, under a reading
/// of `number-format-rounding`.
///
/// # Arguments
///
/// * `mode`     - The reading.
/// * `cut`      - How the dropped part compares with half a unit of the
///                last digit kept.
/// * `odd`      - Whether the last digit kept is odd.
/// * `negative` - Whether the value is negative.
///
/// # Returns
///
/// Whether the magnitude kept goes up by one unit of its last digit.
fn rounds_up(
    mode: FractionRounding,
    cut: core::cmp::Ordering,
    odd: bool,
    negative: bool,
) -> bool {
    use core::cmp::Ordering;
    match (mode, cut) {
        (FractionRounding::Truncate | FractionRounding::Reject, _) => false,
        (_, Ordering::Greater) => true,
        (_, Ordering::Less) => false,
        (FractionRounding::HalfEven, Ordering::Equal) => odd,
        // Towards positive infinity: a negative value's magnitude stays.
        (FractionRounding::HalfUp, Ordering::Equal) => !negative,
    }
}

/// Text being written into the caller's buffer.
struct Writer<'o> {
    /// The buffer.
    out: &'o mut [u8],
    /// How much of it is written.
    at: usize,
    /// The parameter or argument, for errors.
    field: &'static str,
}

impl Writer<'_> {
    /// Adds bytes.
    ///
    /// # Arguments
    ///
    /// * `s` - The bytes.
    ///
    /// # Errors
    ///
    /// `NoSpace` where they don't fit.
    fn put(&mut self, s: &[u8]) -> Result<()> {
        let end = self.at + s.len();
        self.out
            .get_mut(self.at..end)
            .ok_or(PacketError::NoSpace { field: self.field })?
            .copy_from_slice(s);
        self.at = end;
        Ok(())
    }

    /// Adds a digit, `a` to `f` from 10 on.
    ///
    /// # Arguments
    ///
    /// * `d` - The digit.
    ///
    /// # Errors
    ///
    /// `NoSpace` where it doesn't fit.
    fn digit(&mut self, d: u8) -> Result<()> {
        let c = if d < 10 { b'0' + d } else { b'a' + d - 10 };
        self.put(&[c])
    }
}

/// What the text of a finite value shows, once its digits are worked
/// out and rounded: places in its [`Digits`], each past those in use a
/// zero.
struct Shown {
    /// The first integer digit shown, after any zeros that pad it.
    int_from: usize,
    /// The place after the last integer digit.
    int_to: usize,
    /// The fewest integer digits, padded with zeros in front.
    pad_to: u64,
    /// The first fraction digit.
    frac_from: usize,
    /// The place after the last fraction digit.
    frac_to: usize,
    /// The power of ten in scientific or engineering notation.
    exponent: Option<i64>,
}

/// Shows a finite value as text, as a NumberFormat asks.
///
/// # Arguments
///
/// * `format` - The format.
/// * `p`      - The value.
/// * `x`      - The value as a double, for a float; its shortest digits
///              are taken from it.
/// * `field`  - The parameter or argument, for errors.
/// * `out`    - Where the text goes.
///
/// # Returns
///
/// The length of the text.
///
/// # Errors
///
/// As [`format_int`].
fn render(
    format: &NumberFormat<'_>,
    mut p: Parts,
    x: Option<f64>,
    field: &'static str,
    out: &mut [u8],
) -> Result<usize> {
    let nope = |reason| Err(unformattable(field, reason));
    valid(format, field)?;
    // Text past the buffer can't be written, which bounds the digits
    // asked for below.
    let room = out.len() as u64;
    if format.minimum_integer_digits > room
        || format.minimum_fraction_digits > room
    {
        return Err(PacketError::NoSpace { field });
    }
    let decimal = format.number_base == Radix::Decimal;
    let sci = format.notation != Notation::Normal;
    if sci {
        if format.exponent == ExponentForm::Reject {
            return nope(EXPONENT);
        }
        if !decimal {
            return nope(EXPONENT_IN_BASE);
        }
        let engineering = format.notation == Notation::Engineering;
        if format.minimum_integer_digits == 0
            || (engineering
                && (format.minimum_integer_digits != 1
                    || format.maximum_fraction_digits.is_some()))
        {
            return nope(EXPONENT_DIGITS);
        }
    }
    if !decimal && format.symbols == Symbols::Reject {
        return nope(SYMBOL_BASE);
    }
    let mut d = Digits::new();
    let negative = p.negative;
    let shown;
    let affixes;
    if decimal {
        d.decimal(&p);
        let has_frac = d.len > d.point;
        if let (Some(x), None) = (x, format.maximum_fraction_digits) {
            if has_frac || sci {
                let s = shortest(x, format.float_bits);
                if !d.same_as(&s) {
                    if format.unbounded == UnboundedFraction::Reject {
                        return nope(UNBOUNDED);
                    }
                    d.set_shortest(&s);
                }
            }
        }
        shown = if sci {
            scientific(format, &mut d, negative, field)?
        } else {
            if let Some(m) = format.maximum_fraction_digits {
                let cut = d.point.saturating_add(m as usize);
                d.round_at(cut, format.rounding, negative, field)?;
            }
            let int_from =
                d.first().filter(|&i| i < d.point).unwrap_or(d.point);
            let least = d.point + format.minimum_fraction_digits as usize;
            Shown {
                int_from,
                int_to: d.point,
                pad_to: format.minimum_integer_digits,
                frac_from: d.point,
                frac_to: least.max(d.end()),
                exponent: None,
            }
        };
        affixes = sign(format, d.first().is_none(), negative, field)?;
    } else {
        let has_frac = p.k != 0 && !p.frac.is_zero();
        if format.minimum_fraction_digits > 0
            || (has_frac && format.maximum_fraction_digits != Some(0))
        {
            return nope(FRACTION_IN_BASE);
        }
        if has_frac {
            if format.rounding == FractionRounding::Reject {
                return nope(CUT_DIGITS);
            }
            let how = against_half(&p.frac, p.k);
            if rounds_up(format.rounding, how, p.int.is_odd(), negative) {
                p.int.increment();
            }
        }
        affixes = sign(format, p.int.is_zero(), negative, field)?;
        if affixes.2 {
            twos(format, &mut p.int, field)?;
        }
        d.integer(p.int, format.number_base.base());
        shown = Shown {
            int_from: 1,
            int_to: d.point,
            pad_to: format.minimum_integer_digits,
            frac_from: d.point,
            frac_to: d.point,
            exponent: None,
        };
    }
    let (prefix, suffix, _) = affixes;
    emit(format, &d, &shown, prefix, suffix, field, out)
}

/// Works out the digits of a value in scientific or engineering
/// notation, rounding them to `maximumFractionDigits`.
///
/// # Arguments
///
/// * `format`   - The format, in one of those notations, which
///                [`render`] has checked it can show.
/// * `d`        - The value's digits in base 10.
/// * `negative` - Whether the value is negative.
/// * `field`    - The parameter or argument, for errors.
///
/// # Returns
///
/// What the text shows.
///
/// # Errors
///
/// As [`Digits::round_at`].
fn scientific(
    format: &NumberFormat<'_>,
    d: &mut Digits,
    negative: bool,
    field: &'static str,
) -> Result<Shown> {
    let engineering = format.notation == Notation::Engineering;
    let least_frac = format.minimum_fraction_digits as usize;
    let Some(mut first) = d.first() else {
        // Zero: its integer digits, all zeros, and a power of 0, as
        // Java's 0E0.
        let n = if engineering {
            1
        } else {
            format.minimum_integer_digits as usize
        };
        return Ok(Shown {
            int_from: DIGITS,
            int_to: DIGITS + n,
            pad_to: 0,
            frac_from: DIGITS + n,
            frac_to: DIGITS + n + least_frac,
            exponent: Some(0),
        });
    };
    // The power of ten of the first digit that isn't zero, and so of the
    // last integer digit shown.
    let mut top = d.point as i64 - 1 - first as i64;
    let place = |top: i64| -> (usize, i64) {
        if engineering {
            let e = top.div_euclid(3) * 3;
            ((top - e + 1) as usize, e)
        } else {
            let n = format.minimum_integer_digits as usize;
            (n, top - (n as i64 - 1))
        }
    };
    let (mut n, mut e) = place(top);
    if let Some(m) = format.maximum_fraction_digits {
        let cut = first.saturating_add(n).saturating_add(m as usize);
        d.round_at(cut, format.rounding, negative, field)?;
        if d.at(first - 1) != 0 {
            // The carry made a digit in front: 9.99 is 1.00E1.
            first -= 1;
            top += 1;
            (n, e) = place(top);
        }
    }
    let int_to = first + n;
    Ok(Shown {
        int_from: first,
        int_to,
        pad_to: 0,
        frac_from: int_to,
        frac_to: (int_to + least_frac).max(d.end()),
        exponent: Some(e),
    })
}

/// Picks the prefix and suffix of a value, as its sign, the readings of
/// `number-format-zero`, `number-format-negative` and
/// `number-format-twos-affixes` say.
///
/// # Arguments
///
/// * `format`   - The format.
/// * `zero`     - Whether the value shows as zero.
/// * `negative` - Whether it is negative, negative zero included.
/// * `field`    - The parameter or argument, for errors.
///
/// # Returns
///
/// The prefix, the suffix, and whether the value shows as its two's
/// complement.
///
/// # Errors
///
/// `Unformattable` where a reading refuses the value.
fn sign<'a>(
    format: &NumberFormat<'a>,
    zero: bool,
    negative: bool,
    field: &'static str,
) -> Result<(&'a str, &'a str, bool)> {
    let nope = |reason| Err(unformattable(field, reason));
    let pos = (format.positive_prefix, format.positive_suffix, false);
    let neg = (format.negative_prefix, format.negative_suffix, false);
    let any = |a: (&str, &str, bool)| !a.0.is_empty() || !a.1.is_empty();
    if zero {
        return match (format.zero, negative) {
            (ZeroSign::BySign, true) => Ok(neg),
            (ZeroSign::BySign, false) => Ok(pos),
            (_, true) if any(neg) || any(pos) => nope(ZERO),
            (_, false) if any(pos) => nope(ZERO),
            _ => Ok(("", "", false)),
        };
    }
    let twos = format.number_base != Radix::Decimal
        && format.negative == NegativeBase::TwosComplement;
    if !negative {
        if twos && any(pos) && format.twos_affixes == TwosAffixes::Reject {
            return nope(TWOS_POSITIVE);
        }
        return Ok(pos);
    }
    match (format.number_base, format.negative) {
        (Radix::Decimal, _) | (_, NegativeBase::SignMagnitude) => Ok(neg),
        (_, NegativeBase::TwosComplement) => {
            if (any(neg) || any(pos))
                && format.twos_affixes == TwosAffixes::Reject
            {
                return nope(TWOS_AFFIXES);
            }
            if format.size_in_bits == 0 {
                return nope(TWOS_NO_SIZE);
            }
            Ok(("", "", true))
        }
        _ => nope(NEGATIVE_IN_BASE),
    }
}

/// Turns a negative value's magnitude into its two's complement at the
/// format's size.
///
/// # Arguments
///
/// * `format` - The format.
/// * `int`    - The magnitude, not zero; the two's complement after.
/// * `field`  - The parameter or argument, for errors.
///
/// # Errors
///
/// `OutOfRange` where the value is beyond the size.
fn twos(
    format: &NumberFormat<'_>,
    int: &mut Big,
    field: &'static str,
) -> Result<()> {
    let bits = format.size_in_bits;
    // The magnitude of a negative value of `bits` bits is at most 2 to
    // the bits - 1.
    let len = int.bit_len();
    let fits = bits < 32 * WORDS as u32
        && (len < bits
            || (len == bits && {
                let mut low = *int;
                low.take_from(bits - 1);
                low.is_zero()
            }));
    if !fits {
        return Err(PacketError::OutOfRange { field });
    }
    *int = int.twos_complement(bits);
    Ok(())
}

/// Writes a value's text: its prefix, integer digits, fraction, power
/// of ten and suffix.
///
/// # Arguments
///
/// * `format` - The format.
/// * `d`      - The value's digits.
/// * `s`      - Which of them show.
/// * `prefix` - The prefix.
/// * `suffix` - The suffix.
/// * `field`  - The parameter or argument, for errors.
/// * `out`    - Where the text goes.
///
/// # Returns
///
/// The length of the text.
///
/// # Errors
///
/// `Unformattable` where a reading refuses what it would show, and
/// `NoSpace` where `out` is too small.
fn emit(
    format: &NumberFormat<'_>,
    d: &Digits,
    s: &Shown,
    prefix: &str,
    suffix: &str,
    field: &'static str,
    out: &mut [u8],
) -> Result<usize> {
    let nope = |reason| Err(unformattable(field, reason));
    let count = (s.int_to - s.int_from) as u64;
    let frac = s.frac_to - s.frac_from;
    if format.maximum_integer_digits.is_some_and(|m| count > m) {
        match format.overflow {
            IntegerOverflow::AllDigits => {}
            IntegerOverflow::ValueError => return nope(TOO_MANY_DIGITS),
            _ => return nope(OVERFLOW),
        }
    }
    let mut width = count.max(s.pad_to);
    if width == 0 {
        if format.no_integer == NoInteger::Reject {
            return nope(NO_INTEGER);
        }
        if frac == 0 {
            // Zero itself shows its one digit.
            width = 1;
        }
    }
    let group = format.show_thousands_grouping && width > 3;
    if group && format.number_base != Radix::Decimal {
        return nope(GROUPING_IN_BASE);
    }
    if group && format.symbols == Symbols::Reject {
        return nope(SYMBOL_GROUPING);
    }
    if frac > 0 && format.symbols == Symbols::Reject {
        return nope(SYMBOL_POINT);
    }
    let mut w = Writer { out, at: 0, field };
    w.put(prefix.as_bytes())?;
    for i in 0..width {
        if group && i > 0 && (width - i).is_multiple_of(3) {
            w.put(b",")?;
        }
        let pad = width - count;
        let digit = if i < pad {
            0
        } else {
            d.at(s.int_from + (i - pad) as usize)
        };
        w.digit(digit)?;
    }
    if frac > 0 {
        w.put(b".")?;
        for i in s.frac_from..s.frac_to {
            w.digit(d.at(i))?;
        }
    }
    if let Some(e) = s.exponent {
        w.put(b"E")?;
        if e < 0 {
            w.put(b"-")?;
        }
        let mut text = Buf { b: [0; 40], n: 0 };
        // A power of ten has at most 20 digits, so this never fails.
        let _ = write!(text, "{}", e.unsigned_abs());
        w.put(&text.b[..text.n])?;
    }
    w.put(suffix.as_bytes())?;
    Ok(w.at)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shows an integer with a format, as text or the error's reason.
    ///
    /// # Arguments
    ///
    /// * `f` - The format.
    /// * `v` - The value.
    ///
    /// # Returns
    ///
    /// The text, or the reason it is refused.
    fn int(f: &NumberFormat<'_>, v: i128) -> std::string::String {
        let mut buf = [0u8; 200];
        match format_int(f, v, "x", &mut buf) {
            Ok(n) => std::str::from_utf8(&buf[..n]).unwrap().into(),
            Err(PacketError::Unformattable { reason, .. }) => reason.into(),
            Err(e) => e.kind().into(),
        }
    }

    /// Shows a float with a format, as text or the error's reason.
    ///
    /// # Arguments
    ///
    /// * `f` - The format.
    /// * `x` - The value.
    ///
    /// # Returns
    ///
    /// The text, or the reason it is refused.
    fn float(f: &NumberFormat<'_>, x: f64) -> std::string::String {
        let mut buf = [0u8; 400];
        match format_float(f, x, "x", &mut buf) {
            Ok(n) => std::str::from_utf8(&buf[..n]).unwrap().into(),
            Err(PacketError::Unformattable { reason, .. }) => reason.into(),
            Err(e) => e.kind().into(),
        }
    }

    /// The schema's defaults with every reading that isn't `reject`
    /// that each setting has first, and all the digits of an overflow.
    const READ: NumberFormat<'static> = NumberFormat {
        rounding: FractionRounding::HalfEven,
        negative: NegativeBase::SignMagnitude,
        symbols: Symbols::PeriodCommaLower,
        exponent: ExponentForm::ENotation,
        unbounded: UnboundedFraction::Shortest,
        zero: ZeroSign::BySign,
        overflow: IntegerOverflow::AllDigits,
        no_integer: NoInteger::BareFraction,
        twos_affixes: TwosAffixes::DigitsOnly,
        ..NumberFormat::DEFAULT
    };

    #[test]
    fn defaults() {
        let f = NumberFormat::DEFAULT;
        assert_eq!(int(&f, 0), "0");
        assert_eq!(int(&f, 42), "42");
        assert_eq!(int(&f, -42), "-42");
        assert_eq!(int(&f, i128::MIN), i128::MIN.to_string());
        let mut buf = [0u8; 64];
        let n = format_uint(&f, u128::MAX, "x", &mut buf).unwrap();
        assert_eq!(&buf[..n], u128::MAX.to_string().as_bytes());
        assert_eq!(float(&f, 3.0), "3");
        assert_eq!(float(&f, -3.0), "-3");
        assert_eq!(float(&f, 1e300), format!("{:.0}", 1e300));
        assert_eq!(float(&f, 0.0), "0");
        // A fraction whose exact digits are its shortest needs only the
        // separator; one whose aren't, the unbounded reading too.
        assert_eq!(float(&f, 2.5), SYMBOL_POINT);
        assert_eq!(float(&f, 0.1), UNBOUNDED);
    }

    #[test]
    fn affixes_and_integer_digits() {
        let f = NumberFormat {
            minimum_integer_digits: 4,
            maximum_integer_digits: Some(5),
            negative_prefix: "(",
            negative_suffix: ")",
            positive_prefix: "+",
            positive_suffix: " V",
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&f, 42), "+0042 V");
        assert_eq!(int(&f, -42), "(0042)");
        assert_eq!(int(&f, 99999), "+99999 V");
        assert_eq!(int(&f, 100000), OVERFLOW);
        assert_eq!(int(&f, 0), ZERO);
        let mut small = [0u8; 3];
        assert_eq!(
            format_int(&f, 42, "x", &mut small),
            Err(PacketError::NoSpace { field: "x" })
        );
    }

    #[test]
    fn a_minimum_above_the_maximum_is_refused() {
        for f in [
            NumberFormat {
                minimum_integer_digits: 3,
                maximum_integer_digits: Some(2),
                ..READ
            },
            NumberFormat {
                minimum_fraction_digits: 3,
                maximum_fraction_digits: Some(2),
                ..READ
            },
        ] {
            assert_eq!(int(&f, 1), MIN_ABOVE_MAX);
            assert_eq!(float(&f, f64::NAN), MIN_ABOVE_MAX);
        }
    }

    #[test]
    fn symbols() {
        let g = NumberFormat {
            show_thousands_grouping: true,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&g, 1234), SYMBOL_GROUPING);
        // Three digits have no group to mark.
        assert_eq!(int(&g, -999), "-999");
        let f = NumberFormat::DEFAULT;
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(float(&f, x), SYMBOL_NOT_FINITE);
        }
        let hex = NumberFormat {
            number_base: Radix::Hexadecimal,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&hex, 9), SYMBOL_BASE);
        let frac = NumberFormat {
            minimum_fraction_digits: 2,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&frac, 1), SYMBOL_POINT);

        let g = NumberFormat {
            show_thousands_grouping: true,
            ..READ
        };
        assert_eq!(int(&g, 1234567), "1,234,567");
        assert_eq!(int(&g, -1234), "-1,234");
        assert_eq!(int(&g, 123), "123");
        let padded = NumberFormat {
            minimum_integer_digits: 5,
            ..g
        };
        assert_eq!(int(&padded, 42), "00,042");
        assert_eq!(float(&READ, f64::NAN), "NaN");
        // NaN and the infinities take no prefix or suffix.
        let framed = NumberFormat {
            positive_prefix: "+",
            positive_suffix: " V",
            negative_prefix: "(",
            negative_suffix: ")",
            ..READ
        };
        assert_eq!(float(&framed, f64::NAN), "NaN");
        assert_eq!(float(&framed, f64::INFINITY), "INF");
        assert_eq!(float(&framed, f64::NEG_INFINITY), "-INF");
        assert_eq!(float(&READ, f64::INFINITY), "INF");
        assert_eq!(float(&READ, f64::NEG_INFINITY), "-INF");
        let frac = NumberFormat {
            minimum_fraction_digits: 2,
            ..READ
        };
        assert_eq!(int(&frac, 1), "1.00");
        assert_eq!(float(&frac, 2.5), "2.50");
        let hex = NumberFormat {
            number_base: Radix::Hexadecimal,
            ..READ
        };
        assert_eq!(int(&hex, 255), "ff");
        assert_eq!(int(&hex, 0xabc), "abc");
        let grouped = NumberFormat {
            show_thousands_grouping: true,
            ..hex
        };
        assert_eq!(int(&grouped, 0xfff), "fff");
        assert_eq!(int(&grouped, 0x1000), GROUPING_IN_BASE);
    }

    #[test]
    fn notation() {
        let sci = NumberFormat {
            notation: Notation::Scientific,
            ..READ
        };
        let eng = NumberFormat {
            notation: Notation::Engineering,
            ..READ
        };
        for f in [sci, eng] {
            let reject = NumberFormat {
                exponent: ExponentForm::Reject,
                ..f
            };
            assert_eq!(int(&reject, 1), EXPONENT);
            assert_eq!(int(&f, 0), "0E0");
            assert_eq!(float(&f, -0.0), "-0E0");
        }
        assert_eq!(int(&sci, 12300), "1.23E4");
        assert_eq!(int(&sci, -12300), "-1.23E4");
        assert_eq!(int(&sci, 7), "7E0");
        assert_eq!(float(&sci, 0.00123), "1.23E-3");
        // The fewest digits of the double nearest 1e23, not its exact
        // 99999999999999991611392.
        assert_eq!(float(&sci, 1e23), "1E23");
        let exact = NumberFormat {
            unbounded: UnboundedFraction::Reject,
            ..sci
        };
        assert_eq!(float(&exact, 1e23), UNBOUNDED);
        // minimumIntegerDigits integer digits, as Java's 00.###E0.
        let two = NumberFormat {
            minimum_integer_digits: 2,
            ..sci
        };
        assert_eq!(float(&two, 0.00123), "12.3E-4");
        assert_eq!(int(&two, 5), "50E-1");
        // Rounded to maximumFractionDigits, a carry moving the power.
        let one = NumberFormat {
            maximum_fraction_digits: Some(1),
            ..sci
        };
        assert_eq!(float(&one, 9.96), "1E1");
        assert_eq!(int(&one, 12345), "1.2E4");
        let one_least = NumberFormat {
            minimum_fraction_digits: 1,
            ..one
        };
        assert_eq!(float(&one_least, 9.96), "1.0E1");
        assert_eq!(int(&one_least, 0), "0.0E0");
        let cut = NumberFormat {
            rounding: FractionRounding::Reject,
            ..one
        };
        assert_eq!(int(&cut, 12345), CUT_DIGITS);
        assert_eq!(int(&cut, 12000), "1.2E4");
        assert_eq!(int(&eng, 12345), "12.345E3");
        assert_eq!(int(&eng, 123456), "123.456E3");
        assert_eq!(int(&eng, 1000), "1E3");
        assert_eq!(float(&eng, 0.00123), "1.23E-3");
        assert_eq!(float(&eng, 0.000123), "123E-6");
        // What has no reading yet.
        for f in [
            NumberFormat {
                minimum_integer_digits: 0,
                ..sci
            },
            NumberFormat {
                minimum_integer_digits: 2,
                ..eng
            },
            NumberFormat {
                maximum_fraction_digits: Some(2),
                ..eng
            },
        ] {
            assert_eq!(int(&f, 1), EXPONENT_DIGITS);
        }
        let hex = NumberFormat {
            number_base: Radix::Hexadecimal,
            ..sci
        };
        assert_eq!(int(&hex, 1), EXPONENT_IN_BASE);
        // Grouping covers the digits before the point as in normal
        // notation.
        let grouped = NumberFormat {
            minimum_integer_digits: 4,
            show_thousands_grouping: true,
            ..sci
        };
        assert_eq!(int(&grouped, 12345678), "1,234.5678E4");
        let strict = NumberFormat {
            symbols: Symbols::Reject,
            ..grouped
        };
        assert_eq!(int(&strict, 12345678), SYMBOL_GROUPING);
    }

    #[test]
    fn unbounded_fractions() {
        assert_eq!(float(&READ, 0.1), "0.1");
        assert_eq!(float(&READ, 1.0 / 3.0), "0.3333333333333333");
        assert_eq!(float(&READ, -2.5), "-2.5");
        // Rust's own text of a double is its fewest digits too.
        for x in [5e-324, 1e-7, 123.456, -0.3] {
            assert_eq!(float(&READ, x), format!("{x}"), "{x}");
        }
        // A whole double shows its exact integer digits under every
        // reading, as it has no fraction.
        assert_eq!(float(&READ, 1e23), "99999999999999991611392");
        let exact = NumberFormat {
            unbounded: UnboundedFraction::Reject,
            ..READ
        };
        assert_eq!(float(&exact, 1e23), "99999999999999991611392");
        assert_eq!(float(&exact, 2.5), "2.5");
        assert_eq!(float(&exact, 0.1), UNBOUNDED);
        // A single precision value shows the fewest digits of its own
        // size; one of a single precision format that isn't such a value
        // shows a double's.
        let single = NumberFormat {
            float_bits: 32,
            ..READ
        };
        assert_eq!(float(&single, f64::from(0.1f32)), "0.1");
        assert_eq!(float(&READ, f64::from(0.1f32)), "0.10000000149011612");
        assert_eq!(float(&single, 0.1), "0.1");
        assert_eq!(float(&single, 1.0 / 3.0), "0.3333333333333333");
        assert_eq!(float(&single, f64::from(1.0f32 / 3.0)), "0.33333334");
        let strict = NumberFormat {
            unbounded: UnboundedFraction::Reject,
            ..single
        };
        assert_eq!(float(&strict, 0.5), "0.5");
        assert_eq!(float(&strict, f64::from(0.1f32)), UNBOUNDED);
    }

    #[test]
    fn zero() {
        let plus = NumberFormat {
            positive_prefix: "+",
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&plus, 0), ZERO);
        assert_eq!(float(&NumberFormat::DEFAULT, -0.0), ZERO);
        let bare = NumberFormat {
            negative_prefix: "",
            ..NumberFormat::DEFAULT
        };
        assert_eq!(float(&bare, -0.0), "0");
        // A negative value that rounds to zero is a negative zero too.
        let whole = NumberFormat {
            maximum_fraction_digits: Some(0),
            rounding: FractionRounding::HalfEven,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(float(&whole, -0.25), ZERO);
        assert_eq!(float(&whole, 0.25), "0");

        let plus = NumberFormat {
            positive_prefix: "+",
            ..READ
        };
        assert_eq!(int(&plus, 0), "+0");
        assert_eq!(float(&plus, -0.0), "-0");
        let whole = NumberFormat {
            maximum_fraction_digits: Some(0),
            ..plus
        };
        assert_eq!(float(&whole, -0.25), "-0");
        assert_eq!(float(&whole, 0.25), "+0");
    }

    #[test]
    fn overflow() {
        let f = |o| NumberFormat {
            maximum_integer_digits: Some(2),
            overflow: o,
            ..READ
        };
        assert_eq!(int(&f(IntegerOverflow::Reject), 123), OVERFLOW);
        assert_eq!(int(&f(IntegerOverflow::ValueError), 123), TOO_MANY_DIGITS);
        assert_eq!(int(&f(IntegerOverflow::AllDigits), 123), "123");
        assert_eq!(int(&f(IntegerOverflow::Reject), -99), "-99");
        let sci = NumberFormat {
            notation: Notation::Engineering,
            ..f(IntegerOverflow::ValueError)
        };
        assert_eq!(int(&sci, 99), "99E0");
        assert_eq!(int(&sci, 999), TOO_MANY_DIGITS);
    }

    #[test]
    fn no_integer() {
        let f = |r| NumberFormat {
            minimum_integer_digits: 0,
            maximum_fraction_digits: Some(1),
            no_integer: r,
            ..READ
        };
        let bare = f(NoInteger::BareFraction);
        assert_eq!(float(&bare, 0.5), ".5");
        assert_eq!(float(&bare, -0.5), "-.5");
        assert_eq!(float(&bare, 0.0), "0");
        assert_eq!(int(&bare, 7), "7");
        let reject = f(NoInteger::Reject);
        assert_eq!(float(&reject, 0.5), NO_INTEGER);
        assert_eq!(int(&reject, 0), NO_INTEGER);
        assert_eq!(int(&reject, 7), "7");
    }

    #[test]
    fn bases() {
        let at = |b| NumberFormat {
            number_base: b,
            minimum_integer_digits: 4,
            ..READ
        };
        assert_eq!(int(&at(Radix::Binary), 5), "0101");
        assert_eq!(int(&at(Radix::Octal), 8), "0010");
        assert_eq!(int(&at(Radix::Hexadecimal), 0x99), "0099");
        assert_eq!(int(&at(Radix::Decimal), 99), "0099");
        // A float that is whole shows in any base.
        assert_eq!(float(&at(Radix::Octal), 64.0), "0100");
        // A fraction doesn't.
        assert_eq!(float(&at(Radix::Octal), 64.5), FRACTION_IN_BASE);
        let f = NumberFormat {
            minimum_fraction_digits: 1,
            ..at(Radix::Binary)
        };
        assert_eq!(int(&f, 1), FRACTION_IN_BASE);
        // Unless it is rounded away.
        let f = NumberFormat {
            maximum_fraction_digits: Some(0),
            ..at(Radix::Octal)
        };
        assert_eq!(float(&f, 64.5), "0100");
        assert_eq!(float(&f, 64.75), "0101");
    }

    #[test]
    fn negative_in_base() {
        let f = |n, b| NumberFormat {
            number_base: b,
            negative: n,
            twos_affixes: TwosAffixes::Reject,
            size_in_bits: 8,
            ..READ
        };
        let o = Radix::Octal;
        assert_eq!(int(&f(NegativeBase::Reject, o), -1), NEGATIVE_IN_BASE);
        assert_eq!(int(&f(NegativeBase::Reject, o), 1), "1");
        assert_eq!(int(&f(NegativeBase::SignMagnitude, o), -9), "-11");
        let b = Radix::Binary;
        assert_eq!(int(&f(NegativeBase::SignMagnitude, b), -5), "-101");
        let t = NumberFormat {
            negative_prefix: "",
            ..f(NegativeBase::TwosComplement, o)
        };
        assert_eq!(int(&t, -1), "377");
        assert_eq!(int(&t, -128), "200");
        assert_eq!(int(&t, -129), "OutOfRange");
        assert_eq!(int(&t, 5), "5");
        assert_eq!(int(&f(NegativeBase::TwosComplement, o), -1), TWOS_AFFIXES);
        // Under digits-only the two's complement shows no prefix or
        // suffix, and a positive value its own.
        let plain = NumberFormat {
            positive_prefix: "+",
            twos_affixes: TwosAffixes::DigitsOnly,
            ..f(NegativeBase::TwosComplement, Radix::Hexadecimal)
        };
        assert_eq!(int(&plain, -1), "ff");
        assert_eq!(int(&plain, 5), "+5");
        // Under reject a positive value is refused where it would take a
        // prefix in such a format, and shown where it would take none.
        let strict = NumberFormat {
            twos_affixes: TwosAffixes::Reject,
            ..plain
        };
        assert_eq!(int(&strict, 5), TWOS_POSITIVE);
        assert_eq!(int(&t, 5), "5");
        // A format whose negative values aren't two's complements shows a
        // positive value's prefix under every reading.
        let signed = NumberFormat {
            negative: NegativeBase::SignMagnitude,
            ..strict
        };
        assert_eq!(int(&signed, 5), "+5");
        let none = NumberFormat {
            size_in_bits: 0,
            ..t
        };
        assert_eq!(int(&none, -1), TWOS_NO_SIZE);
        let wide = NumberFormat {
            number_base: Radix::Binary,
            size_in_bits: 128,
            ..t
        };
        assert_eq!(int(&wide, -1), "1".repeat(128));
        assert_eq!(int(&wide, i128::MIN), format!("1{}", "0".repeat(127)));
        // Base 10 shows the sign whatever the reading.
        assert_eq!(int(&f(NegativeBase::Reject, Radix::Decimal), -1), "-1");
    }

    #[test]
    fn rounding() {
        use FractionRounding::*;
        let f = |r, most| NumberFormat {
            maximum_fraction_digits: Some(most),
            rounding: r,
            ..READ
        };
        // Whole values and ones with no more digits than allowed need no
        // rounding.
        assert_eq!(float(&f(Reject, 0), 2.0), "2");
        assert_eq!(float(&f(Reject, 0), 2.5), CUT_DIGITS);
        assert_eq!(float(&f(Reject, 1), 2.5), "2.5");
        let cases: [(f64, [&str; 3]); 10] = [
            // half-even, half-up, truncate
            (2.5, ["2", "3", "2"]),
            (3.5, ["4", "4", "3"]),
            (-2.5, ["-2", "-2", "-2"]),
            (-3.5, ["-4", "-3", "-3"]),
            (2.4, ["2", "2", "2"]),
            (2.6, ["3", "3", "2"]),
            (-0.4, ["-0"; 3]),
            (0.5, ["0", "1", "0"]),
            (9.5, ["10", "10", "9"]),
            (99.75, ["100", "100", "99"]),
        ];
        for (x, want) in cases {
            for (r, w) in [HalfEven, HalfUp, Truncate].into_iter().zip(want) {
                assert_eq!(float(&f(r, 0), x), w, "{x} {r:?}");
            }
        }
        let cases: [(f64, [&str; 3]); 4] = [
            (2.125, ["2.12", "2.13", "2.12"]),
            (-2.125, ["-2.12", "-2.12", "-2.12"]),
            (9.996, ["10", "10", "9.99"]),
            (2.0001, ["2", "2", "2"]),
        ];
        for (x, want) in cases {
            for (r, w) in [HalfEven, HalfUp, Truncate].into_iter().zip(want) {
                assert_eq!(float(&f(r, 2), x), w, "{x} {r:?}");
            }
        }
        assert_eq!(float(&f(Reject, 2), 2.0001), CUT_DIGITS);
        // A float is rounded from its exact value: the double nearest
        // 2.675 is just below it, and the one nearest 0.995 too.
        assert_eq!(float(&f(HalfUp, 2), 2.675), "2.67");
        assert_eq!(float(&f(HalfUp, 2), 0.995), "0.99");
        assert_eq!(float(&f(HalfUp, 1), 0.96), "1");
        assert_eq!(float(&f(Truncate, 1), 0.96), "0.9");
        // 0.25 is exact: a tie at one digit.
        assert_eq!(float(&f(HalfEven, 1), 0.25), "0.2");
        assert_eq!(float(&f(HalfUp, 1), 0.25), "0.3");
        // The smallest double, rounded away.
        assert_eq!(float(&f(HalfEven, 3), 5e-324), "0");
        assert_eq!(float(&f(Reject, 3), 5e-324), CUT_DIGITS);
    }

    #[test]
    fn every_digit_of_the_extremes() {
        let all = NumberFormat {
            maximum_fraction_digits: Some(2000),
            ..READ
        };
        let mut buf = [0u8; 1200];
        let n = format_float(&all, 5e-324, "x", &mut buf).unwrap();
        let text = std::str::from_utf8(&buf[..n]).unwrap();
        assert_eq!(text.len(), 2 + 1074);
        assert!(text.starts_with("0.000"), "{text}");
        assert!(text.ends_with("5"), "{text}");
        let n = format_float(&all, f64::MAX, "x", &mut buf).unwrap();
        assert_eq!(
            std::str::from_utf8(&buf[..n]).unwrap(),
            format!("{:.0}", f64::MAX)
        );
        let n = format_float(&READ, -f64::MIN_POSITIVE, "x", &mut buf).unwrap();
        assert_eq!(
            std::str::from_utf8(&buf[..n]).unwrap(),
            format!("{}", -f64::MIN_POSITIVE)
        );
    }
}
