//! A parameter's or argument's value shown as text, as its type's XTCE
//! `ToString` element asks through its `NumberFormat` (XTCE 1.3 schema,
//! `NumberFormatType`): the number base, the least and most integer and
//! fraction digits, the prefixes and suffixes of negative and positive
//! values, thousands grouping and notation.
//!
//! What XTCE leaves open about it (incomplete 11) is read as the
//! `--resolve-open` settings `number-format-rounding` and
//! `number-format-negative` say, which a [`NumberFormat`] carries as
//! [`FractionRounding`] and [`NegativeBase`]. Each point of it that XTCE
//! leaves open and that has no reading yet is refused as not implemented
//! where a value reaches it: which characters separate a fraction and
//! group thousands, scientific and engineering notation, how NaN and the
//! infinities are written, the letters of hexadecimal digits, what zero's
//! and negative zero's prefixes and suffixes are, what a value with more
//! integer digits than `maximumIntegerDigits` shows, a
//! `minimumIntegerDigits` of 0 for a value whose integer part is zero, a
//! least number of digits above the most, the digits of a fraction with
//! no `maximumFractionDigits`, and the prefixes and suffixes of a
//! two's complement value or one with no size to take it at.
//!
//! Nothing here allocates: the text is written into the caller's buffer,
//! and the integers worked on are held in fixed arrays.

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
    /// Scientific notation, `scientific`: not implemented.
    Scientific,
    /// Engineering notation, `engineering`: not implemented.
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
    /// [`NumberFormat::size_in_bits`], the size of the type's encoding.
    TwosComplement,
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
    /// The size in bits of the type's integer encoding, which
    /// [`NegativeBase::TwosComplement`] shows a negative value at; 0 where
    /// there is none.
    pub size_in_bits: u32,
}

impl NumberFormat<'static> {
    /// A `NumberFormat` with every attribute left out: each the schema's
    /// default, with the `reject` readings and no encoding size.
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
        size_in_bits: 0,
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
    /// Why a value is refused that would show digits after the integer part:
    /// which character separates them XTCE leaves to the locale.
    NI_DECIMAL_POINT = "not implemented: it would show digits \
        after the integer part, and XTCE leaves the character that separates \
        them to the locale";
    /// Why a value with a fraction is refused where there is no
    /// `maximumFractionDigits`.
    NI_UNBOUNDED = "not implemented: it has a fraction, and its \
        NumberFormat has no maximumFractionDigits, for which XTCE asks for the \
        digits that \"fully characterize the value\" without saying which";
    /// Why `showThousandsGrouping="true"` is refused.
    NI_GROUPING = "not implemented: its NumberFormat's \
        showThousandsGrouping is true, and XTCE leaves the grouping character \
        and the size of the groups to the locale";
    /// Why a notation other than `normal` is refused.
    NI_NOTATION = "not implemented: its NumberFormat's notation \
        is scientific or engineering, whose form XTCE leaves to the locale";
    /// Why a NaN or an infinity is refused.
    NI_NOT_FINITE = "not implemented: it is NaN or infinite, \
        which XTCE doesn't say how to show";
    /// Why a hexadecimal digit from 10 to 15 is refused.
    NI_HEX_LETTERS = "not implemented: it has a hexadecimal \
        digit from 10 to 15, and XTCE doesn't say whether its letter is upper \
        or lower case";
    /// Why zero is refused where there is a positive prefix or suffix.
    NI_ZERO = "not implemented: it is zero, and its \
        NumberFormat has a positivePrefix or positiveSuffix, which XTCE says \
        is specific to the implementation for zero";
    /// Why negative zero is refused where there is a negative prefix or
    /// suffix.
    NI_NEGATIVE_ZERO = "not implemented: it is negative zero, or \
        a negative value that shows as zero once rounded, and XTCE doesn't \
        say whether the negative prefix and suffix show";
    /// Why a value with more integer digits than `maximumIntegerDigits` is
    /// refused.
    NI_MAX_INTEGER = "not implemented: it has more integer \
        digits than its NumberFormat's maximumIntegerDigits, and XTCE doesn't \
        say what is shown then";
    /// Why a zero integer part is refused where `minimumIntegerDigits` is 0.
    NI_NO_INTEGER = "not implemented: its integer part is \
        zero, and its NumberFormat's minimumIntegerDigits is 0, and XTCE \
        doesn't say whether a digit shows";
    /// Why a least number of digits above the most is refused.
    NI_MIN_ABOVE_MAX = "not implemented: its NumberFormat's \
        minimumIntegerDigits or minimumFractionDigits is above the matching \
        maximum, and XTCE doesn't say which wins";
    /// Why a two's complement value is refused where it has a prefix or a
    /// suffix.
    NI_TWOS_AFFIXES = "not implemented: under \
        number-format-negative:twos-complement it is negative, and its \
        NumberFormat has a prefix or suffix, and XTCE doesn't say which, if \
        any, a two's complement value shows";
    /// Why a two's complement value is refused where there is no size to
    /// take it at.
    NI_TWOS_SIZE = "not implemented: under \
        number-format-negative:twos-complement it is negative, and its type \
        has no integer encoding whose size its two's complement is taken at";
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
    render(format, parts, field, out)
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
    render(format, parts, field, out)
}

/// Shows a float as text, as its type's NumberFormat asks: its exact
/// value, the double's own binary fraction worked out in full.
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
        return Err(unformattable(field, NI_NOT_FINITE));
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
    render(format, parts, field, out)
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

/// Drops the fraction digits beyond `maximumFractionDigits`, rounding as
/// the format's reading says, and says whether any fraction digit that
/// isn't zero is left, which would have to be shown.
///
/// # Arguments
///
/// * `format` - The format.
/// * `p`      - The value; its integer part goes up by one where the
///              rounding carries into it.
/// * `field`  - The parameter or argument, for errors.
///
/// # Returns
///
/// Whether a fraction digit that isn't zero is left.
///
/// # Errors
///
/// `Unformattable` with [`CUT_DIGITS`] where a digit that isn't zero is
/// dropped under `reject`, or [`NI_UNBOUNDED`] where there is a fraction
/// and no `maximumFractionDigits`.
fn round_fraction(
    format: &NumberFormat<'_>,
    p: &mut Parts,
    field: &'static str,
) -> Result<bool> {
    use core::cmp::Ordering;
    if p.k == 0 || p.frac.is_zero() {
        return Ok(false);
    }
    let Some(most) = format.maximum_fraction_digits else {
        return Err(unformattable(field, NI_UNBOUNDED));
    };
    // The digits kept, worked out without being stored, as none can be
    // shown yet: whether any isn't zero, whether all are nines, and the
    // last one's parity.
    let (mut any, mut nines, mut odd) = (false, true, p.int.is_odd());
    let mut kept = 0u64;
    while kept < most && !p.frac.is_zero() {
        p.frac.mul_small(10);
        let d = p.frac.take_from(p.k);
        any |= d != 0;
        nines &= d == 9;
        odd = d % 2 == 1;
        kept += 1;
    }
    if p.frac.is_zero() {
        // Nothing is dropped; the digits after the last kept are zeros.
        return Ok(any);
    }
    let cut = if most == 0 {
        against_half(&p.frac, p.k)
    } else {
        // The next digit, and whether anything follows it.
        p.frac.mul_small(10);
        let d = p.frac.take_from(p.k);
        match d.cmp(&5) {
            Ordering::Equal if !p.frac.is_zero() => Ordering::Greater,
            o => o,
        }
    };
    if format.rounding == FractionRounding::Reject {
        return Err(unformattable(field, CUT_DIGITS));
    }
    if !rounds_up(format.rounding, cut, odd, p.negative) {
        return Ok(any);
    }
    if nines {
        // Every digit kept is a nine, or none is kept: the carry goes into
        // the integer part, and leaves only zeros after it.
        p.int.increment();
        return Ok(false);
    }
    Ok(true)
}

/// Shows a finite value as text, as a NumberFormat asks.
///
/// # Arguments
///
/// * `format` - The format.
/// * `p`      - The value.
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
    field: &'static str,
    out: &mut [u8],
) -> Result<usize> {
    let nope = |reason| Err(unformattable(field, reason));
    if format.show_thousands_grouping {
        return nope(NI_GROUPING);
    }
    if format.notation != Notation::Normal {
        return nope(NI_NOTATION);
    }
    let above = |lo: u64, hi: Option<u64>| hi.is_some_and(|h| lo > h);
    if above(format.minimum_integer_digits, format.maximum_integer_digits)
        || above(
            format.minimum_fraction_digits,
            format.maximum_fraction_digits,
        )
    {
        return nope(NI_MIN_ABOVE_MAX);
    }
    let has_frac = p.k != 0 && !p.frac.is_zero();
    if format.number_base != Radix::Decimal
        && (format.minimum_fraction_digits > 0
            || (has_frac && format.maximum_fraction_digits != Some(0)))
    {
        return nope(FRACTION_IN_BASE);
    }
    if round_fraction(format, &mut p, field)? {
        return nope(NI_DECIMAL_POINT);
    }
    // Zero as shown, after rounding: -0.25 with no fraction digits shows
    // as a negative zero, as -0.0 does.
    let zero = p.int.is_zero();
    if format.minimum_fraction_digits > 0 {
        return nope(NI_DECIMAL_POINT);
    }
    let base = format.number_base.base();
    let mut twos = false;
    let (prefix, suffix) = if zero && p.negative {
        if !format.negative_prefix.is_empty()
            || !format.negative_suffix.is_empty()
        {
            return nope(NI_NEGATIVE_ZERO);
        }
        if !format.positive_prefix.is_empty()
            || !format.positive_suffix.is_empty()
        {
            return nope(NI_ZERO);
        }
        ("", "")
    } else if zero {
        if !format.positive_prefix.is_empty()
            || !format.positive_suffix.is_empty()
        {
            return nope(NI_ZERO);
        }
        ("", "")
    } else if p.negative {
        match (format.number_base, format.negative) {
            (Radix::Decimal, _) | (_, NegativeBase::SignMagnitude) => {
                (format.negative_prefix, format.negative_suffix)
            }
            (_, NegativeBase::Reject) => return nope(NEGATIVE_IN_BASE),
            (_, NegativeBase::TwosComplement) => {
                if !format.negative_prefix.is_empty()
                    || !format.negative_suffix.is_empty()
                    || !format.positive_prefix.is_empty()
                    || !format.positive_suffix.is_empty()
                {
                    return nope(NI_TWOS_AFFIXES);
                }
                if format.size_in_bits == 0 {
                    return nope(NI_TWOS_SIZE);
                }
                twos = true;
                ("", "")
            }
        }
    } else {
        (format.positive_prefix, format.positive_suffix)
    };
    if twos && !p.int.is_zero() {
        let bits = format.size_in_bits;
        // The magnitude of a negative value of `bits` bits is at most 2 to
        // the bits - 1.
        let len = p.int.bit_len();
        let fits = bits < 32 * WORDS as u32
            && (len < bits
                || (len == bits && {
                    let mut low = p.int;
                    low.take_from(bits - 1);
                    low.is_zero()
                }));
        if !fits {
            return Err(PacketError::OutOfRange { field });
        }
        p.int = p.int.twos_complement(bits);
    }
    let room = PacketError::NoSpace { field };
    let mut at = 0;
    let put = |out: &mut [u8], at: &mut usize, s: &[u8]| {
        let end = *at + s.len();
        out.get_mut(*at..end)
            .ok_or(room.clone())?
            .copy_from_slice(s);
        *at = end;
        Ok::<(), PacketError>(())
    };
    put(out, &mut at, prefix.as_bytes())?;
    // The integer digits, least significant first, then turned round.
    let start = at;
    let mut digits = 0u64;
    while !p.int.is_zero() {
        let d = p.int.div_small(base);
        if d >= 10 {
            return nope(NI_HEX_LETTERS);
        }
        put(out, &mut at, &[b'0' + d as u8])?;
        digits += 1;
    }
    if format.maximum_integer_digits.is_some_and(|m| digits > m) {
        return nope(NI_MAX_INTEGER);
    }
    if digits == 0 && format.minimum_integer_digits == 0 {
        return nope(NI_NO_INTEGER);
    }
    while digits < format.minimum_integer_digits {
        put(out, &mut at, b"0")?;
        digits += 1;
    }
    out[start..at].reverse();
    put(out, &mut at, suffix.as_bytes())?;
    Ok(at)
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
        // A fraction with no maximumFractionDigits.
        assert_eq!(float(&f, 2.5), NI_UNBOUNDED);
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
        assert_eq!(int(&f, 100000), NI_MAX_INTEGER);
        assert_eq!(int(&f, 0), NI_ZERO);
        let none = NumberFormat {
            minimum_integer_digits: 0,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&none, 7), "7");
        assert_eq!(int(&none, 0), NI_NO_INTEGER);
        let bad = NumberFormat {
            minimum_integer_digits: 3,
            maximum_integer_digits: Some(2),
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&bad, 1), NI_MIN_ABOVE_MAX);
        let bad = NumberFormat {
            minimum_fraction_digits: 3,
            maximum_fraction_digits: Some(2),
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&bad, 1), NI_MIN_ABOVE_MAX);
        let mut small = [0u8; 3];
        assert_eq!(
            format_int(&f, 42, "x", &mut small),
            Err(PacketError::NoSpace { field: "x" })
        );
    }

    #[test]
    fn not_implemented() {
        let g = NumberFormat {
            show_thousands_grouping: true,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&g, 1), NI_GROUPING);
        for n in [Notation::Scientific, Notation::Engineering] {
            let s = NumberFormat {
                notation: n,
                ..NumberFormat::DEFAULT
            };
            assert_eq!(int(&s, 1), NI_NOTATION);
        }
        let f = NumberFormat::DEFAULT;
        assert_eq!(float(&f, f64::NAN), NI_NOT_FINITE);
        assert_eq!(float(&f, f64::INFINITY), NI_NOT_FINITE);
        assert_eq!(float(&f, f64::NEG_INFINITY), NI_NOT_FINITE);
        assert_eq!(float(&f, -0.0), NI_NEGATIVE_ZERO);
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
        assert_eq!(float(&whole, -0.25), NI_NEGATIVE_ZERO);
        assert_eq!(float(&whole, 0.25), "0");
        let frac = NumberFormat {
            minimum_fraction_digits: 2,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&frac, 1), NI_DECIMAL_POINT);
        let hex = NumberFormat {
            number_base: Radix::Hexadecimal,
            ..NumberFormat::DEFAULT
        };
        assert_eq!(int(&hex, 9), "9");
        assert_eq!(int(&hex, 0x19), "19");
        assert_eq!(int(&hex, 10), NI_HEX_LETTERS);
    }

    #[test]
    fn bases() {
        let at = |b| NumberFormat {
            number_base: b,
            minimum_integer_digits: 4,
            ..NumberFormat::DEFAULT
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
            rounding: FractionRounding::HalfEven,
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
            size_in_bits: 8,
            ..NumberFormat::DEFAULT
        };
        let o = Radix::Octal;
        assert_eq!(int(&f(NegativeBase::Reject, o), -1), NEGATIVE_IN_BASE);
        assert_eq!(int(&f(NegativeBase::Reject, o), 1), "1");
        assert_eq!(int(&f(NegativeBase::SignMagnitude, o), -9), "-11");
        let b = Radix::Binary;
        assert_eq!(int(&f(NegativeBase::SignMagnitude, b), -5), "-101");
        // Two's complement takes no prefix or suffix yet.
        let t = NumberFormat {
            negative_prefix: "",
            ..f(NegativeBase::TwosComplement, o)
        };
        assert_eq!(int(&t, -1), "377");
        assert_eq!(int(&t, -128), "200");
        assert_eq!(int(&t, -129), "OutOfRange");
        assert_eq!(int(&t, 5), "5");
        assert_eq!(
            int(&f(NegativeBase::TwosComplement, o), -1),
            NI_TWOS_AFFIXES
        );
        let none = NumberFormat {
            size_in_bits: 0,
            ..t
        };
        assert_eq!(int(&none, -1), NI_TWOS_SIZE);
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
            ..NumberFormat::DEFAULT
        };
        // Whole values and ones with no more digits than allowed need no
        // rounding.
        assert_eq!(float(&f(Reject, 0), 2.0), "2");
        assert_eq!(float(&f(Reject, 0), 2.5), CUT_DIGITS);
        assert_eq!(float(&f(Reject, 1), 2.5), NI_DECIMAL_POINT);
        let cases: [(f64, [&str; 3]); 8] = [
            // half-even, half-up, truncate
            (2.5, ["2", "3", "2"]),
            (3.5, ["4", "4", "3"]),
            (-2.5, ["-2", "-2", "-2"]),
            (-3.5, ["-4", "-3", "-3"]),
            (2.4, ["2", "2", "2"]),
            (2.6, ["3", "3", "2"]),
            (-0.4, [NI_NEGATIVE_ZERO; 3]),
            (0.5, ["0", "1", "0"]),
        ];
        for (x, want) in cases {
            for (r, w) in [HalfEven, HalfUp, Truncate].into_iter().zip(want) {
                assert_eq!(float(&f(r, 0), x), w, "{x} {r:?}");
            }
        }
        // Rounding at two digits: what is left is shown only when it is
        // whole.
        assert_eq!(float(&f(HalfEven, 2), 9.996), "10");
        assert_eq!(float(&f(Truncate, 2), 9.996), NI_DECIMAL_POINT);
        assert_eq!(float(&f(HalfEven, 2), 2.0001), "2");
        assert_eq!(float(&f(HalfUp, 2), 2.0051), NI_DECIMAL_POINT);
        assert_eq!(float(&f(Reject, 2), 2.0001), CUT_DIGITS);
        // The double nearest 0.995 is just below it, so 0.99 is left;
        // the one nearest 0.96 rounds to 1.0.
        assert_eq!(float(&f(HalfUp, 2), 0.995), NI_DECIMAL_POINT);
        assert_eq!(float(&f(HalfUp, 1), 0.96), "1");
        assert_eq!(float(&f(HalfEven, 1), 0.96), "1");
        assert_eq!(float(&f(Truncate, 1), 0.96), NI_DECIMAL_POINT);
        // 0.25 is exact: a tie at one digit leaves 0.2 or 0.3.
        assert_eq!(float(&f(HalfEven, 1), 0.25), NI_DECIMAL_POINT);
        // The smallest double, rounded away.
        assert_eq!(float(&f(HalfEven, 3), 5e-324), "0");
        assert_eq!(float(&f(Reject, 3), 5e-324), CUT_DIGITS);
    }
}
