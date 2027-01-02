"""Runtime for packet codecs generated from a mission's XTCE document.

``tcs-xtce``, the parser, turns the containers and
meta-commands of a mission database into Python dataclasses derived from
:class:`Packet`.  The generated code reads packets with a :class:`BitReader`
and writes them with a :class:`BitWriter` into a
:class:`~tcsxtce.ManagedBuffer`; this module provides those and the integer,
float, string and calibration helpers they call.  They are
``tcsxtce::packet`` in Rust, through :mod:`tcsxtce._native`, so that
Python packs and unpacks every packet as Rust, C and C++ do, through
``tcsxtce.h``; what is written here in Python is only what calls the
application's functions or builds Python's own classes.

A :class:`Codec` owns one input and one output buffer, preallocated for the
largest packet it will see and reused until the codec is discarded.  A
:class:`Batch` carries several packets in one buffer, after their length, so
a receiver gets them all in two reads.
"""

from __future__ import annotations

import enum
from typing import Optional

from ._buffer import ManagedBuffer
from ._native import (
    BATCH_LENGTH_BYTES, CHANGE_DECIMATE, CHANGE_PERCENT, CHANGE_PER_SAMPLE,
    CHANGE_PER_SECOND, CHANGE_ZERO_INFINITE, CHANGE_ZERO_NO_ALARM, DELTA_CHANGE,
    DELTA_PERCENT_OF_ZERO, DELTA_SKIP, DELTA_UNKNOWN, DELTA_WAIT,
    ROUND_HALF_AWAY, ROUND_HALF_EVEN, ROUND_HALF_UP, ROUND_TRUNC, AlarmState,
    Batch, BitReader, BitWriter, NumberFormat, alarm_index, alarm_name, allowed,
    assigned_element, bcd_decode, bcd_encode, bool_from_string, changed_text,
    check_size, checksum, code_unit, custom_alarm_level, decode_text,
    derive_bool, derive_calibrated, derive_enum, derive_float, derive_int,
    describe_alarms, describe_bytes, describe_enum, describe_outputs,
    describe_validity, describe_str, dfa_match, dynamic_size, element,
    element_at, encode_text, enum_alarm, find_label, float_decode, float_encode,
    float_fit, float_from_raw, float_from_text, float_to_int, float_to_raw,
    float_to_text, float_to_wide, from_signed, from_unsigned, in_band,
    int_float, int_from_text, int_to_float, int_to_text, math_defined_op,
    math_op, pattern_alarm, polynomial, polynomial_inverse, positive,
    read_string, round_to_int, rounded, segment_bits, segment_reader,
    segment_writer, size_source, sized, span_bits, spline, spline_inverse,
    spline_orders, spline_step_above, string_from_bytes, to_signed,
    write_binary, write_binary_bits, write_rest, write_string)
from ._native import ScanError, Scanner
from ._native import FlagSync as _FlagSync
from ._native import FrameSync as _FrameSync
from ._native import SyncStatus
from ._native import f_double as describe_float
from ._native import packet_messages as _packet_messages
from . import _native

# CORE-MATH's elementary functions, correctly rounded, which an extension
# module built with its coremath-c feature has; None without it.
correctly_rounded_op = getattr(_native, "correctly_rounded_op", None)
correctly_rounded_defined_op = getattr(_native, "correctly_rounded_defined_op",
                                       None)
correctly_rounded_polynomial = getattr(_native, "correctly_rounded_polynomial",
                                       None)


def require_correctly_rounded() -> None:
    """Checks that the runtime has CORE-MATH's elementary functions.

    A module generated with ``--resolve-open
    calibration-precision:correctly-rounded`` calls this when it is
    imported, so that it fails then, rather than calibrating otherwise.

    Raises:
        ImportError: If the extension module was built without its
            coremath-c feature.
    """
    if correctly_rounded_op is None:
        raise ImportError("this module was generated with --resolve-open "
                          "calibration-precision:correctly-rounded, and "
                          "tcsxtce was built without CORE-MATH: build it with "
                          "maturin's --features coremath-c")

def undefined_output(make):
    """Gives an algorithm's output, or the failure of one whose value an
    operation XTCE leaves undefined gives.

    Under ``--resolve-open undefined-arithmetic:runtime-error`` (undefined
    47) an operation such as ``/`` by 0 raises ``PacketError``
    ``Undefined``; an output returns it, not raises it, as it does the
    failure of a value that isn't one of its parameter's type.

    Args:
        make: Computes the output.

    Returns:
        What ``make`` returns, or the ``PacketError`` ``Undefined`` it
        raised.

    Raises:
        PacketError: Of any other kind, as ``make`` raised it.
    """
    try:
        return make()
    except PacketError as e:
        if e.kind != "Undefined":
            raise
        return e

__all__ = ["BATCH_LENGTH_BYTES", "Batch", "BitReader", "BitWriter", "Codec",
           "NumberFormat", "Packet", "PacketError", "PacketKind", "ScanError",
           "SyncStatus"]

# The names imported from tcsxtce._native above are the rest of the module's
# API: what generated code calls.


class PacketError(ValueError):
    """Why a packet could not be decoded or encoded.

    ``kind`` names the error and is the same in every runtime: ``Truncated``,
    ``BadPosition``, ``NoMatch``, ``Mismatch``, ``OutOfRange``,
    ``InvalidString``, ``TooLong``, ``Calibration``, ``NotInvertible``,
    ``Missing``, ``BadSize``, ``BadLength``, ``InvalidValue``,
    ``BadChecksum``, ``NoAlgorithm``, ``Unused``, ``Unset``,
    ``Ambiguous``, ``BadOverlay``, ``Excluded``, ``Unterminated``,
    ``Undecodable``, ``Unformattable``, ``Undefined``, ``PercentOfZero``,
    ``Trailing``, ``PartWord``, ``OneWay``, ``Changed``, ``ShortArray``,
    ``InvertFailed``, ``InvertAnswer``, ``NoValueYet``,
    ``CriterionFailed``, ``AlarmFailed``, ``AlarmLevel``,
    ``ChecksumFailed``, ``DecodeFailed``, ``FrameOutsideLock``,
    ``FrameTooLong`` or ``NeedsTable``. The messages are the Rust
    runtime's, with ``{0}`` to ``{3}`` for the names and numbers in
    ``what``.

    Attributes:
        kind:   The error's name.
        what:   The names and numbers its message holds: a field, a
                container and a criterion, a field and why it is left
                out, a container and the include condition that can't be
                tested, a field and why its value can't be shown as text,
                a field and the undefined operation that gives it, a
                CRC's field, an empty name, the bits of data it covers
                and the bits in each word it takes them in, a constant
                parameter's field, the text of the value it must have
                and the start of the text of the value the packet holds,
                an array, an empty name, the place of the element an
                assignment gives a value and the elements the array has,
                a stream, its InvertAlgorithm, the bit or level the
                algorithm was given and its answer (0 for none), a
                custom algorithm whose function gave no answer, a value
                and its custom alarm or checksum algorithm, and the level
                that is none, a stream and its DecodingAlgorithm, or a
                stream, the state a refused frame's pattern was found in,
                the bit of the stream the frame starts at and 0, or the
                container that needs the current value table.
        levels: Only on an error that a generated packet's ``alarms`` or
                ``monitor`` raises once every value is judged
                (``PercentOfZero``, ``CriterionFailed``, ``AlarmFailed``,
                ``AlarmLevel``): the list it would have returned, every
                value's name and level, ``None`` for each value that
                can't be judged, the others judged as ever.
    """

    MESSAGES = _packet_messages()

    def __init__(self, kind: str, *what: str | int) -> None:
        """Makes the error.

        Args:
            kind:  The error's name.
            *what: The names and numbers its message holds.

        Raises:
            KeyError: There is no error named ``kind``.
        """
        super().__init__(self.MESSAGES[kind].format(*what))
        self.kind = kind
        self.what = what


def _whole_with(cls, data, cvt):
    """Decodes a whole packet with a class's ``decode_prefix_with``, which
    reads the current value table.

    Args:
        cls:  The packet or kind class, one that reads the table.
        data: The packet.
        cvt:  The current value table.

    Returns:
        The packet.

    Raises:
        PacketError: Why it couldn't be decoded, or ``Trailing`` if
            ``data`` goes on after it and ``cls.IGNORE_TRAILING`` is false.
    """
    p, used = cls.decode_prefix_with(data, cvt)
    if used < len(data) and not cls.IGNORE_TRAILING:
        raise PacketError("Trailing", cls.NAME)
    return p


def _whole(cls, data):
    """Decodes a whole packet with a class's ``decode_prefix``.

    Args:
        cls:  The packet or kind class.
        data: The packet.

    Returns:
        The packet.

    Raises:
        PacketError: Why it couldn't be decoded, or ``Trailing`` if
            ``data`` goes on after it and ``cls.IGNORE_TRAILING`` is false.
    """
    p, used = cls.decode_prefix(data)
    if used < len(data) and not cls.IGNORE_TRAILING:
        raise PacketError("Trailing", cls.NAME)
    return p


class Packet:
    """Base of every generated packet class."""

    __slots__ = ()
    NAME = ""
    MAX_BYTES = 0
    # Whether bytes after the packet are ignored when it is decoded, as a
    # module generated with --resolve-open trailing-data:ignore-trailing
    # says; otherwise they are refused (undefined 92).
    IGNORE_TRAILING = False

    @classmethod
    def decode(cls, data):
        """Decodes a packet that starts at the first byte of ``data``.

        Args:
            data: The packet.

        Returns:
            The packet.

        Raises:
            PacketError: Why it couldn't be decoded: ``Trailing`` if
                ``data`` goes on after the packet, unless
                ``IGNORE_TRAILING``.
        """
        return _whole(cls, data)

    # Generated packet classes override these.
    @classmethod
    def decode_prefix(cls, data) -> tuple:  # pragma: no cover
        """Decodes a packet that starts at the first byte of ``data``.

        Args:
            data: The bytes.

        Returns:
            The packet and the bytes it takes.
        """
        raise NotImplementedError

    def encode_into(self, w: BitWriter) -> None:  # pragma: no cover
        """Writes the packet.

        Args:
            w: The writer, at the packet's start.
        """
        raise NotImplementedError

    def encode(self, buf: ManagedBuffer) -> None:
        """Replace the contents of ``buf`` with the encoded packet."""
        self.encode_into(BitWriter(buf))

    @classmethod
    def decode_with(cls, data, cvt):
        """Decodes a packet that starts at the first byte of ``data``,
        reading values kept from earlier packets from the current value
        table, for a class whose decoding reads it.

        Args:
            data: The packet.
            cvt:  The current value table, the generated module's ``Cvt``.

        Returns:
            The packet.

        Raises:
            PacketError: Why it couldn't be decoded, as :meth:`decode`
                says; ``NoValueYet`` where a value it reads isn't in the
                table yet.
        """
        return _whole_with(cls, data, cvt)

    def encode_with(self, buf: ManagedBuffer, cvt) -> None:
        """Replace the contents of ``buf`` with the encoded packet, reading
        values kept from earlier packets from the current value table, for
        a class whose encoding reads it.

        Args:
            buf: The buffer.
            cvt: The current value table, the generated module's ``Cvt``.
        """
        self.encode_into_with(BitWriter(buf), cvt)

    def to_bytes(self) -> bytes:
        """The encoded packet, in a buffer of its own."""
        buf = ManagedBuffer(self.MAX_BYTES)
        self.encode(buf)
        return buf.getvalue()

    def __str__(self) -> str:
        """The packet as every runtime describes it."""
        return self.describe()

    @classmethod
    def parse(cls, text: str):
        """Reads a packet back from the text :meth:`describe` writes.

        The raw values a decoded packet keeps, which describe leaves out,
        are None.

        Args:
            text: The text: all of it, exactly as describe writes it.

        Returns:
            The packet.

        Raises:
            ScanError: Where the text is not exactly what describe writes,
                saying what was expected, where, and what was found.
        """
        return parse(cls, text)


class PacketKind:
    """Base of generated dispatch classes; ``decode`` and ``parse`` return
    a member."""

    NAME = ""
    MAX_BYTES = 0
    MEMBERS: tuple = ()
    # As Packet's.
    IGNORE_TRAILING = False

    @classmethod
    def decode(cls, data):
        """Decodes a packet that starts at the first byte of ``data`` as the
        member whose criteria match.

        Args:
            data: The packet.

        Returns:
            The member's packet.

        Raises:
            PacketError: As Packet.decode's.
        """
        return _whole(cls, data)

    @classmethod
    def decode_with(cls, data, cvt):
        """Decodes a packet as :meth:`decode` does, reading values kept
        from earlier packets from the current value table, for a kind whose
        decoding reads it.

        Args:
            data: The packet.
            cvt:  The current value table, the generated module's ``Cvt``.

        Returns:
            The member's packet.

        Raises:
            PacketError: As Packet.decode_with's.
        """
        return _whole_with(cls, data, cvt)

    @classmethod
    def parse(cls, text: str):
        """Reads a packet back from the text its member's describe writes.

        Args:
            text: The text: all of it, exactly as describe writes it.

        Returns:
            The packet, an instance of the member its name names.

        Raises:
            ScanError: Where the text is not exactly what describe writes,
                saying what was expected, where, and what was found.
        """
        return parse(cls, text)

    @classmethod
    def _scan(cls, s: Scanner):
        """Reads a packet of one of the members, which the name before
        its ``{`` names, from the scanner.

        Args:
            s: The scanner, at the packet's name.

        Returns:
            The packet.

        Raises:
            ScanError: Where the text is not exactly what describe writes.
        """
        names = [m.__name__ for m in cls.MEMBERS]
        return cls.MEMBERS[s.packet(cls.__name__, names)]._scan(s)


def parse(cls, text: str):
    """Reads a value of a generated class back from the whole text its
    describe writes.

    Args:
        cls:  The class: a packet, a kind or an aggregate.
        text: The text.

    Returns:
        The value.

    Raises:
        ScanError: Where the text is not exactly what describe writes.
    """
    s = Scanner(text)
    v = cls._scan(s)
    s.finish()
    return v


def scan_list(s: Scanner, field: str, elem) -> list:
    """Reads an array as describe writes it: ``[``, each element
    separated by ``, ``, then ``]``.

    Args:
        s:     The scanner, at the ``[``.
        field: The field, for the error.
        elem:  Reads one element from the scanner.

    Returns:
        The elements.

    Raises:
        ScanError: Where the text is not exactly what describe writes.
    """
    s.lit("[", field)
    out: list = []
    while s.next(len(out), field):
        out.append(elem())
    return out


class Codec:
    """Owns the managed input and output buffers for one kind of packet."""

    __slots__ = ("_input", "_output")

    def __init__(self, capacity: int = 4096) -> None:
        """Makes a codec with both buffers preallocated.

        Args:
            capacity: The bytes to allocate for each buffer.
        """
        self._input = ManagedBuffer(capacity)
        self._output = ManagedBuffer(capacity)

    @classmethod
    def for_packet(cls, packet_class) -> "Codec":
        """A codec whose buffers already fit the largest ``packet_class``."""
        return cls(packet_class.MAX_BYTES)

    def load(self, data) -> None:
        """Copy ``data`` into the input buffer."""
        self._input.load(data)

    def read_from(self, stream) -> int:
        """Fill the input buffer from a binary stream until end of file."""
        return self._input.load_from(stream)

    @property
    def input(self) -> ManagedBuffer:
        """The input buffer (as for :attr:`tcsxtce_parse.Document.input`)."""
        return self._input

    @property
    def output(self) -> ManagedBuffer:
        """The output buffer holding the most recent encoding."""
        return self._output

    def decode(self, packet_class):
        """Decode the input buffer as ``packet_class`` (a packet or kind)."""
        return packet_class.decode(self._input.getvalue())

    def encode(self, packet) -> memoryview:
        """Encode into the output buffer and return a view of it, of a copy
        of the encoding."""
        packet.encode(self._output)
        return self._output.view()

    @property
    def input_capacity(self) -> int:
        """The bytes allocated for the input buffer."""
        return self._input.capacity

    @property
    def output_capacity(self) -> int:
        """The bytes allocated for the output buffer."""
        return self._output.capacity


def not_invertible(field: str):
    """Raises ``NotInvertible`` for ``field``: in generated expressions."""
    raise PacketError("NotInvertible", field)


def flag(raw: int, field: str) -> bool:
    """Gives a boolean from its raw value, refusing one other than 0 and
    1 (undefined 13): in generated expressions.

    Args:
        raw: The raw value.
        field: The field's name.

    Returns:
        Whether the raw value is 1.

    Raises:
        PacketError: Of kind ``InvalidValue``, for a raw value other than
            0 and 1.
    """
    if raw not in (0, 1):
        raise PacketError("InvalidValue", field)
    return raw == 1


def present(value, field: str):
    """Gives a value that may be absent, which a size or count comes from
    (``--resolve-open size-absent:runtime-error``).

    Args:
        value: The value, ``None`` when it is absent.
        field: Its name, for the error.

    Returns:
        The value.

    Raises:
        PacketError: ``Missing``, when it is absent.
    """
    if value is None:
        raise PacketError("Missing", field)
    return value


def no_value_yet(field: str, parameter: str):
    """Raises ``NoValueYet`` for ``field``, whose condition or calibrator
    reads ``parameter`` from the current value table while it has no value
    of it yet (undefined 129): in generated expressions.

    Args:
        field:     The field being decoded or encoded.
        parameter: The parameter read from the table.

    Raises:
        PacketError: ``NoValueYet``, always.
    """
    raise PacketError("NoValueYet", field, parameter)


def kept(value, field: str, parameter: str):
    """Gives a value read from the current value table, which a
    calibrator reads as its parameter's previous value (ambiguous 23).

    Args:
        value:     The table's value, ``None`` while it has none.
        field:     The field being decoded or encoded, for the error.
        parameter: The parameter read from the table, for the error.

    Returns:
        The value.

    Raises:
        PacketError: ``NoValueYet``, when the table has no value of it yet
            (``--resolve-open no-value-yet-calibrator:packet-error``,
            undefined 129).
    """
    if value is None:
        raise PacketError("NoValueYet", field, parameter)
    return value


def needs_table(container: str):
    """Raises ``NeedsTable`` for a packet of ``container`` decoded or
    encoded without the current value table, which it reads.

    Args:
        container: The packet's container.

    Raises:
        PacketError: ``NeedsTable``, always.
    """
    raise PacketError("NeedsTable", container)


def read_list_at(r: BitReader, n: int, gap: int, field: str, read) -> list:
    """Reads ``n`` values, with ``gap`` bits between them, each read
    knowing its place.

    Args:
        r:     The reader.
        n:     How many values.
        gap:   The bits to skip between values.
        field: The array's name, for errors.
        read:  Reads one value, called with its index and ``n``.

    Returns:
        The values.
    """
    out = []
    for i in range(n):
        if i and gap:
            r.skip(gap, field)
        out.append(read(i, n))
    return out


def read_wire(r: BitReader, read) -> tuple:
    """Reads data a transform decodes, keeping the bytes on the wire for a
    comparison of its raw value.

    Args:
        r:    The reader.
        read: Reads the data, called with no arguments.

    Returns:
        What ``read`` gives, and the bytes on the wire.
    """
    p = r.pos
    x = read()
    return x, r.data[p // 8:r.pos // 8]


def write_wire(w: BitWriter, write) -> bytes:
    """Writes data a transform encodes, keeping the bytes on the wire for a
    comparison of its raw value.

    Args:
        w:     The writer.
        write: Writes the data, called with no arguments.

    Returns:
        The bytes on the wire.
    """
    p = w.pos
    write()
    return w.buf.getvalue()[p // 8:w.pos // 8]


def keep(raws: list, i: int, x):
    """Keeps a raw value in a list, for a comparison that reads it.

    Args:
        raws: The list of a value's kept raw values.
        i:    The place of this one.
        x:    The raw value.

    Returns:
        ``x``.
    """
    raws[i] = x
    return x


def read_list(r: BitReader, n: int, gap: int, field: str, read) -> list:
    """Reads ``n`` values, with ``gap`` bits between them.

    Args:
        r:     The reader.
        n:     How many values.
        gap:   The bits to skip between values.
        field: The array's name, for errors.
        read:  Reads one value, called with no arguments.

    Returns:
        The values.
    """
    return read_list_at(r, n, gap, field, lambda i, n: read())


def enum_value(cls, v: int):
    """Makes ``cls(v)`` for an IntEnum, keeping values the enumeration does not
    list.

    Args:
        cls: The IntEnum class.
        v:   The value.

    Returns:
        The member, or for a value not listed a member with no name.
    """
    try:
        return cls(v)
    except ValueError:
        m = int.__new__(cls, v)
        m._name_ = None
        m._value_ = v
        return m


class AlarmLevel(enum.IntEnum):
    """XTCE's concern levels, least to most."""

    NORMAL = 0
    WATCH = 1
    WARNING = 2
    DISTRESS = 3
    CRITICAL = 4
    SEVERE = 5

    def __str__(self) -> str:
        """The level's name, as every runtime writes it."""
        return self.name.lower()


class FrameSync:
    """Finds the frames of a FixedFrameStream in a stream of bytes, by the
    state machine XTCE describes: the crate's ``FrameSync``.

    Generated stream classes derive from it, and may set :attr:`invert`.

    Attributes:
        invert: An InvertAlgorithm: what a bit is once AutoInvert has
                inverted the stream, in place of its complement, or what
                a level is, in place of its inversion, when
                ``invert_bits`` is False, 0 or 1, or None if it can't say;
                or None.  An answer of None, or of neither 0 nor 1, stops
                the synchronizer with a ``PacketError``, and an exception
                it raises is raised from :meth:`push`.
    """

    def __init__(self, frame_bits: int, pattern: int, mask: int,
                 pattern_bits: int, location: int, max_errors: int,
                 aperture: int, verify: int, check: int, invert_after: int,
                 pcm: str = "NRZL", inverted: bool = False,
                 invert_fails: int = 0, invert_revert: bool = False,
                 invert_bits: bool = False, invert_start: bool = False,
                 start_one: bool = False, check_relock: bool = False,
                 check_within: bool = False, frames_given: str = "reject",
                 stream: str = "", inverter: str = "") -> None:
        """Makes a synchronizer in Search, with no bits.

        Args:
            frame_bits:    The frame's length in bits.
            pattern:       The sync pattern.
            mask:          The pattern's bits that must match, as set bits.
            pattern_bits:  The pattern's length in bits.
            location:      Where the pattern is, in bits from the frame's
                           start.
            max_errors:    The most bits of the pattern that may be wrong.
            aperture:      How many bits a pattern may be from where it
                           should.
            verify:        The patterns in a row after Search's that lock
                           the stream; 0 locks on Search's.
            check:         The patterns in a row that lock again from Check.
            invert_after:  The bits searched without a pattern that invert
                           the stream, or 0 never to invert it so.
            pcm:           The stream's PCM type.
            inverted:      Whether the stream is inverted.
            invert_fails:  The times Verify fails, since the stream was last
                           locked or inverted, that invert it, or 0 never to
                           invert it so.
            invert_revert: Whether losing the lock undoes the inversion.
            invert_bits:   Whether ``inverted`` and AutoInvert complement
                           the decoded bits (``--resolve-open
                           invert-target:decoded-bits``), not invert the
                           levels before decoding (``levels``).
            invert_start:  Whether inverting the levels inverts an NRZ-M
                           or NRZ-S stream's starting level too
                           (``--resolve-open
                           start-level:before-inversion``), not leaves it
                           as it is after the inversion
                           (``after-inversion``).
            start_one:     Whether an NRZ-M or NRZ-S stream's starting
                           level is 1 (``--resolve-open
                           start-level-value:one``), not 0 (``zero``).
            check_relock:  With a ``check`` of 0, whether Check goes back to
                           Lock at the time of the miss that took the stream
                           there (``--resolve-open
                           check-zero:relock-at-once``), not on to Search
                           (``search-at-once``).
            check_within:  Whether Check goes back to Lock at one good
                           pattern within ``check`` frames of the miss that
                           took the stream there (``--resolve-open
                           sync-check:within-frames``), not needs ``check``
                           good patterns in a row (``consecutive``).
            frames_given:  Which frames are given (``--resolve-open
                           frames-given``): ``"reject"``, which stops the
                           synchronizer at a frame whose pattern was found
                           outside Lock, ``"locked-only"`` or
                           ``"from-locking-frame"``.
            stream:        The stream's qualified name, which its errors give.
            inverter:      Its InvertAlgorithm's name, which its errors give,
                           or empty for none.

        Raises:
            ValueError: For a ``pcm`` or a ``frames_given`` there is none
                of.
            OverflowError: For a pattern or mask of more bits than
                ``pattern_bits``.
        """
        self._sync = _FrameSync(
            frame_bits, pattern, mask, pattern_bits, location, max_errors,
            aperture, verify, check, invert_after, pcm, inverted, invert_fails,
            invert_revert, invert_bits, invert_start, start_one, check_relock,
            check_within, frames_given, stream, inverter)
        self.invert = None

    def push(self, data) -> list:
        """Finds the frames that the next bytes of the stream complete.

        Args:
            data: The bytes.

        Returns:
            The frames, each as bytes (its bits padded with zeros).

        Raises:
            PacketError: Of kind ``InvertFailed`` or ``InvertAnswer``, naming
                the stream and its InvertAlgorithm, when :attr:`invert`
                returns None or answers neither 0 nor 1, or of kind
                ``FrameOutsideLock``, naming the stream and the state, when
                under ``frames_given="reject"`` the bytes complete a frame
                whose pattern was found outside Lock; either stops the
                synchronizer: the rest of the bytes are not taken.
            Exception: What :attr:`invert` raises.
        """
        return self._sync.push(data, self.invert)

    def status(self) -> SyncStatus:
        """Gives where the synchronizer stands.

        Returns:
            Its state (``"Search"``, ``"Verify"``, ``"Lock"`` or
            ``"Check"``), how far Verify or Check has got, whether AutoInvert
            has inverted the stream, and how many times it has entered each
            state (Search, Verify, Lock and Check, in that order).
        """
        return self._sync.status()


class FlagSync:
    """Finds the frames of a VariableFrameStream in a stream of bytes, the
    frames between flags: the crate's ``FlagSync``.

    Generated stream classes derive from it.
    """

    def __init__(self, flag_bits: int, flag_ones: bool, max_bits: int,
                 pcm: str = "NRZL", inverted: bool = False,
                 invert_bits: bool = False, invert_start: bool = False,
                 start_one: bool = False, too_long: str = "reject",
                 stream: str = "") -> None:
        """Makes a synchronizer hunting for a flag.

        Args:
            flag_bits:    The flag's run of bits.
            flag_ones:    Whether the run is of ones, else zeros.
            max_bits:     The most bits a frame may have.
            pcm:          The stream's PCM type.
            inverted:     Whether the stream is inverted.
            invert_bits:  Whether ``inverted`` complements the decoded
                          bits (``--resolve-open
                          invert-target:decoded-bits``), not inverts the
                          levels before decoding (``levels``).
            invert_start: Whether inverting the levels inverts an NRZ-M or
                          NRZ-S stream's starting level too
                          (``--resolve-open
                          start-level:before-inversion``), not leaves it
                          as it is after the inversion
                          (``after-inversion``).
            start_one:    Whether an NRZ-M or NRZ-S stream's starting
                          level is 1 (``--resolve-open
                          start-level-value:one``), not 0 (``zero``).
            too_long:     What is done with a frame of more than
                          ``max_bits`` (``--resolve-open
                          frame-too-long``): ``"reject"`` stops the
                          synchronizer with a ``PacketError``,
                          ``"truncate"`` gives its first ``max_bits``.
            stream:       The stream's qualified name, which an error
                          names.

        Raises:
            ValueError: For a ``pcm`` or a ``too_long`` there is none of,
                        or a flag of fewer than 2 bits.
        """
        self._sync = _FlagSync(flag_bits, flag_ones, max_bits, pcm, inverted,
                               invert_bits, invert_start, start_one, too_long,
                               stream)

    def push(self, data) -> list:
        """Finds the frames that the next bytes of the stream complete.

        Args:
            data: The bytes.

        Returns:
            The frames, each as bytes (its bits padded with zeros).

        Raises:
            PacketError: Of kind ``FrameTooLong``, naming the stream, when
                under ``too_long="reject"`` the bytes complete a frame of
                more than ``max_bits``, which stops the synchronizer: the
                rest of the bytes are not taken.
        """
        return self._sync.push(data)


def within(data: bytes, read):
    """What ``read`` reads from a BitReader over ``data``: a copy of a
    repeated container, from the bytes its transform gives."""
    return read(BitReader(data))


def checked(value, ok, container: str, text: str):
    """``value``, a copy of a repeated container, if ``ok(value)``; raises
    Mismatch naming ``container`` and the criterion ``text`` otherwise."""
    if not ok(value):
        raise PacketError("Mismatch", container, text)
    return value


# The kinds of PacketError that leave one value of a packet's ``alarms``
# or ``monitor`` without a level while the others are still judged: a
# change that can't be judged, and a custom algorithm's function that
# fails.
UNJUDGED = frozenset(
    ("PercentOfZero", "CriterionFailed", "AlarmFailed", "AlarmLevel"))


def decoded(got, stream: str, algorithm: str):
    """What a CustomStream's DecodingAlgorithm gave, unless it gave None.

    Args:
        got:       What its function returned: the bytes it decoded, or
                   None if it can't decode the bytes it was given.
        stream:    The stream's name, for errors.
        algorithm: The DecodingAlgorithm's name, for errors.

    Returns:
        ``got``.

    Raises:
        PacketError: ``DecodeFailed``, naming the stream and the
                     algorithm, when ``got`` is None.
    """
    if got is None:
        raise PacketError("DecodeFailed", stream, algorithm)
    return got


def need_hooks(hooks: dict, names: tuple) -> None:
    """Raises NoAlgorithm unless ``hooks`` has a function for each of
    ``names``."""
    for name in names:
        if name not in hooks:
            raise PacketError("NoAlgorithm", name)


def criterion_hook(hooks: dict, name: str, inputs: dict,
                   algorithm: str) -> bool:
    """Whether the CustomAlgorithm criterion ``name`` holds for ``inputs``.

    Args:
        hooks:     The application's functions, by name.
        name:      The algorithm's name among them.
        inputs:    Its inputs, by name, which its function is given as
                   keyword arguments; None for one that is absent.
        algorithm: The algorithm's XTCE name, for errors.

    Returns:
        What its function says; False without a function for it.

    Raises:
        PacketError: ``CriterionFailed``, naming the algorithm, when its
                     function returns None, saying it can't say whether
                     the criterion holds.
    """
    f = hooks.get(name)
    if f is None:
        return False
    got = f(**inputs)
    if got is None:
        raise PacketError("CriterionFailed", algorithm)
    return bool(got)


def algorithm_hook(hooks: dict, name: str, inputs: dict, outputs: int,
                   index: int) -> Optional[float]:
    """One output of the CustomAlgorithm ``name``.

    Args:
        hooks:   The application's functions, by name.
        name:    The algorithm's name among them.
        inputs:  Its inputs, by name, which its function is given as
                 keyword arguments; None for one that is absent.
        outputs: How many outputs its function returns.
        index:   Which of them to give.

    Returns:
        The output, or None if its function returns None or there is no
        function for it.
    """
    f = hooks.get(name)
    out = f(**inputs) if f is not None else None
    return None if out is None else float(out[index])


def alarm_hook(hooks: dict, name: str, inputs: dict, field: str,
               algorithm: str) -> int:
    """The level that the CustomAlarm ``name`` gives ``inputs``.

    Args:
        hooks:     The application's functions, by name.
        name:      The algorithm's name among them.
        inputs:    Its inputs, by name, which its function is given as
                   keyword arguments; None for one that is absent.
        field:     The name of the value whose alarm it is, for errors.
        algorithm: The algorithm's XTCE name, for errors.

    Returns:
        The level its function gives, 0 (normal) to 5 (severe); 0 without
        a function for it.

    Raises:
        PacketError: ``AlarmFailed``, naming the value and the algorithm,
                     when its function returns None, saying it can't give
                     a level, and ``AlarmLevel`` when it gives one above 5.
        ValueError:  It gives an integer below 0 or above 255.
    """
    f = hooks.get(name)
    if f is None:
        return 0
    return custom_alarm_level(field, algorithm, f(**inputs))


def bound_hook(f, inputs: dict):
    """A checksum's or a transform's function, given the inputs of its
    algorithm as keyword arguments after what the runtime gives it.

    Args:
        f:      The application's function, or None when it isn't set.
        inputs: The algorithm's inputs, by name; None for one that is
                absent.

    Returns:
        A function the runtime calls as it calls ``f``, or None.
    """
    if f is None:
        return None
    return lambda *given: f(*given, **inputs)


def describe_optional(v, describe) -> str:
    """Describes an optional value: ``none`` when it is absent.

    Args:
        v:        The value, or None.
        describe: Describes it.

    Returns:
        The text.
    """
    return "none" if v is None else describe(v)


def describe_list(v, describe) -> str:
    """Describes a list of values, as every runtime does.

    Args:
        v:        The values.
        describe: Describes each one.

    Returns:
        ``[`` then each one's text, separated by ``, ``, then ``]``.
    """
    return "[" + ", ".join(describe(x) for x in v) + "]"
