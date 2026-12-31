//! The bit reader and writer, and the checksums they compute.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::{PyBytes, PyString};

use tcsxtce::packet as pk;
use tcsxtce::packet::{BitReader, BitWriter, ReaderState};

use crate::buffer::{buffer_of, Buffer};
use crate::numbers::{int_from_le, low_bits, low_u128, low_u64};
use crate::{bytes_of, packet_error, raise, Kept, OrRaise, F};

/// What `BitReader.save` gives and `restore` takes: the packet's length in
/// bytes, the position, the furthest bit read, whether strings and binary
/// data are least significant bit first, whether unused bits are checked,
/// the bits a read past the end wanted, where the reads since the last
/// move began, the gaps waiting to be checked as flat pairs, the bit after
/// binary data that refuses what is read past it (`NO_SPAN` for none),
/// and whether the reader has moved to a place found from the packet's
/// end.
type Saved = (
    usize,
    usize,
    usize,
    bool,
    bool,
    usize,
    usize,
    Vec<usize>,
    usize,
    bool,
);

/// The order in which a field's groups of 8 bits combine, as generated
/// code gives it: `"be"`, `"le"` or each byte's significance.
pub(crate) enum Order {
    /// The first group is the most significant.
    Big,
    /// The first group is the least significant.
    Little,
    /// Each group's significance, in bytes.
    List(Vec<u8>),
}

impl Order {
    /// Reads an order from Python.
    ///
    /// # Arguments
    ///
    /// * `o` - `"be"`, `"le"` or a sequence of byte significances.
    ///
    /// # Returns
    ///
    /// The order.
    ///
    /// # Errors
    ///
    /// `ValueError` for any other string, `TypeError` for anything else.
    pub(crate) fn from_py(o: &Bound<'_, PyAny>) -> PyResult<Self> {
        if let Ok(s) = o.cast::<PyString>() {
            return match s.to_str()? {
                "be" => Ok(Self::Big),
                "le" => Ok(Self::Little),
                other => Err(PyValueError::new_err(format!(
                    "{other:?} is not a byte order"
                ))),
            };
        }
        Ok(Self::List(o.extract::<Vec<u8>>()?))
    }

    /// Gives the runtime's order.
    ///
    /// # Returns
    ///
    /// The order, borrowing the significances.
    pub(crate) fn get(&self) -> pk::ByteOrder<'_> {
        match self {
            Self::Big => pk::ByteOrder::Big,
            Self::Little => pk::ByteOrder::Little,
            Self::List(v) => pk::ByteOrder::List(v),
        }
    }

    /// Checks that the order has a significance for each group of a
    /// field, as the runtime needs.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits.
    ///
    /// # Errors
    ///
    /// `ValueError` if it has too few.
    fn check(&self, bits: u32) -> PyResult<()> {
        match self {
            Self::List(v) if v.len() < bits.div_ceil(8) as usize => {
                Err(PyValueError::new_err(
                    "a byte order needs the significance of every byte",
                ))
            }
            _ => Ok(()),
        }
    }
}

/// A checksum as generated code gives it: the runtime's, or a Python
/// function of the application's.
pub(crate) enum Sum<'py> {
    /// One of the runtime's algorithms.
    Runtime(pk::Checksum),
    /// A custom algorithm: the application's function, or `None`, and
    /// the algorithm's name, for errors.
    Custom(Bound<'py, PyAny>, Bound<'py, PyAny>),
}

impl<'py> Sum<'py> {
    /// Reads a checksum from the tuple generated code gives.
    ///
    /// # Arguments
    ///
    /// * `spec` - `("crc", width, polynomial, init, final_xor,
    ///            reflect_data, reflect_remainder[, swap_remainder[,
    ///            word, tail]])`, `word` and `tail` naming the
    ///            readings of `--resolve-open data-reflect-word` and
    ///            `data-reflect-tail` for little-endian data,
    ///            `("sum", bits)`,
    ///            `("unix_sum",)`, `("fletcher", bits)`, `("adler32",)`,
    ///            `("luhn",)`, `("verhoeff",)`, `("damm",)`,
    ///            `("sum_ones", bits)`, `("unix_sum_sysv",)`,
    ///            `("fletcher_a_first", bits)`, `("fletcher_le", bits)`,
    ///            `("xor", bits)`,
    ///            `("parity", odd)` or
    ///            `("custom", function, algorithm)`, `algorithm` the
    ///            custom algorithm's name.
    ///
    /// # Returns
    ///
    /// The checksum.
    ///
    /// # Errors
    ///
    /// `ValueError` for a kind there is none of, or a CRC's word or tail
    /// no reading names, and the conversion's error for a malformed
    /// tuple.
    pub(crate) fn from_py(spec: &Bound<'py, PyAny>) -> PyResult<Self> {
        let kind = spec.get_item(0)?;
        let kind = kind.cast::<PyString>()?.to_str()?;
        let arg = |i: usize| spec.get_item(i);
        let bits = || -> PyResult<u32> { arg(1)?.extract() };
        Ok(Self::Runtime(match kind {
            "crc" => pk::Checksum::Crc {
                width: arg(1)?.extract()?,
                poly: arg(2)?.extract()?,
                init: arg(3)?.extract()?,
                final_xor: arg(4)?.extract()?,
                reflect_data: arg(5)?.is_truthy()?,
                reflect_remainder: arg(6)?.is_truthy()?,
                // Left out by code generated before it was added.
                swap_remainder: spec.len()? > 7 && arg(7)?.is_truthy()?,
                // Left out for data whose bytes are taken in order.
                little_endian: if spec.len()? > 9 {
                    Some(little_endian(&arg(8)?, &arg(9)?)?)
                } else {
                    None
                },
            },
            "sum" => pk::Checksum::Sum(bits()?),
            "unix_sum" => pk::Checksum::UnixSum,
            "fletcher" => pk::Checksum::Fletcher(bits()?),
            "adler32" => pk::Checksum::Adler32,
            "luhn" => pk::Checksum::Luhn,
            "verhoeff" => pk::Checksum::Verhoeff,
            "damm" => pk::Checksum::Damm,
            "xor" => pk::Checksum::Xor(bits()?),
            "parity" => pk::Checksum::Parity(arg(1)?.is_truthy()?),
            "sum_ones" => pk::Checksum::SumOnes(bits()?),
            "unix_sum_sysv" => pk::Checksum::UnixSumSysv,
            "fletcher_a_first" => pk::Checksum::FletcherAFirst(bits()?),
            "fletcher_le" => pk::Checksum::FletcherLe(bits()?),
            "custom" => return Ok(Self::Custom(arg(1)?, arg(2)?)),
            other => {
                return Err(PyValueError::new_err(format!(
                    "{other:?} is not a checksum kind"
                )))
            }
        }))
    }

    /// Computes the checksum of bits of data.
    ///
    /// # Arguments
    ///
    /// * `data`  - The data.
    /// * `start` - The first bit covered.
    /// * `end`   - The bit after the last.
    /// * `skip`  - The first bit of a hole in them that is left out, and
    ///             its size in bits, 0 for none (see
    ///             `pk::checksum_skip`).
    /// * `field` - The checksum field's name, for errors.
    ///
    /// # Returns
    ///
    /// The checksum: what a custom function gives, as it gives it.
    ///
    /// # Errors
    ///
    /// `PacketError`: `InvalidValue` for a non-digit under a decimal
    /// algorithm, `NoAlgorithm` for a custom one with no function or with
    /// a hole, `ChecksumFailed`, naming the field and the algorithm, for
    /// a custom function that returns None, saying it can't compute the
    /// checksum, and `Truncated` if the bits run past the data; and what
    /// a custom function raises.
    pub(crate) fn compute(
        &self,
        data: &[u8],
        start: usize,
        end: usize,
        skip: (usize, usize),
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = field.py();
        match self {
            Self::Custom(f, _) if f.is_none() || skip.1 != 0 => {
                Err(raise("NoAlgorithm", field))
            }
            Self::Custom(f, algorithm) => {
                let got = f.call1((PyBytes::new(py, data), start, end))?;
                if got.is_none() {
                    let what = [field.clone(), algorithm.clone()];
                    return Err(packet_error(py, "ChecksumFailed", &what));
                }
                py.get_type::<pyo3::types::PyInt>().call1((got,))
            }
            Self::Runtime(spec) => {
                if end > start && end > 8 * data.len() {
                    return Err(raise("Truncated", field));
                }
                let (at, bits) = skip;
                let v = pk::checksum_skip(spec, data, start, end, at, bits, F)
                    .or_raise(field)?;
                Ok(v.into_pyobject(py)?.into_any())
            }
        }
    }
}

/// Reads big-endian bit fields from a bytes-like object: the runtime's
/// `BitReader`, over a copy of the bytes it is given unless they are
/// `bytes`.
#[pyclass(module = "tcsxtce._native", name = "BitReader")]
pub(crate) struct Reader {
    /// The packet's bytes.
    data: PyBackedBytes,
    /// How many of them the packet has: fewer once a packet length field
    /// ends it.
    len: usize,
    /// Where the reader is.
    st: ReaderState,
}

impl Reader {
    /// Runs the runtime's reader over the packet, keeping where it got to.
    ///
    /// # Arguments
    ///
    /// * `f` - What to do with the reader.
    ///
    /// # Returns
    ///
    /// What `f` gives.
    pub(crate) fn with<T>(&mut self, f: impl FnOnce(&mut BitReader) -> T) -> T {
        let mut r = BitReader::resume(&self.data[..self.len], self.st);
        let out = f(&mut r);
        self.len = r.data().len();
        self.st = r.state();
        out
    }

    /// Makes a reader of bytes.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// The reader, at the first bit.
    pub(crate) fn of(data: PyBackedBytes) -> Self {
        let len = data.len();
        Self {
            data,
            len,
            st: ReaderState::default(),
        }
    }
}

#[pymethods]
impl Reader {
    /// Starts reading at the first bit of a packet.
    ///
    /// # Arguments
    ///
    /// * `data` - The packet, bytes-like.
    ///
    /// # Returns
    ///
    /// The reader.
    ///
    /// # Errors
    ///
    /// `TypeError` if `data` isn't bytes-like.
    #[new]
    fn new(data: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self::of(bytes_of(data)?))
    }

    /// The packet's bytes, all those the reader was given.
    #[getter]
    fn data<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.data)
    }

    /// Gives where the reader is and how it reads, for
    /// [`Reader::restore`] to go back to once a container tried as the
    /// packet is dropped.
    ///
    /// # Returns
    ///
    /// The packet's length in bytes, the position, the furthest bit read,
    /// whether strings and binary data are least significant bit first,
    /// whether unused bits are checked, the bits a read that ran past
    /// the end wanted, where the reads since the last move began, the
    /// gaps waiting to be checked, as pairs of their first bit and the bit
    /// after their last, the bit after binary data that refuses what is
    /// read past it, and whether the reader has moved to a place found
    /// from the packet's end.
    fn save(&self) -> Saved {
        let st = self.st;
        let gaps = st.gaps[..2 * st.ngaps.min(pk::MAX_GAPS)].to_vec();
        (
            self.len,
            st.pos,
            st.end,
            st.lsb,
            st.check_unused,
            st.wanted,
            st.mark,
            gaps,
            st.open_span,
            st.from_end,
        )
    }

    /// Goes back to where [`Reader::save`] said the reader was.
    ///
    /// # Arguments
    ///
    /// * `saved` - What it gave.
    ///
    /// # Errors
    ///
    /// `ValueError` if the length is more than the packet's bytes, or the
    /// gaps aren't pairs of at most `MAX_GAPS`.
    fn restore(&mut self, saved: Saved) -> PyResult<()> {
        let (
            len,
            pos,
            end,
            lsb,
            check_unused,
            wanted,
            mark,
            kept,
            open_span,
            from_end,
        ) = saved;
        if kept.len() % 2 != 0 || kept.len() > 2 * pk::MAX_GAPS {
            return Err(PyValueError::new_err(format!(
                "BitReader.restore: {} gap bounds, where pairs of at most {} \
                 are kept: give what save() gave",
                kept.len(),
                pk::MAX_GAPS
            )));
        }
        let mut gaps = [0; 2 * pk::MAX_GAPS];
        gaps[..kept.len()].copy_from_slice(&kept);
        if len > self.data.len() {
            return Err(PyValueError::new_err(format!(
                "BitReader.restore: a length of {len} bytes, which is more \
                 than the packet's {}: give what save() gave",
                self.data.len()
            )));
        }
        self.len = len;
        self.st = ReaderState {
            pos,
            end,
            lsb,
            check_unused,
            wanted,
            mark,
            gaps,
            ngaps: kept.len() / 2,
            open_span,
            from_end,
        };
        Ok(())
    }

    /// The position, in bits from the packet's start.
    #[getter]
    fn get_pos(&self) -> usize {
        self.st.pos
    }

    /// Moves to a position.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position, in bits from the packet's start.
    #[setter]
    fn set_pos(&mut self, pos: usize) {
        self.st.pos = pos;
        // A move, not a read: what follows is read from here.
        self.st.mark = pos;
    }

    /// The furthest bit read.
    #[getter]
    fn end(&self) -> usize {
        self.st.end
    }

    /// The packet's size in bits.
    #[getter]
    fn nbits(&self) -> usize {
        8 * self.len
    }

    /// Whether strings and binary data are least significant bit first.
    #[getter]
    fn lsb(&self) -> bool {
        self.st.lsb
    }

    /// Whether bits no entry occupies must be zero.
    #[getter]
    fn check_unused(&self) -> bool {
        self.st.check_unused
    }

    /// Checks the bits that no entry occupies, for `--resolve-open
    /// unused-bits:must-be-zero`.
    ///
    /// # Arguments
    ///
    /// * `check` - Whether to check them.
    fn set_check_unused(&mut self, check: bool) {
        self.with(|r| r.set_check_unused(check));
    }

    /// Gives the bytes read so far, after checking, when asked to, that
    /// the bits after the last entry in its byte are zero.
    ///
    /// # Arguments
    ///
    /// * `field` - The packet's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `PacketError` `Unused` if one of those bits is not zero.
    fn used_checked(&mut self, field: &Bound<'_, PyAny>) -> PyResult<usize> {
        self.with(|r| r.used_checked(F)).or_raise(field)
    }

    /// The bytes of the packet read so far, as `used_checked` gives them,
    /// for a packet whose last byte, where it isn't whole, holds a value
    /// read by `le_yamcs`, which fills each byte from its least
    /// significant bit: the bits after the last entry in that byte are then
    /// its most significant ones, and they are the ones checked, when asked
    /// to, are zero.
    ///
    /// # Arguments
    ///
    /// * `field` - The packet's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `PacketError` `Unused` if one of those bits is not zero.
    fn used_checked_fill(
        &mut self,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<usize> {
        self.with(|r| r.used_checked_fill(F)).or_raise(field)
    }

    /// Reads the bytes of strings and binary data, and their size tags,
    /// least significant bit first when `lsb`.
    ///
    /// # Arguments
    ///
    /// * `lsb` - Whether to.
    fn set_lsb(&mut self, lsb: bool) {
        self.st.lsb = lsb;
    }

    /// Reads a string's size tag, in its bit order.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The tag's size in bits.
    /// * `field` - The string's name, for errors.
    ///
    /// # Returns
    ///
    /// The tag.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn tag(&mut self, bits: u32, field: &Bound<'_, PyAny>) -> PyResult<u64> {
        self.with(|r| r.tag(bits, F)).or_raise(field)
    }

    /// Gives the position, in bits from the packet's start.
    ///
    /// # Returns
    ///
    /// The position.
    fn position(&self) -> usize {
        self.st.pos
    }

    /// Gives the bytes of the packet read so far, up to the furthest bit
    /// read.
    ///
    /// # Returns
    ///
    /// The bytes.
    fn used(&self) -> usize {
        self.st.end.div_ceil(8)
    }

    /// Moves to a number of bits from a position.
    ///
    /// # Arguments
    ///
    /// * `start`  - The bit the offset counts from.
    /// * `offset` - The offset in bits.
    /// * `field`  - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the packet's start,
    /// and `Unused` if bits skipped over aren't zero when asked.
    fn seek(
        &mut self,
        start: usize,
        offset: i64,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(|r| r.seek(start, offset, F)).or_raise(field)
    }

    /// Moves to a number of bits from a position, not backwards.
    ///
    /// # Arguments
    ///
    /// * `start`  - The bit the offset counts from.
    /// * `offset` - The offset in bits.
    /// * `field`  - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the packet's start
    /// or the current position.
    fn seek_ahead(
        &mut self,
        start: usize,
        offset: i64,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(|r| r.seek_ahead(start, offset, F))
            .or_raise(field)
    }

    /// Moves a number of bits from the current position.
    ///
    /// # Arguments
    ///
    /// * `offset` - The bits to move, negative to move back.
    /// * `field`  - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the packet's start.
    fn skip(&mut self, offset: i64, field: &Bound<'_, PyAny>) -> PyResult<()> {
        self.with(|r| r.skip(offset, F)).or_raise(field)
    }

    /// Moves to a number of bits before the end of the packet.
    ///
    /// # Arguments
    ///
    /// * `back`  - How many bits before the end.
    /// * `field` - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the current
    /// position.
    fn seek_end(
        &mut self,
        back: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(|r| r.seek_end(back, F)).or_raise(field)
    }

    /// Moves to a position before the end of the packet, which may be
    /// before the current position, so that bits already read are read
    /// again.
    ///
    /// # Arguments
    ///
    /// * `back`  - How many bits before the end.
    /// * `field` - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the packet's start.
    fn seek_end_back(
        &mut self,
        back: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(|r| r.seek_end_back(back, F)).or_raise(field)
    }

    /// Reads an unsigned big-endian field.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn be<'py>(
        &mut self,
        bits: u32,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = field.py();
        if bits <= 64 {
            let v = self.with(|r| r.be(bits, F)).or_raise(field)?;
            return Ok(v.into_pyobject(py)?.into_any());
        }
        self.wide(bits, false, &Order::Big, field)
    }

    /// Reads an unsigned field, little endian when `le` (whole bytes only).
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits.
    /// * `le`    - Whether it is little endian.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn be_or_le<'py>(
        &mut self,
        bits: u32,
        le: bool,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = field.py();
        if bits <= 64 {
            let v = self.with(|r| r.be_or_le(bits, le, F)).or_raise(field)?;
            return Ok(v.into_pyobject(py)?.into_any());
        }
        let order = if le { Order::Little } else { Order::Big };
        self.wide(bits, false, &order, field)
    }

    /// Reads an unsigned little-endian field of whole bytes.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, a multiple of 8.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn le<'py>(
        &mut self,
        bits: u32,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.be_or_le(bits, true, field)
    }

    /// Reads a little-endian field as Yamcs lays one out, for
    /// `--match-implementation partial-byte-order:yamcs` and `--resolve-open
    /// partial-byte-order:lsb-first-fill`.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 64.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first, and
    /// `ValueError` for more than 64 bits.
    fn le_yamcs(
        &mut self,
        bits: u32,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<u64> {
        check_64(bits)?;
        self.with(|r| r.le_yamcs(bits, F)).or_raise(field)
    }

    /// Reads a little-endian field as space_packet_parser reads one, for
    /// `--resolve-open partial-byte-order:padded-bytes-reversed`.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 128.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first, and `BadSize`
    /// for more than 128 bits.
    fn le_spp(
        &mut self,
        bits: u32,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<u128> {
        self.with(|r| r.le_spp_wide(bits, F)).or_raise(field)
    }

    /// Reads an unsigned field in any bit and byte order.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - `"be"`, `"le"` or a tuple of byte significances.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn ordered<'py>(
        &mut self,
        bits: u32,
        lsb: bool,
        order: &Bound<'py, PyAny>,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = field.py();
        let order = Order::from_py(order)?;
        order.check(bits)?;
        if bits <= 128 {
            let v = self
                .with(|r| r.ordered(bits, lsb, order.get(), F))
                .or_raise(field)?;
            return Ok(v.into_pyobject(py)?.into_any());
        }
        self.wide(bits, lsb, &order, field)
    }

    /// Gives the end of the packet in bits: the end of the last byte read.
    ///
    /// # Returns
    ///
    /// The end.
    fn packet_end(&self) -> usize {
        self.st.end.div_ceil(8) * 8
    }

    /// Computes a checksum of bits of the packet.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum, as `checksum` takes it.
    /// * `start` - The first bit covered.
    /// * `end`   - The bit after the last.
    /// * `field` - The checksum field's name, for errors.
    /// * `skip`  - Keyword only: the first bit and the size of bits among
    ///             them that are left out, such as the field's own under
    ///             `--resolve-open check-span:exclude-field`; none if
    ///             omitted.
    ///
    /// # Returns
    ///
    /// The checksum.
    ///
    /// # Errors
    ///
    /// As `checksum`.
    #[pyo3(signature = (spec, start, end, field, *, skip = (0, 0)))]
    fn checksum<'py>(
        &self,
        spec: &Bound<'py, PyAny>,
        start: usize,
        end: usize,
        field: &Bound<'py, PyAny>,
        skip: (usize, usize),
    ) -> PyResult<Bound<'py, PyAny>> {
        let data = &self.data[..self.len];
        Sum::from_py(spec)?.compute(data, start, end, skip, field)
    }

    /// Skips padding, which must be in the packet.
    ///
    /// # Arguments
    ///
    /// * `bits`  - How many bits to skip.
    /// * `field` - The entry the padding belongs to, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first, and `Unused`
    /// if the padding isn't zero when asked.
    fn pad(&mut self, bits: usize, field: &Bound<'_, PyAny>) -> PyResult<()> {
        self.with(|r| r.pad(bits, F)).or_raise(field)
    }

    /// Lays out binary data whose size another value gives in bits, just
    /// read with `binary`, as `--resolve-open binary-span` says
    /// (incomplete 6) where that size isn't whole bytes.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The data's size in bits.
    /// * `mode`  - How it is laid out: `SPAN_EXACT`, `SPAN_WHOLE`,
    ///             `SPAN_REJECT` or `SPAN_REJECT_NOW`.
    /// * `field` - The data's field, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BinarySpan` where `binary-span:reject` refuses the
    /// packet, `BadSize` for data least significant bit first of more
    /// than a byte that isn't whole bytes, and as `pad`'s.
    fn binary_span(
        &mut self,
        bits: usize,
        mode: u8,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(|r| r.binary_span(bits, mode, F)).or_raise(field)
    }

    /// Skips padding up to a position, as a container whose size varies
    /// ends.
    ///
    /// # Arguments
    ///
    /// * `end`   - The position, in bits from the packet's start.
    /// * `field` - The container, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadSize` if the reader is already past `end`, and as
    /// `pad` says.
    fn pad_to(&mut self, end: usize, field: &Bound<'_, PyAny>) -> PyResult<()> {
        self.with(|r| r.pad_to(end, F)).or_raise(field)
    }

    /// Reads data that a transform decodes.
    ///
    /// # Arguments
    ///
    /// * `f`     - The decoding transform: takes bytes, gives the bytes it
    ///             took and the bytes it makes, or None if they are
    ///             invalid; None if the document gives only the encoding
    ///             one.
    /// * `raw`   - How many bytes it must take, or None for any number.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes it makes.
    ///
    /// # Errors
    ///
    /// `PacketError` `OneWay` with no transform, `InvalidValue` if
    /// it gives None, `TooLong` if it makes more than `cap` bytes,
    /// `BadPosition` off a byte boundary, `Truncated` past the packet's
    /// end, and `BadSize` unless it takes 0 to all of the bytes, `raw`
    /// when that is given; and what `f` raises.
    fn binary_from<'py>(
        &mut self,
        f: &Bound<'py, PyAny>,
        raw: Option<usize>,
        cap: usize,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = field.py();
        let mut kept = Kept::default();
        let mut made = None;
        let call = (!f.is_none()).then_some({
            |d: &[u8]| -> Option<(usize, usize)> {
                let got = kept.keep(
                    f.call1((PyBytes::new(py, d),))
                        .and_then(|g| took_and_made(&g)),
                )??;
                let n = got.1.len().unwrap_or(usize::MAX);
                made = Some(got.1);
                Some((got.0, n))
            }
        });
        let got = self.with(|r| r.binary_from_with(call, raw, cap, F));
        kept.raise()?;
        got.or_raise(field)?;
        let out = made.ok_or_else(|| PyTypeError::new_err("no bytes"))?;
        Ok(PyBytes::new(py, &bytes_of(&out)?).into_any())
    }

    /// Reads a time that a transform decodes, as `binary_from` reads
    /// bytes.
    ///
    /// # Arguments
    ///
    /// * `f`     - The decoding transform: takes bytes, gives the bytes it
    ///             took and the time, or None if they are invalid; None
    ///             if the document gives only the encoding one.
    /// * `raw`   - How many bytes it must take, or None for any number.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The time, in seconds.
    ///
    /// # Errors
    ///
    /// As `binary_from`.
    fn time_from(
        &mut self,
        f: &Bound<'_, PyAny>,
        raw: Option<usize>,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<f64> {
        let py = field.py();
        let mut kept = Kept::default();
        let call = (!f.is_none()).then_some({
            |d: &[u8]| -> Option<(usize, f64)> {
                let got =
                    kept.keep(f.call1((PyBytes::new(py, d),)).and_then(
                        |g| -> PyResult<Option<(usize, f64)>> {
                            if g.is_none() {
                                return Ok(None);
                            }
                            let (k, t) =
                                g.extract::<(Bound<'_, PyAny>, f64)>()?;
                            Ok(Some((taken(&k), t)))
                        },
                    ))?;
                got
            }
        });
        let got = self.with(|r| r.time_from_with(call, raw, F));
        kept.raise()?;
        got.or_raise(field)
    }

    /// Counts the bytes from the current position to the end of the
    /// packet, for binary data that takes the rest of it (the Yamcs
    /// reading of a SizeInBits of -1, `negative-size:rest-of-packet`).
    ///
    /// # Arguments
    ///
    /// * `max_`  - The most bytes the field holds.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's size in bytes.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadSize` unless the bits left are whole bytes, at
    /// most `max_` of them.
    fn rest_bytes(
        &mut self,
        max_: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<usize> {
        self.with(|r| r.rest_bytes(max_, F)).or_raise(field)
    }

    /// Reads whole bytes, in the reader's bit order, off a byte boundary
    /// or on one.
    ///
    /// # Arguments
    ///
    /// * `n`     - How many bytes.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn bytes<'py>(
        &mut self,
        n: usize,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let b = self.with(|r| r.bytes(n, F)).or_raise(field)?;
        Ok(PyBytes::new(field.py(), &b))
    }

    /// Reads a binary value of any number of bits, in the reader's bit
    /// order, right-aligned: its first byte has zeros above the bits that
    /// don't make a whole byte.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The value's size in bits.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The value, in `(bits + 7) // 8` bytes.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn binary<'py>(
        &mut self,
        bits: usize,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let b = self.with(|r| r.binary(bits, F)).or_raise(field)?;
        Ok(PyBytes::new(field.py(), &b))
    }
}

impl Reader {
    /// Reads an unsigned field of more bits than a Rust integer holds.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - The order in which the groups combine.
    /// * `field` - The field's name, for errors.
    ///
    /// # Returns
    ///
    /// The field's value.
    ///
    /// # Errors
    ///
    /// `PacketError` `Truncated` if the packet ends first.
    fn wide<'py>(
        &mut self,
        bits: u32,
        lsb: bool,
        order: &Order,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut out = vec![0u8; bits.div_ceil(8) as usize];
        self.with(|r| r.wide_into(bits, lsb, order.get(), &mut out, F))
            .or_raise(field)?;
        int_from_le(field.py(), &out, false)
    }
}

/// Checks that a field the runtime reads only up to 64 bits of is no
/// more.
///
/// # Arguments
///
/// * `bits` - The field's size in bits.
///
/// # Errors
///
/// `ValueError` if it is more than 64.
fn check_64(bits: u32) -> PyResult<()> {
    if bits > 64 {
        return Err(PyValueError::new_err(format!(
            "a field of {bits} bits; this layout has 1 to 64"
        )));
    }
    Ok(())
}

/// Reads how a CRC takes little-endian data from the names generated
/// code gives (`--resolve-open data-reflect:little-endian`).
///
/// # Arguments
///
/// * `word` - The reading of `data-reflect-word`, such as `"crc-width"`.
/// * `tail` - The reading of `data-reflect-tail`, such as `"pad-front"`.
///
/// # Returns
///
/// How the CRC takes its data.
///
/// # Errors
///
/// `ValueError` if either names no reading, and the conversion's error
/// if either isn't a string.
fn little_endian(
    word: &Bound<'_, PyAny>,
    tail: &Bound<'_, PyAny>,
) -> PyResult<pk::LittleEndian> {
    let word: String = word.extract()?;
    let tail: String = tail.extract()?;
    let bad = |what: &str, name: &str| {
        PyValueError::new_err(format!(
            "{name:?} is not a reading of --resolve-open {what}"
        ))
    };
    Ok(pk::LittleEndian {
        word: pk::DataWord::from_name(&word)
            .ok_or_else(|| bad("data-reflect-word", &word))?,
        tail: pk::DataTail::from_name(&tail)
            .ok_or_else(|| bad("data-reflect-tail", &tail))?,
    })
}

/// Gives how many bytes a transform says it took, as the runtime checks
/// it: a number past any it could have taken when it isn't a
/// non-negative integer, which the runtime refuses.
///
/// # Arguments
///
/// * `k` - What the transform gave.
///
/// # Returns
///
/// The bytes.
fn taken(k: &Bound<'_, PyAny>) -> usize {
    k.extract::<usize>().unwrap_or(usize::MAX)
}

/// Reads what a decoding transform gave: None, or the bytes it took and
/// the bytes it made.
///
/// # Arguments
///
/// * `g` - What it gave.
///
/// # Returns
///
/// None, or the bytes taken and the bytes made.
///
/// # Errors
///
/// `TypeError` if it isn't a pair.
fn took_and_made<'py>(
    g: &Bound<'py, PyAny>,
) -> PyResult<Option<(usize, Bound<'py, PyAny>)>> {
    if g.is_none() {
        return Ok(None);
    }
    let (k, out) = g.extract::<(Bound<'py, PyAny>, Bound<'py, PyAny>)>()?;
    Ok(Some((taken(&k), out)))
}

/// Writes big-endian bit fields into a buffer: the runtime's `BitWriter`.
///
/// The buffer is cleared when the writer is made and grows, zero filled,
/// to cover the furthest bit written.
#[pyclass(module = "tcsxtce._native", name = "BitWriter")]
pub(crate) struct Writer {
    /// The buffer the packet goes into.
    buf: Py<Buffer>,
    /// The object the writer was given: the buffer, or a
    /// `ManagedBuffer` holding it.
    owner: Py<PyAny>,
    /// The position, in bits from the packet's start.
    pos: usize,
    /// Whether strings and binary data are least significant bit first.
    lsb: bool,
    /// The bit after binary data that refuses what is written past it, as
    /// the runtime's writer keeps it.
    open_span: usize,
    /// Whether the writer has moved to a place found from the packet's
    /// end.
    from_end: bool,
}

impl Writer {
    /// Runs the runtime's writer over the buffer, keeping where it got
    /// to.
    ///
    /// # Arguments
    ///
    /// * `py` - The Python interpreter.
    /// * `f`  - What to do with the writer.
    ///
    /// # Returns
    ///
    /// What `f` gives.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere at the time.
    pub(crate) fn with<T>(
        &mut self,
        py: Python<'_>,
        f: impl FnOnce(&mut BitWriter) -> T,
    ) -> PyResult<T> {
        let buf = self.buf.bind(py);
        let mut b = buf.try_borrow_mut()?;
        let mut w = BitWriter::resume(&mut b.b, self.pos, self.lsb);
        (w.open_span, w.from_end) = (self.open_span, self.from_end);
        let out = f(&mut w);
        self.pos = w.position();
        (self.open_span, self.from_end) = (w.open_span, w.from_end);
        Ok(out)
    }

    /// Runs a write that names no field over the buffer, as `with` does,
    /// raising the `PacketError` it gives, which names the packet.
    ///
    /// # Arguments
    ///
    /// * `py` - The Python interpreter.
    /// * `f`  - The write.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere at the time, and
    /// `PacketError` if the write fails.
    pub(crate) fn put(
        &mut self,
        py: Python<'_>,
        f: impl FnOnce(&mut BitWriter) -> pk::Result<()>,
    ) -> PyResult<()> {
        self.with(py, f)?
            .or_raise(&PyString::new(py, tcsxtce::writer::PACKET).into_any())
    }

    /// Makes a writer of a buffer, clearing it.
    ///
    /// # Arguments
    ///
    /// * `owner` - The buffer, or a `ManagedBuffer` holding it.
    ///
    /// # Returns
    ///
    /// The writer, at the first bit.
    ///
    /// # Errors
    ///
    /// `TypeError` if `owner` is neither.
    pub(crate) fn of(owner: &Bound<'_, PyAny>) -> PyResult<Self> {
        let buf = buffer_of(owner)?;
        buf.bind(owner.py()).try_borrow_mut()?.b.clear();
        Ok(Self {
            buf,
            owner: owner.clone().unbind(),
            pos: 0,
            lsb: false,
            open_span: pk::NO_SPAN,
            from_end: false,
        })
    }
}

#[pymethods]
impl Writer {
    /// Starts writing at the first bit of a buffer, which is cleared.
    ///
    /// # Arguments
    ///
    /// * `buf` - The buffer the packet goes into: a `ManagedBuffer`.
    ///
    /// # Returns
    ///
    /// The writer.
    ///
    /// # Errors
    ///
    /// `TypeError` if `buf` isn't a buffer.
    #[new]
    fn new(buf: &Bound<'_, PyAny>) -> PyResult<Self> {
        Self::of(buf)
    }

    /// The buffer the writer was given.
    #[getter]
    fn buf(&self, py: Python<'_>) -> Py<PyAny> {
        self.owner.clone_ref(py)
    }

    /// The position, in bits from the packet's start.
    #[getter]
    fn get_pos(&self) -> usize {
        self.pos
    }

    /// Moves to a position.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position, in bits from the packet's start.
    #[setter]
    fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
    }

    /// Whether strings and binary data are least significant bit first.
    #[getter]
    fn lsb(&self) -> bool {
        self.lsb
    }

    /// Writes the bytes of strings and binary data, and their size tags,
    /// least significant bit first when `lsb`.
    ///
    /// # Arguments
    ///
    /// * `lsb` - Whether to.
    fn set_lsb(&mut self, lsb: bool) {
        self.lsb = lsb;
    }

    /// Writes a string's size tag, in its bit order.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `bits` - The tag's size in bits.
    /// * `v`    - Its value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere.
    fn tag(
        &mut self,
        py: Python<'_>,
        bits: u32,
        v: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let v = low_u64(v, bits.min(64))?;
        self.put(py, |w| w.tag(bits, v))
    }

    /// Gives the position, in bits from the packet's start.
    ///
    /// # Returns
    ///
    /// The position.
    fn position(&self) -> usize {
        self.pos
    }

    /// Moves to a number of bits from a position.
    ///
    /// # Arguments
    ///
    /// * `start`  - The bit the offset counts from.
    /// * `offset` - The offset in bits.
    /// * `field`  - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the packet's start.
    fn seek(
        &mut self,
        start: usize,
        offset: i64,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(field.py(), |w| w.seek(start, offset, F))?
            .or_raise(field)
    }

    /// Moves to a number of bits from a position, not backwards.
    ///
    /// # Arguments
    ///
    /// * `start`  - The bit the offset counts from.
    /// * `offset` - The offset in bits.
    /// * `field`  - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the packet's start
    /// or the current position.
    fn seek_ahead(
        &mut self,
        start: usize,
        offset: i64,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(field.py(), |w| w.seek_ahead(start, offset, F))?
            .or_raise(field)
    }

    /// Moves a number of bits from the current position.
    ///
    /// # Arguments
    ///
    /// * `offset` - The bits to move, negative to move back.
    /// * `field`  - The entry placed there, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` if that is before the packet's start.
    fn skip(&mut self, offset: i64, field: &Bound<'_, PyAny>) -> PyResult<()> {
        self.with(field.py(), |w| w.skip(offset, F))?
            .or_raise(field)
    }

    /// Moves forward the fewest bits that put the end of the packet,
    /// `back` bits on, on a byte boundary.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `back` - The bits after the position the packet has.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere.
    fn seek_tail(&mut self, py: Python<'_>, back: usize) -> PyResult<()> {
        self.with(py, |w| w.seek_tail(back))
    }

    /// Writes an unsigned big-endian field, growing the buffer to hold it.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits.
    /// * `v`    - Its value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `TypeError` if `v` isn't an integer.
    fn be(&mut self, bits: u32, v: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = v.py();
        if bits <= 64 {
            let v = low_u64(v, bits)?;
            return self.put(py, |w| w.be(bits, v));
        }
        let b = low_bits(v, bits)?;
        self.put(py, |w| w.wide(bits, false, pk::ByteOrder::Big, &b))
    }

    /// Writes an unsigned field, little endian when `le` (whole bytes
    /// only).
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits.
    /// * `le`   - Whether it is little endian.
    /// * `v`    - Its value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `TypeError` if `v` isn't an integer.
    fn be_or_le(
        &mut self,
        bits: u32,
        le: bool,
        v: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let py = v.py();
        if bits <= 64 {
            let v = low_u64(v, bits)?;
            return self.put(py, |w| w.be_or_le(bits, le, v));
        }
        let b = low_bits(v, bits)?;
        let order = if le {
            pk::ByteOrder::Little
        } else {
            pk::ByteOrder::Big
        };
        self.put(py, |w| w.wide(bits, false, order, &b))
    }

    /// Writes an unsigned little-endian field of whole bytes.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits, a multiple of 8.
    /// * `v`    - Its value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `TypeError` if `v` isn't an integer.
    fn le(&mut self, bits: u32, v: &Bound<'_, PyAny>) -> PyResult<()> {
        self.be_or_le(bits, true, v)
    }

    /// Writes a little-endian field as Yamcs lays one out.
    ///
    /// # Arguments
    ///
    /// * `bits` - The field's size in bits, 1 to 64.
    /// * `v`    - Its value; only its low `bits` bits are written.
    ///
    /// # Errors
    ///
    /// `ValueError` for more than 64 bits.
    fn le_yamcs(&mut self, bits: u32, v: &Bound<'_, PyAny>) -> PyResult<()> {
        check_64(bits)?;
        let py = v.py();
        let v = low_u64(v, bits)?;
        self.put(py, |w| w.le_yamcs(bits, v))
    }

    /// Writes a little-endian field as space_packet_parser would read it.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits, 1 to 128.
    /// * `v`     - The value.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `OutOfRange` if no `bits` bits read as `v`, and
    /// `BadSize` for more than 128 bits.
    fn le_spp(
        &mut self,
        bits: u32,
        v: &Bound<'_, PyAny>,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let Ok(v) = v.extract::<u128>() else {
            return Err(raise("OutOfRange", field));
        };
        self.with(field.py(), |w| w.le_spp_wide(bits, v, F))?
            .or_raise(field)
    }

    /// Writes the low `bits` bits of a value in any bit and byte order.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The field's size in bits.
    /// * `lsb`   - Whether each group's first bit is its least
    ///             significant.
    /// * `order` - `"be"`, `"le"` or a tuple of byte significances.
    /// * `v`     - The value.
    ///
    /// # Errors
    ///
    /// `TypeError` if `v` isn't an integer.
    fn ordered(
        &mut self,
        bits: u32,
        lsb: bool,
        order: &Bound<'_, PyAny>,
        v: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let py = v.py();
        let order = Order::from_py(order)?;
        order.check(bits)?;
        if bits <= 128 {
            let v = low_u128(v, bits)?;
            return self.put(py, |w| w.ordered(bits, lsb, order.get(), v));
        }
        let b = low_bits(v, bits)?;
        self.put(py, |w| w.wide(bits, lsb, order.get(), &b))
    }

    /// Replaces the bytes written from a bit with what a transform makes
    /// of them.
    ///
    /// # Arguments
    ///
    /// * `start` - Where the bytes start, on a byte boundary.
    /// * `f`     - The encoding transform: takes bytes, gives bytes or
    ///             None if it can't encode them; None if the document
    ///             gives only the decoding one.
    /// * `raw`   - How many bytes it must make, or None for any number.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `OneWay` with no transform, `InvalidValue` if
    /// it gives None, `TooLong` if it makes more than `cap` bytes, and
    /// `BadSize` if not `raw`; and what `f` raises.
    fn transform(
        &mut self,
        start: usize,
        f: &Bound<'_, PyAny>,
        raw: Option<usize>,
        cap: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let mut kept = Kept::default();
        let got = self.with(field.py(), |w| {
            w.transform_with(start, encoder(f, &mut kept), raw, cap, F)
        })?;
        kept.raise()?;
        got.or_raise(field)
    }

    /// Writes what a transform makes of bytes, on a byte boundary.
    ///
    /// # Arguments
    ///
    /// * `f`     - The encoding transform, as `transform` takes it.
    /// * `data`  - The bytes to transform.
    /// * `raw`   - How many bytes it must make, or None for any number.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadPosition` off a byte boundary, or as `transform`
    /// raises.
    fn binary_to(
        &mut self,
        f: &Bound<'_, PyAny>,
        data: &Bound<'_, PyAny>,
        raw: Option<usize>,
        cap: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let data = bytes_of(data)?;
        let mut kept = Kept::default();
        let got = self.with(field.py(), |w| {
            w.binary_to_with(encoder(f, &mut kept), &data, raw, cap, F)
        })?;
        kept.raise()?;
        got.or_raise(field)
    }

    /// Writes what a transform makes of a time, on a byte boundary.
    ///
    /// # Arguments
    ///
    /// * `f`     - The encoding transform: takes seconds, gives bytes or
    ///             None if it can't encode them; None if the document
    ///             gives only the decoding one.
    /// * `t`     - The time, in seconds.
    /// * `raw`   - How many bytes it must make, or None for any number.
    /// * `cap`   - The most bytes it may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// As `transform`, and `BadPosition` off a byte boundary.
    fn time_to(
        &mut self,
        f: &Bound<'_, PyAny>,
        t: f64,
        raw: Option<usize>,
        cap: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let py = field.py();
        let mut kept = Kept::default();
        let call = (!f.is_none()).then_some({
            |s: f64, out: &mut [u8]| -> Option<usize> {
                let got = kept.keep(f.call1((s,)))?;
                put_made(&got, out, &mut kept)
            }
        });
        let got = self.with(py, |w| w.time_to_with(call, t, raw, cap, F))?;
        kept.raise()?;
        got.or_raise(field)
    }

    /// Writes zero bits up to a position, as a container whose size varies
    /// ends.
    ///
    /// # Arguments
    ///
    /// * `end`   - The position, in bits from the packet's start.
    /// * `field` - The container, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` `BadSize` if the writer is already past `end`, or
    /// `NoSpace`.
    fn zeros_to(
        &mut self,
        end: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(field.py(), |w| w.zeros_to(end, F))?
            .or_raise(field)
    }

    /// Writes zero bits.
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `bits` - How many.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere.
    fn zeros(&mut self, py: Python<'_>, bits: usize) -> PyResult<()> {
        self.put(py, |w| w.zeros(bits))
    }

    /// Lays out binary data whose size another value gives in bits, just
    /// written with `binary`, as `--resolve-open binary-span` says
    /// (incomplete 6) where that size isn't whole bytes, as the reader's
    /// `binary_span` reads it: under `SPAN_WHOLE` the rest of its last
    /// byte is written as zeros.
    ///
    /// # Arguments
    ///
    /// * `bits`  - The data's size in bits.
    /// * `mode`  - How it is laid out: `SPAN_EXACT`, `SPAN_WHOLE`,
    ///             `SPAN_REJECT` or `SPAN_REJECT_NOW`.
    /// * `field` - The data's field, for errors.
    ///
    /// # Errors
    ///
    /// `PacketError` as the reader's `binary_span` gives it, or
    /// `NoSpace`.
    fn binary_span(
        &mut self,
        bits: usize,
        mode: u8,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        self.with(field.py(), |w| w.binary_span(bits, mode, F))?
            .or_raise(field)
    }

    /// Gives the end of the packet written so far, in bits.
    ///
    /// # Returns
    ///
    /// The end.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere.
    fn packet_end(&mut self, py: Python<'_>) -> PyResult<usize> {
        self.with(py, |w| w.packet_end())
    }

    /// Fills in a checksum field.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum, as `checksum` takes it.
    /// * `start` - The first bit it covers.
    /// * `end`   - The bit after the last it covers.
    /// * `at`    - The field's position in bits.
    /// * `bits`  - Its size in bits; the checksum's low `bits` bits go in
    ///             it.
    /// * `le`    - Whether it is little endian.
    /// * `field` - Its name, for errors.
    /// * `skip`  - Keyword only: the first bit and the size of bits among
    ///             those covered that are left out, such as the field's
    ///             own under `--resolve-open check-span:exclude-field`;
    ///             none if omitted.
    ///
    /// # Errors
    ///
    /// As `checksum`.
    #[allow(clippy::too_many_arguments)] // Python's keyword arguments
    #[pyo3(signature = (spec, start, end, at, bits, le, field, *,
                        skip = (0, 0)))]
    fn patch_checksum(
        &mut self,
        spec: &Bound<'_, PyAny>,
        start: usize,
        end: usize,
        at: usize,
        bits: u32,
        le: bool,
        field: &Bound<'_, PyAny>,
        skip: (usize, usize),
    ) -> PyResult<()> {
        let v = self.checksum_of(spec, start, end, skip, field)?;
        let v = low_u64(&v, bits.min(64))?;
        self.with(field.py(), |w| w.patch(at, bits, le, v))?
            .or_raise(field)
    }

    /// Fills in one segment of a checksum field split into segments with
    /// its bits of the field's encoding: the low `total` bits of the
    /// checksum of the bits from `start` to `end`, in the field's byte
    /// order. The position is kept.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum, as `checksum` takes it.
    /// * `start` - The first bit it covers.
    /// * `end`   - The bit after the last it covers.
    /// * `at`    - The segment's position in bits.
    /// * `bits`  - The segment's size in bits.
    /// * `shift` - How far above the end of the field's encoding its bits
    ///             lie.
    /// * `total` - The field's size in bits, 1 to 64.
    /// * `le`    - Whether the field is little endian.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// As `checksum`.
    #[allow(clippy::too_many_arguments)] // Python's keyword arguments
    fn patch_checksum_part(
        &mut self,
        spec: &Bound<'_, PyAny>,
        start: usize,
        end: usize,
        at: usize,
        bits: u32,
        shift: u32,
        total: u32,
        le: bool,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let v = self.checksum_of(spec, start, end, (0, 0), field)?;
        let v = low_u64(&v, total.min(64))?;
        self.with(field.py(), |w| w.patch_part(at, bits, shift, total, le, v))?
            .or_raise(field)
    }

    /// Reads back a field of at most 64 bits already written, such as a
    /// checksum field `patch_checksum` has filled in, for criteria that
    /// read it (`--resolve-open check-criteria:computed`).
    ///
    /// # Arguments
    ///
    /// * `py`   - The Python interpreter.
    /// * `at`   - The field's position in bits.
    /// * `bits` - Its size in bits, 1 to 64.
    /// * `le`   - Whether it is little endian, in whole bytes.
    ///
    /// # Returns
    ///
    /// Its value; bits past what is written read as zero.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere.
    fn read_back(
        &mut self,
        py: Python<'_>,
        at: usize,
        bits: u32,
        le: bool,
    ) -> PyResult<u64> {
        self.with(py, |w| w.read_back(at, bits, le))
    }

    /// Copies the bytes written from a bit, on a byte boundary, to the
    /// position.
    ///
    /// # Arguments
    ///
    /// * `py`    - The Python interpreter.
    /// * `start` - Where they start.
    ///
    /// # Returns
    ///
    /// The bytes.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere.
    fn copy_out<'py>(
        &mut self,
        py: Python<'py>,
        start: usize,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let out = self.with(py, |w| {
            let mut out = vec![0u8; w.packet_end() / 8];
            let n = w.copy_out(start, &mut out, F).unwrap_or(0);
            out.truncate(n);
            out
        })?;
        Ok(PyBytes::new(py, &out))
    }

    /// Starts laying a container over the containers laid from a bit so
    /// far, under `--resolve-open dynamic-match:overlay`: saves their bits,
    /// makes them zeros, and moves to where they start.
    ///
    /// # Arguments
    ///
    /// * `start` - Where the containers start, in bits.
    /// * `far`   - Where the furthest laid so far ends, in bits; `start`
    ///             when none is.
    /// * `field` - The container the others derive from, for errors.
    ///
    /// # Returns
    ///
    /// The bits saved, for `overlay_close`.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere.
    fn overlay_open<'py>(
        &mut self,
        start: usize,
        far: usize,
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let py = field.py();
        let n = far.div_ceil(8).saturating_sub(start / 8);
        let mut saved = vec![0u8; n];
        self.with(py, |w| w.overlay_open(start, far, &mut saved))?
            .or_raise(field)?;
        Ok(PyBytes::new(py, &saved))
    }

    /// Ends laying a container that `overlay_open` began: checks that its
    /// bits are those saved wherever the containers laid before it
    /// reached, and puts back the saved bits past its end.
    ///
    /// # Arguments
    ///
    /// * `start` - Where the containers start, in bits.
    /// * `far`   - Where the furthest laid before it ends, as given to
    ///             `overlay_open`.
    /// * `saved` - What `overlay_open` gave.
    /// * `field` - The container the others derive from, for errors.
    ///
    /// # Returns
    ///
    /// Where the furthest container laid so far ends, in bits.
    ///
    /// # Errors
    ///
    /// `RuntimeError` if the buffer is in use elsewhere, and
    /// `PacketError` `BadOverlay` if the containers' bits disagree where
    /// they overlap.
    fn overlay_close(
        &mut self,
        start: usize,
        far: usize,
        saved: &[u8],
        field: &Bound<'_, PyAny>,
    ) -> PyResult<usize> {
        self.with(field.py(), |w| w.overlay_close(start, far, saved, F))?
            .or_raise(field)
    }

    /// Fills in a checksum field in transformed data with the checksum of
    /// bits after that data, transforming the data again.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum, as `checksum` takes it.
    /// * `start` - The first bit it covers.
    /// * `end`   - The bit after the last it covers.
    /// * `plain` - The data's bytes before the transform, as `copy_out`
    ///             gave them.
    /// * `at`    - The field's position in `plain`, in bits.
    /// * `bits`  - Its size in bits.
    /// * `le`    - Whether it is little endian.
    /// * `t`     - Where the transformed data is, in bits.
    /// * `f`     - The encoding transform, as `transform` takes it.
    /// * `raw`   - The data's size on the wire, in bytes.
    /// * `cap`   - The most bytes the transform may make.
    /// * `field` - The field's name, for errors.
    ///
    /// # Errors
    ///
    /// As `checksum` and `transform`.
    #[allow(clippy::too_many_arguments)] // Python's keyword arguments
    fn patch_transformed_checksum(
        &mut self,
        spec: &Bound<'_, PyAny>,
        start: usize,
        end: usize,
        plain: &Bound<'_, PyAny>,
        at: usize,
        bits: u32,
        le: bool,
        t: usize,
        f: &Bound<'_, PyAny>,
        raw: usize,
        cap: usize,
        field: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let v = self.checksum_of(spec, start, end, (0, 0), field)?;
        let v = low_u64(&v, bits.min(64))?;
        let plain = bytes_of(plain)?;
        let mut kept = Kept::default();
        let got = self.with(field.py(), |w| {
            w.patch_transformed_value(
                v,
                &plain,
                at,
                bits,
                le,
                t,
                encoder(f, &mut kept),
                raw,
                cap,
                F,
            )
        })?;
        kept.raise()?;
        got.or_raise(field)
    }

    /// Writes bytes, in the writer's bit order, off a byte boundary or on
    /// one.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Errors
    ///
    /// `TypeError` if `data` isn't bytes-like.
    fn bytes(&mut self, data: &Bound<'_, PyAny>) -> PyResult<()> {
        let b = bytes_of(data)?;
        self.put(data.py(), |w| w.bytes(&b))
    }
}

impl Writer {
    /// Computes a checksum of bits of the packet written so far.
    ///
    /// # Arguments
    ///
    /// * `spec`  - The checksum, as `checksum` takes it.
    /// * `start` - The first bit it covers.
    /// * `end`   - The bit after the last.
    /// * `skip`  - The first bit and the size of bits among them left out.
    /// * `field` - The checksum field's name, for errors.
    ///
    /// # Returns
    ///
    /// The checksum.
    ///
    /// # Errors
    ///
    /// As `checksum`, and `RuntimeError` if the buffer is in use
    /// elsewhere.
    fn checksum_of<'py>(
        &self,
        spec: &Bound<'py, PyAny>,
        start: usize,
        end: usize,
        skip: (usize, usize),
        field: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let sum = Sum::from_py(spec)?;
        let buf = self.buf.bind(field.py()).try_borrow()?;
        sum.compute(buf.b.as_bytes(), start, end, skip, field)
    }
}

/// Makes the runtime's encoding transform of a Python function: given
/// bytes, it gives bytes, or None if it can't encode them.
///
/// # Arguments
///
/// * `f`    - The function, or None.
/// * `kept` - Keeps what it raises.
///
/// # Returns
///
/// The transform, or `None` for None.
fn encoder<'a, 'py>(
    f: &'a Bound<'py, PyAny>,
    kept: &'a mut Kept,
) -> Option<impl FnOnce(&[u8], &mut [u8]) -> Option<usize> + 'a> {
    (!f.is_none()).then_some({
        move |d: &[u8], out: &mut [u8]| -> Option<usize> {
            let got = kept.keep(f.call1((PyBytes::new(f.py(), d),)))?;
            put_made(&got, out, kept)
        }
    })
}

/// Puts what a Python encoding transform made where the runtime has room
/// for it.
///
/// # Arguments
///
/// * `got`  - What the transform gave: bytes, or None.
/// * `out`  - The room.
/// * `kept` - Keeps the exception if `got` isn't bytes-like.
///
/// # Returns
///
/// How many bytes it made, which are put in `out` if they fit; `None`
/// if it gave None or something not bytes-like.
fn put_made(
    got: &Bound<'_, PyAny>,
    out: &mut [u8],
    kept: &mut Kept,
) -> Option<usize> {
    if got.is_none() {
        return None;
    }
    let b = kept.keep(bytes_of(got))?;
    if let Some(room) = out.get_mut(..b.len()) {
        room.copy_from_slice(&b);
    }
    Some(b.len())
}

/// Gives a reader of a value's encoding, which its segments gathered.
///
/// # Arguments
///
/// * `py`    - The Python interpreter.
/// * `raw`   - The encoding, its last bit least significant.
/// * `total` - Its size in bits, 1 to 64.
///
/// # Returns
///
/// The reader.
///
/// # Errors
///
/// Fails if Python can't make the bytes.
#[pyfunction]
fn segment_reader(py: Python<'_>, raw: u64, total: u32) -> PyResult<Reader> {
    let b = PyBytes::new(py, &pk::segment_bytes(raw, total));
    Ok(Reader::of(b.extract::<PyBackedBytes>()?))
}

/// Gives a writer for a value of at most 64 bits to split into segments.
///
/// # Arguments
///
/// * `py` - The Python interpreter.
///
/// # Returns
///
/// The writer.
///
/// # Errors
///
/// Fails if Python can't make the buffer.
#[pyfunction]
fn segment_writer(py: Python<'_>) -> PyResult<Writer> {
    let buf = Bound::new(
        py,
        Buffer {
            b: tcsxtce::Buffer::with_capacity(8),
        },
    )?;
    Writer::of(buf.as_any())
}

/// Gives the encoding a segment writer holds, as `segment_reader` takes
/// it.
///
/// # Arguments
///
/// * `w`     - The writer.
/// * `total` - The encoding's size in bits, 1 to 64.
///
/// # Returns
///
/// The encoding.
///
/// # Errors
///
/// `RuntimeError` if the buffer is in use elsewhere.
#[pyfunction]
fn segment_bits(w: &Bound<'_, Writer>, total: u32) -> PyResult<u64> {
    let py = w.py();
    w.try_borrow_mut()?.with(py, |w| w.segment_bits(total))
}

/// Computes an XTCE ErrorDetectCorrect algorithm over bits of data.
///
/// # Arguments
///
/// * `spec`  - The algorithm: see `Sum::from_py`.
/// * `data`  - The bytes-like data.
/// * `start` - The first bit covered.
/// * `end`   - The bit after the last.
/// * `field` - The checksum field's name, for errors.
///
/// # Returns
///
/// The checksum.
///
/// # Errors
///
/// `PacketError` `InvalidValue` for a non-digit under a decimal
/// algorithm, `NoAlgorithm` for a custom one with no function,
/// `ChecksumFailed` for a custom function that returns None; what a
/// custom function raises; `ValueError` for a kind there is none of.
#[pyfunction]
fn checksum<'py>(
    spec: &Bound<'py, PyAny>,
    data: &Bound<'py, PyAny>,
    start: usize,
    end: usize,
    field: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    Sum::from_py(spec)?.compute(&bytes_of(data)?, start, end, (0, 0), field)
}

/// Adds the reader, the writer and their functions to the module.
///
/// # Arguments
///
/// * `m` - The module.
///
/// # Errors
///
/// Fails if one can't be added.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Reader>()?;
    m.add_class::<Writer>()?;
    m.add_function(wrap_pyfunction!(segment_reader, m)?)?;
    m.add_function(wrap_pyfunction!(segment_writer, m)?)?;
    m.add_function(wrap_pyfunction!(segment_bits, m)?)?;
    m.add_function(wrap_pyfunction!(checksum, m)?)?;
    Ok(())
}
