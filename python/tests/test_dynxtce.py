"""Tests of tcsxtce_parse.dynxtce, the run-time codec, on the demo mission: the
demo's custom algorithms supplied as Python functions, every vector
unpacking and packing again to the bytes the generated codecs give, with
the alarm levels they give, and lookups, values and a stream."""

import math
import re
import threading
import unittest
from pathlib import Path

from tcsxtce_parse.dynxtce import (NOT_YET_ENCODED, InvalidError, Mission,
                                   PacketError, SetError, UnsupportedError,
                                   ValueSpace)

MISSION = Path(__file__).resolve().parents[2] / "tests" / "mission"


def readings(name: str) -> list[str]:
    """Gives the --resolve-open readings a mission of tests/mission is read
    with, as the Makefile reads them.

    Args:
        name: The file there that lists them, one a line, lines starting
              with # left out; or a directory there of such files, every
              *.txt one of which is read, in the order of their names
              (the demo's, one file an issue).

    Returns:
        The readings.
    """
    path = MISSION / name
    files = sorted(path.glob("*.txt")) if path.is_dir() else [path]
    return [line for f in files for line in f.read_text().splitlines() if line
            and not line.startswith("#")]


# The --resolve-open readings the demo mission is read with.
DEMO_READINGS = readings("demo-resolve-open")
# The readings commanding.xtce is read with.
COMMANDING_READINGS = readings("commanding-resolve-open.txt")
# The crc-init reading check-order.xtce and check-order-tail.xtce are read
# with, as their CRCs start from FFFF (ambiguous 21).
CRC_INIT = "crc-init:direct-register"


def ms(s: float):
    """Gives seconds as whole milliseconds.

    Args:
        s: The seconds.

    Returns:
        The milliseconds, or None outside 0 to 2^32 - 1.
    """
    v = math.floor(s * 1000.0 + 0.5)
    return v if 0 <= v < 1 << 32 else None


def shrink(b: bytes):
    """Takes every other byte; nothing when a pair differs.

    Args:
        b: The bytes.

    Returns:
        The bytes taken and those made, or None.
    """
    if len(b) % 2 or any(b[i] != b[i + 1] for i in range(0, len(b), 2)):
        return None
    return len(b), b[::2]


def unstuff(b: bytes):
    """Takes bytes framed with their length.

    Args:
        b: The bytes.

    Returns:
        The bytes taken and those made, or None.
    """
    if not b or len(b) <= b[0]:
        return None
    return b[0] + 1, b[1:b[0] + 1]


def var_from(b: bytes):
    """Reads milliseconds in a varint.

    Args:
        b: The bytes.

    Returns:
        The bytes taken and the seconds, or None.
    """
    v = 0
    for i, x in enumerate(b[:5]):
        v |= (x & 0x7F) << (7 * i)
        if not x & 0x80:
            return i + 1, v / 1000.0
    return None


def var_to(s: float):
    """Writes milliseconds in a varint.

    Args:
        s: The seconds.

    Returns:
        The bytes, or None.
    """
    v = ms(s)
    if v is None:
        return None
    out = bytearray()
    while v >= 0x80:
        out.append((v & 0x7F) | 0x80)
        v >>= 7
    out.append(v)
    return bytes(out)


def number(text: str) -> float:
    """Reads a Constant's text as a number, all of it: ``10O`` is none.

    Args:
        text: The text.

    Returns:
        The number, or NaN if the text is not one.
    """
    if re.fullmatch(r"-?[0-9]+(\.[0-9]+)?", text) is None:
        return math.nan
    return float(text)


def total(a, b, items, probe, answer, code, two):
    """The demo's Total, as the run-time codec gives its inputs.

    Args:
        a:      TyA.
        b:      TyB, or None when it is absent, which counts as 1000.
        items:  TyList's elements, a list.
        probe:  TyProbe, a dict by member name.
        answer: TyAnswer's raw text, which counts as its length.
        code:   TyCode's raw bytes, which count as their sum.
        two:    The Constant two, as text.

    Returns:
        The sum, as the one output; None if two is not a number.
    """
    n = number(two)
    if math.isnan(n):
        return None
    return [a + (1000 if b is None else b) + sum(items) + probe["Id"]
            + probe["Gain0"] + probe["Gain1"] + len(answer) + sum(code) + n]


def set_algorithms(m: Mission, calls: list) -> None:
    """Supplies the demo mission's custom algorithms.

    Args:
        m:     The mission.
        calls: Where Unmask counts its calls, a function with state.
    """
    def unmask(b):
        calls.append(1)
        return len(b), bytes(x ^ 0x5A for x in b)

    m.set_algorithm("IsEven", lambda hk_a: hk_a % 2 == 0)
    m.set_algorithm("MinMax",
                    lambda hk_a, hk_c, ten: [min(hk_a, hk_c, number(ten)),
                                             max(hk_a, hk_c, number(ten))])
    m.set_algorithm("Bands", lambda a: int(a / 50))
    m.set_algorithm("Total", total)
    m.set_algorithm("Twice", lambda d, s, e: 2 * sum(d[s // 8:e // 8]))
    m.set_algorithm("Expand", lambda b: bytes(x for x in b for _ in "ab"))
    m.set_algorithm("Shrink", shrink)
    m.set_algorithm("Mask", lambda b: bytes(x ^ 0x5A for x in b))
    m.set_algorithm("Unmask", unmask)
    m.set_algorithm("Stuff",
                    lambda b: bytes([len(b)]) + b if len(b) < 256 else None)
    m.set_algorithm("Unstuff", unstuff)
    m.set_algorithm("MsFrom",
                    lambda b: (4, int.from_bytes(b[:4], "big") / 1000.0)
                    if len(b) >= 4 else None)
    m.set_algorithm(
        "MsTo", lambda s: None if ms(s) is None else ms(s).to_bytes(4, "big"))
    m.set_algorithm("VarFrom", var_from)
    m.set_algorithm("VarTo", var_to)
    m.set_algorithm("Descramble", lambda b: bytes(x ^ 0x55 for x in b))
    m.set_algorithm("Invert", lambda bit: bit ^ 1)
    m.set_algorithm("Unveil", lambda b, mask: bytes(x ^ int(mask) for x in b))
    m.set_algorithm("Turn", lambda bit, ones: bit ^ int(ones))


def assigned() -> Mission:
    """Reads the assigned demo mission, with the options
    tests/mission/demo-assigned.options gives, as the Makefile does.

    Returns:
        The mission.

    Raises:
        ValueError: If a line of the file isn't --resolve-open or
            --match-implementation and a value.
    """
    opts = {"--resolve-open": [], "--match-implementation": []}
    for line in (MISSION / "demo-assigned.options").read_text().splitlines():
        flag, _, value = line.partition(" ")
        if flag not in opts or not value:
            raise ValueError(f"demo-assigned.options: {line!r} is not "
                             "--resolve-open or --match-implementation and a "
                             "value")
        opts[flag].append(value)
    return Mission([(MISSION / "demo-assigned.xtce").read_bytes()],
                   resolve_open=opts["--resolve-open"],
                   match_implementation=opts["--match-implementation"])


def number(text: str) -> float:
    """Reads a derived value as the runtimes write it.

    Args:
        text: The value, such as ``1.5`` or ``INF``.

    Returns:
        The value.
    """
    return {"INF": math.inf, "-INF": -math.inf, "NAN": math.nan}.get(
        text, None) or float(text)



def levels(text: str) -> list:
    """Gives the levels of alarms as the packet tools describe them.

    Args:
        text: ``name=level`` for each alarm, separated by ``, ``.

    Returns:
        Each level, in order.
    """
    return [x.rsplit("=", 1)[1] for x in text.split(", ") if x]

class DynamicTest(unittest.TestCase):
    """The run-time codec, through Python."""

    def test_dynamic_allocations_is_keyword_only(self):
        doc = (MISSION / "demo.xtce").read_bytes()
        m = Mission([doc], resolve_open=DEMO_READINGS, dynamic_allocations=True)
        self.assertIsNotNone(m.top)
        with self.assertRaises(TypeError):
            Mission([doc], None, True)

    def test_a_str_for_an_integer_is_the_wrong_kind(self):
        # A str given for an integer slot was once taken for an int too
        # wide for 128 bits, and raised AttributeError (no bit_length).
        doc = (MISSION / "demo.xtce").read_bytes()
        m = Mission([doc], resolve_open=DEMO_READINGS)
        seq = m.parameter(m.top, "/Demo/SeqCount")
        with self.assertRaisesRegex(TypeError, " value$"):
            m.store().set(seq, "x")

    def test_utf16_reads_as_utf8(self):
        # Bytes in UTF-16, and a str whose declaration names UTF-16, read
        # as the same mission as the UTF-8 bytes.
        text = (MISSION / "demo.xtce").read_text()
        want = Mission([text.encode()], resolve_open=DEMO_READINGS).digest()
        utf16 = text.replace('encoding="UTF-8"', 'encoding="UTF-16"', 1)
        for doc in (utf16.encode("utf-16"), utf16):
            with self.subTest(kind=type(doc).__name__):
                self.assertEqual(
                    Mission([doc], resolve_open=DEMO_READINGS).digest(), want)

    def test_a_leap_seconds_list(self):
        # The published list reads; one whose hash doesn't match its data
        # is refused, saying so.
        doc = (MISSION / "demo.xtce").read_bytes()
        published = (MISSION.parent / "leap-seconds.list").read_text()
        Mission([doc], resolve_open=DEMO_READINGS, leap_seconds=published)
        with self.assertRaisesRegex(ValueError, "hash doesn't match"):
            Mission([doc], resolve_open=DEMO_READINGS,
                    leap_seconds=published.replace("3692217600      37",
                                                   "3692217600      38"))

    def test_the_schema_is_looked_for_first_in_schema_dir(self):
        # A schema there that isn't one libxml2 can use is refused, which
        # shows that it was the one looked at; a directory without one
        # leaves the schema to be found where it is otherwise.
        import tempfile
        doc = (MISSION / "demo.xtce").read_bytes()
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "xtce-1.3.xsd").write_text("<html>Not found")
            with self.assertRaisesRegex(ValueError, "download it again"):
                Mission([doc], resolve_open=DEMO_READINGS, schema_dir=d)
            Mission([doc], resolve_open=DEMO_READINGS,
                    schema_dir=str(Path(d) / "none"))

    def test_a_document_the_schema_refuses_is_refused(self):
        # The check against the XTCE 1.3 schema comes before reading, and
        # says where the document breaks it.
        doc = re.sub(r'sizeInBits="\d+"', 'sizeInBits="0"',
                     (MISSION / "demo.xtce").read_text(), count=1)
        with self.assertRaises(ValueError) as e:
            Mission([doc], resolve_open=DEMO_READINGS)
        self.assertIn("less than 1", str(e.exception))
        self.assertIsNotNone(e.exception.line)

    def test_a_name_is_looked_up_as_name_scope_says(self):
        # X is in /Sat; it is looked up by its name from /Sat/Sub, as
        # --resolve-open name-scope says (contradictory 29).
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="U8" signed="false">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
               b'<Parameter name="X" parameterTypeRef="U8"/></ParameterSet>'
               b'</TelemetryMetaData><SpaceSystem name="Sub"/></SpaceSystem>')
        m = Mission([doc], resolve_open=["name-scope:upward"])
        sub = m.space_system(m.top, "Sat/Sub")
        self.assertEqual(m.path_of(m.parameter(sub, "X")), "/Sat/X")
        m = Mission([doc])
        sub = m.space_system(m.top, "Sat/Sub")
        with self.assertRaisesRegex(LookupError,
                                    "it names /Sat/X in an enclosing "
                                    "SpaceSystem.*resolve_open="
                                    r'\["name-scope:reject"\] rejects it'):
            m.parameter(sub, "X")
        m = Mission([doc], resolve_open=["name-scope:local"])
        sub = m.space_system(m.top, "Sat/Sub")
        with self.assertRaisesRegex(LookupError,
                                    "^no parameter X: looked for /Sat/Sub/X$"):
            m.parameter(sub, "X")

    def test_a_path_is_looked_up_as_path_scope_says(self):
        # X is in /Sat/Sub; the relative path Sub/X, looked up from
        # /Sat/Sub/Deep, names nothing from there, and is looked for from
        # each enclosing SpaceSystem in turn by default, as --resolve-open
        # path-scope:upward says (undefined 91).
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="U8" signed="false">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b"</IntegerParameterType></ParameterTypeSet>"
               b'</TelemetryMetaData><SpaceSystem name="Sub">'
               b"<TelemetryMetaData><ParameterSet>"
               b'<Parameter name="X" parameterTypeRef="../U8"/>'
               b"</ParameterSet></TelemetryMetaData>"
               b'<SpaceSystem name="Deep"/></SpaceSystem></SpaceSystem>')
        for readings in ([], ["path-scope:upward"]):
            with self.subTest(readings=readings):
                m = Mission([doc], resolve_open=readings)
                deep = m.space_system(m.top, "Sat/Sub/Deep")
                self.assertEqual(m.path_of(m.parameter(deep, "Sub/X")),
                                 "/Sat/Sub/X")
        m = Mission([doc], resolve_open=["path-scope:reject"])
        deep = m.space_system(m.top, "Sat/Sub/Deep")
        with self.assertRaisesRegex(LookupError,
                                    "it names /Sat/Sub/X.*resolve_open="
                                    r'\["path-scope:reject"\] rejects it'):
            m.parameter(deep, "Sub/X")
        m = Mission([doc], resolve_open=["path-scope:exact"])
        deep = m.space_system(m.top, "Sat/Sub/Deep")
        with self.assertRaisesRegex(LookupError,
                                    "^no parameter Sub/X: looked for "
                                    "/Sat/Sub/Deep/Sub/X$"):
            m.parameter(deep, "Sub/X")

    def test_a_raw_value_outside_its_range_is_refused_unless_skipped(self):
        # X is valid from 0 to 100 in an 8-bit encoding: raw 127 is refused
        # by default, and packed as it is once the check is skipped; raw
        # 256, which the encoding doesn't hold, is refused either way.
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="I" signed="true">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b'<ValidRange minInclusive="0" maxInclusive="100"/>'
               b"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
               b'<Parameter name="X" parameterTypeRef="I"/></ParameterSet>'
               b'<ContainerSet><SequenceContainer name="P"><EntryList>'
               b'<ParameterRefEntry parameterRef="X"/></EntryList>'
               b"</SequenceContainer></ContainerSet>"
               b"</TelemetryMetaData></SpaceSystem>")
        m = Mission([doc], resolve_open=["valid-range:runtime-error"])
        x = m.parameter(m.top, "/Sat/X")
        p = m.container(m.top, "/Sat/P")
        store = m.store()
        self.assertFalse(store.skips_raw_range_check())
        with self.assertRaises(SetError):
            store.set_raw(x, 127)
        store.set_raw(x, 100)
        self.assertEqual(m.pack(p, store), bytes([100]))
        store.skip_raw_range_check(True)
        self.assertTrue(store.skips_raw_range_check())
        store.set_raw(x, 127)
        self.assertEqual(m.pack(p, store), bytes([127]))
        store.skip_raw_range_check(False)
        with self.assertRaisesRegex(PacketError, "OutOfRange|range"):
            m.pack(p, store)
        for skip in (False, True):
            store.skip_raw_range_check(skip)
            with self.assertRaisesRegex(SetError, "more than its encoding"):
                store.set_raw(x, 256)


    def test_a_float_in_an_integer_encoding_has_an_integer_raw_value(self):
        # A float type in an 8-bit unsigned integer encoding without a
        # calibrator: its raw value is the integer the encoding holds,
        # whether unpacked or set, as the Rust store gives it; a value the
        # encoding can't hold is refused when it is set.
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<FloatParameterType name="F">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b"</FloatParameterType></ParameterTypeSet><ParameterSet>"
               b'<Parameter name="X" parameterTypeRef="F"/></ParameterSet>'
               b'<ContainerSet><SequenceContainer name="P"><EntryList>'
               b'<ParameterRefEntry parameterRef="X"/></EntryList>'
               b"</SequenceContainer></ContainerSet>"
               b"</TelemetryMetaData></SpaceSystem>")
        # How a float is rounded to the integer is open (undefined 14).
        m = Mission([doc], resolve_open=["calibrated-rounding:half-up"])
        x = m.parameter(m.top, "/Sat/X")
        p = m.container(m.top, "/Sat/P")
        store = m.store()
        store.set(x, 42.0)
        raw = store.get_raw(x)
        self.assertEqual((type(raw), raw), (int, 42))
        self.assertEqual(store.get(x), 42.0)
        self.assertEqual(m.pack(p, store), bytes([42]))
        with self.assertRaisesRegex(SetError, "256 is more than its encoding"):
            store.set(x, 256.0)

    def test_a_parameter_held_twice_fails_at_commit(self):
        # Contradictory 28: under instance-zero:reject, the default,
        # committing a packet that holds two values of X fails, naming X
        # and leaving the store as it was; instance-zero:last keeps the
        # last (the user, 2026-12-27).
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="U8" signed="false">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
               b'<Parameter name="X" parameterTypeRef="U8"/></ParameterSet>'
               b'<ContainerSet><SequenceContainer name="P"><EntryList>'
               b'<ParameterRefEntry parameterRef="X"/>'
               b'<ParameterRefEntry parameterRef="X"/></EntryList>'
               b"</SequenceContainer></ContainerSet>"
               b"</TelemetryMetaData></SpaceSystem>")
        m = Mission([doc])
        x = m.parameter(m.top, "/Sat/X")
        p = m.container(m.top, "/Sat/P")
        store = m.store()
        scratch = m.scratch()
        m.unpack(p, bytes([1, 2]), scratch)
        with self.assertRaisesRegex(
                SetError, r"^/Sat/X: the packet holds more than one value"):
            store.commit(scratch)
        self.assertIsNone(store.get(x))
        m = Mission([doc], resolve_open=["instance-zero:last"])
        x = m.parameter(m.top, "/Sat/X")
        p = m.container(m.top, "/Sat/P")
        store = m.store()
        scratch = m.scratch()
        m.unpack(p, bytes([1, 2]), scratch)
        store.commit(scratch)
        self.assertEqual(store.get(x), 2)

    def test_a_calibrated_value_set_has_no_raw_value_until_unpacked(self):
        # A float type with a calibrator, 2x + 1, in an 8-bit unsigned
        # integer encoding: once set, its raw value is NOT_YET_ENCODED, as the
        # Rust store's is RawValue::NotYetEncoded and the C one's
        # XTCE_DYN_RAW_NOT_YET_ENCODED, not its engineering value; once a packet
        # holding it is unpacked, it is the integer the packet held.
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<FloatParameterType name="F">'
               b'<IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>'
               b"<PolynomialCalibrator>" b'<Term coefficient="1" exponent="0"/>'
               b'<Term coefficient="2" exponent="1"/>'
               b"</PolynomialCalibrator></DefaultCalibrator>"
               b"</IntegerDataEncoding></FloatParameterType>"
               b"</ParameterTypeSet><ParameterSet>"
               b'<Parameter name="X" parameterTypeRef="F"/></ParameterSet>'
               b'<ContainerSet><SequenceContainer name="P"><EntryList>'
               b'<ParameterRefEntry parameterRef="X"/></EntryList>'
               b"</SequenceContainer></ContainerSet>"
               b"</TelemetryMetaData></SpaceSystem>")
        # Packing X's engineering value inverts its calibrator (undefined
        # 158).
        m = Mission([doc],
                    resolve_open=["all:tcsxtce-0", "calibrator-inverse:invert"])
        x = m.parameter(m.top, "/Sat/X")
        p = m.container(m.top, "/Sat/P")
        store = m.store()
        self.assertIsNone(store.get_raw(x))
        store.set(x, 7.0)
        self.assertIs(store.get_raw(x), NOT_YET_ENCODED)
        self.assertFalse(NOT_YET_ENCODED)
        self.assertEqual(repr(NOT_YET_ENCODED), "NOT_YET_ENCODED")
        packet = m.pack(p, store)
        self.assertEqual(packet, bytes([3]))
        scratch = m.scratch()
        m.unpack(p, packet, scratch)
        store.commit(scratch)
        raw = store.get_raw(x)
        self.assertEqual((type(raw), raw), (int, 3))

    def test_raw_no_encoding_readings(self):
        """Reads a raw comparison (useCalibratedValue="false") of a local
        parameter whose type has no data encoding under each reading of
        --resolve-open raw-no-encoding (incomplete 31): refused by
        default; under calibrated-as-raw, the comparison reads the
        calibrated value, as the Rust and C codecs give it."""
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="C" signed="false"'
               b' sizeInBits="8"/></ParameterTypeSet><ParameterSet>'
               b'<Parameter name="N" parameterTypeRef="C">'
               b'<ParameterProperties dataSource="local"/></Parameter>'
               b"</ParameterSet></TelemetryMetaData><CommandMetaData>"
               b'<MetaCommandSet><MetaCommand name="Cmd">'
               b'<CommandContainer name="CmdC"><EntryList/>'
               b"</CommandContainer><VerifierSet>"
               b'<CompleteVerifier name="Done">'
               b'<Comparison parameterRef="N" value="6"'
               b' useCalibratedValue="false"/>'
               b'<CheckWindow timeToStartChecking="PT0S" '
               b'timeToStopChecking="PT10S"/>'
               b"</CompleteVerifier></VerifierSet></MetaCommand>"
               b"</MetaCommandSet></CommandMetaData></SpaceSystem>")
        with self.assertRaisesRegex(ValueError, "raw-no-encoding:reject"):
            Mission([doc])
        m = Mission([doc], resolve_open=["raw-no-encoding:calibrated-as-raw"])
        v = m.verifiers(m.meta_command(m.top, "/Sat/Cmd"))
        self.assertEqual(v[0]["condition"],
                         {"kind": "compare", "left": param("N"), "op": "==",
                          "right": {"kind": "value", "value": "6"}})

    def test_check_encode_computes_the_check(self):
        """Packs P, whose XOR's field is K, with K unset and set
        (undefined 93): encoding always computes K, as XTCE says the field
        holds the check computed, so K unset is computed, K set to the
        XOR is taken, and K set to another value is refused."""
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="U8" signed="false">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
               b'<Parameter name="A" parameterTypeRef="U8"/>'
               b'<Parameter name="K" parameterTypeRef="U8"/></ParameterSet>'
               b'<ContainerSet><SequenceContainer name="P"><BinaryEncoding>'
               b'<ErrorDetectCorrect><XOR parameterRef="K"/>'
               b"</ErrorDetectCorrect></BinaryEncoding><EntryList>"
               b'<ParameterRefEntry parameterRef="A"/>'
               b'<ParameterRefEntry parameterRef="K"/></EntryList>'
               b"</SequenceContainer></ContainerSet>"
               b"</TelemetryMetaData></SpaceSystem>")
        both = bytes([0x5a, 0x5a])
        m = Mission([doc])
        p = m.container(m.top, "/Sat/P")
        store = m.store()
        store.set(m.parameter(m.top, "/Sat/A"), 0x5a)
        self.assertEqual(m.pack(p, store), both)
        store.set(m.parameter(m.top, "/Sat/K"), 0x5a)
        self.assertEqual(m.pack(p, store), both)
        store.set(m.parameter(m.top, "/Sat/K"), 0x11)
        with self.assertRaisesRegex(PacketError, "^/Sat/K is set"):
            m.pack(p, store)

    def test_restriction_encode_readings(self):
        """Packs Hk, whose base's RestrictionCriteria fixes Apid at 5,
        with Apid unset under each reading of --resolve-open
        restriction-encode (incomplete 7): fill-missing packs 5, and
        reject, the default, and must-give refuse it; Apid set to 5 packs
        under every reading."""
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="U8" signed="false">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
               b'<Parameter name="Apid" parameterTypeRef="U8"/>'
               b'<Parameter name="V" parameterTypeRef="U8"/></ParameterSet>'
               b"<ContainerSet>"
               b'<SequenceContainer name="Header" abstract="true">'
               b'<EntryList><ParameterRefEntry parameterRef="Apid"/>'
               b"</EntryList></SequenceContainer>"
               b'<SequenceContainer name="Hk"><EntryList>'
               b'<ParameterRefEntry parameterRef="V"/></EntryList>'
               b'<BaseContainer containerRef="Header"><RestrictionCriteria>'
               b'<Comparison parameterRef="Apid" value="5"/>'
               b"</RestrictionCriteria></BaseContainer></SequenceContainer>"
               b"</ContainerSet></TelemetryMetaData></SpaceSystem>")
        for readings, fills in (([], False),
                                (["restriction-encode:fill-missing"], True),
                                (["restriction-encode:must-give"], False),
                                (["restriction-encode:reject"], False)):
            with self.subTest(readings=readings):
                m = Mission([doc], resolve_open=readings)
                hk = m.container(m.top, "/Sat/Hk")
                store = m.store()
                store.set(m.parameter(m.top, "/Sat/V"), 9)
                if fills:
                    self.assertEqual(m.pack(hk, store), bytes([5, 9]))
                else:
                    with self.assertRaisesRegex(
                            PacketError, "^/Sat/Apid isn't set") as caught:
                        m.pack(hk, store)
                    # Settings as a Python program writes them.
                    text = str(caught.exception)
                    self.assertIn(
                        'resolve_open=["restriction-encode:fill-missing"]',
                        text)
                    self.assertNotIn("Resolutions::parse", text)
                    self.assertNotIn("--resolve-open", text)
                store.set(m.parameter(m.top, "/Sat/Apid"), 5)
                self.assertEqual(m.pack(hk, store), bytes([5, 9]))
    def test_a_value_outside_its_type_is_refused_when_set(self):
        # X is unsigned, calibrated through y = x - 10: -1 would be raw 9,
        # which decodes to another value. Y is an uncalibrated 8-bit one.
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<IntegerParameterType name="I" signed="false"'
               b' sizeInBits="8"><IntegerDataEncoding sizeInBits="8">'
               b"<DefaultCalibrator><PolynomialCalibrator>"
               b'<Term coefficient="-10" exponent="0"/>'
               b'<Term coefficient="1" exponent="1"/>'
               b"</PolynomialCalibrator></DefaultCalibrator>"
               b"</IntegerDataEncoding></IntegerParameterType>"
               b'<IntegerParameterType name="U8" signed="false">'
               b'<IntegerDataEncoding sizeInBits="8"/>'
               b"</IntegerParameterType>" b"</ParameterTypeSet><ParameterSet>"
               b'<Parameter name="X" parameterTypeRef="I"/>'
               b'<Parameter name="Y" parameterTypeRef="U8"/></ParameterSet>'
               b"</TelemetryMetaData></SpaceSystem>")
        m = Mission([doc], resolve_open=["calibrated-rounding:half-up"])
        x = m.parameter(m.top, "/Sat/X")
        store = m.store()
        with self.assertRaisesRegex(SetError,
                                    r"^/Sat/X: -1 is negative, but its type "
                                    r"is unsigned: an unsigned 8-bit "
                                    r'integer \(sizeInBits="8" '
                                    r'signed="false"\) holds 0 to 255'):
            store.set(x, -1)
        store.set(x, 0)
        self.assertEqual(store.get(x), 0)
        # X's raw value is checked against its encoding when it is set.
        with self.assertRaisesRegex(SetError,
                                    r"^/Sat/X: 256 is more than its encoding "
                                    r"holds: .* holds 0 to 255"):
            store.set_raw(x, 256)
        with self.assertRaisesRegex(SetError,
                                    r"^/Sat/X: -1 is negative, but its "
                                    r"encoding holds no negative values"):
            store.set_raw(x, -1)
        store.set_raw(x, 255)
        # Y's encoding holds 0 to 255: 300 is refused when it is set, not
        # only when it is packed.
        y = m.parameter(m.top, "/Sat/Y")
        with self.assertRaisesRegex(SetError,
                                    r"^/Sat/Y: 300 is more than its encoding "
                                    r"holds: .* holds 0 to 255"):
            store.set(y, 300)

    def test_a_boolean_initial_value_under_boolean_value_string(self):
        # Under boolean-value:string (ambiguous 22) a boolean's value is
        # the text of its oneStringValue or zeroStringValue, and a store
        # starts with its type's initialValue as that text.
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<BooleanParameterType name="B" oneStringValue="true"'
               b' zeroStringValue="false" initialValue="false">'
               b'<IntegerDataEncoding sizeInBits="1"/>'
               b"</BooleanParameterType></ParameterTypeSet><ParameterSet>"
               b'<Parameter name="Flag" parameterTypeRef="B"/>'
               b"</ParameterSet></TelemetryMetaData></SpaceSystem>")
        m = Mission([doc], resolve_open=["boolean-value:string"])
        flag = m.parameter(m.top, "/Sat/Flag")
        store = m.store()
        self.assertEqual(store.get(flag), "false")
        store.set(flag, "true")
        self.assertEqual(store.get(flag), "true")
        # It takes the text, not a bool.
        with self.assertRaisesRegex(TypeError, "^a string value$"):
            store.set(flag, True)

    def test_polynomial_terms_of_one_exponent(self):
        # Contradictory 86: X is 2 + 1x + 3x, two terms of exponent 1.
        # Each Term is a term of the polynomial, so the terms add: 2 + 4x,
        # with no option; match_implementation polynomial-terms:yamcs
        # gives 2 + 3x, a later term replacing an earlier one, as Yamcs
        # does. A lone term of exponent 2 is read by its exponent under
        # each.
        def doc(terms):
            """Builds a document whose container P holds X, of type T.

            Args:
                terms: T's PolynomialCalibrator's Term elements.

            Returns:
                The document.
            """
            return (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/'
                    b'20250214" name="Sat"><TelemetryMetaData>'
                    b'<ParameterTypeSet><FloatParameterType name="T">'
                    b'<IntegerDataEncoding sizeInBits="8">'
                    b"<DefaultCalibrator><PolynomialCalibrator>%s"
                    b"</PolynomialCalibrator></DefaultCalibrator>"
                    b"</IntegerDataEncoding></FloatParameterType>"
                    b"</ParameterTypeSet><ParameterSet>"
                    b'<Parameter name="X" parameterTypeRef="T"/>'
                    b"</ParameterSet><ContainerSet>"
                    b'<SequenceContainer name="P"><EntryList>'
                    b'<ParameterRefEntry parameterRef="X"/></EntryList>'
                    b"</SequenceContainer></ContainerSet>"
                    b"</TelemetryMetaData></SpaceSystem>" % terms)

        def decoded(text, match):
            """Decodes a packet of raw value 2 with the run-time codec.

            Args:
                text:  The document.
                match: The --match-implementation values.

            Returns:
                X's value.
            """
            # Encoding X rounds the inverse to an integer (undefined 14),
            # and a square is computed by libm's pow (undefined 22).
            m = Mission([text],
                        resolve_open=["calibrated-rounding:half-up",
                                      "calibration-precision:libm"],
                        match_implementation=match)
            scratch, store = m.scratch(), m.store()
            m.unpack(m.container(m.top, "/Sat/P"), bytes([2]), scratch)
            store.commit(scratch)
            return store.get(m.parameter(m.top, "/Sat/X"))

        twice = doc(b'<Term coefficient="1" exponent="1"/>'
                    b'<Term coefficient="2" exponent="0"/>'
                    b'<Term coefficient="3" exponent="1"/>')
        self.assertEqual(decoded(twice, []), 10.0)
        self.assertEqual(decoded(twice, ["polynomial-terms:yamcs"]), 8.0)
        square = doc(b'<Term coefficient="0.5" exponent="2"/>')
        for match in ([], ["polynomial-terms:yamcs"]):
            self.assertEqual(decoded(square, match), 2.0)

    def test_a_sync_pattern_longer_than_its_length(self):
        # Contradictory 43: 1ACFFC1D with a patternLengthInBits of 8.
        # Refused by default; truncated from the left, it is 1D, which
        # starts each 16-bit frame; the stream gives the third frame only
        # once more data comes.
        text = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/'
                b'20250214" name="Sat"><TelemetryMetaData>'
                b'<ParameterTypeSet><IntegerParameterType name="U8" '
                b'signed="false"><IntegerDataEncoding sizeInBits="8"/>'
                b"</IntegerParameterType></ParameterTypeSet>"
                b'<ParameterSet><Parameter name="A" parameterTypeRef="U8"/>'
                b"</ParameterSet><ContainerSet>"
                b'<SequenceContainer name="F"><EntryList>'
                b'<ParameterRefEntry parameterRef="A"/></EntryList>'
                b"</SequenceContainer></ContainerSet><StreamSet>"
                b'<FixedFrameStream name="S" frameLengthInBits="16">'
                b'<ContainerRef containerRef="F"/>'
                b'<SyncStrategy verifyToLockGoodFrames="0">'
                b'<SyncPattern pattern="1ACFFC1D" patternLengthInBits="8"/>'
                b"</SyncStrategy></FixedFrameStream></StreamSet>"
                b"</TelemetryMetaData></SpaceSystem>")
        m = Mission([text])
        frames = m.stream("/Sat/S").push(bytes.fromhex("1d011d021d03"))
        self.assertEqual([f.hex() for f in frames], ["1d01", "1d02"])

    def test_a_crc_with_reflect_data(self):
        # Ambiguous 11: refused by default; reflect-bits takes 01 as 80,
        # whose CRC-8 (polynomial 07) is 89, where unreflected it is 07.
        text = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/'
                b'20250214" name="Sat"><TelemetryMetaData>'
                b'<ParameterTypeSet><IntegerParameterType name="U8" '
                b'signed="false"><IntegerDataEncoding sizeInBits="8"/>'
                b"</IntegerParameterType></ParameterTypeSet>"
                b'<ParameterSet><Parameter name="A" parameterTypeRef="U8"/>'
                b'<Parameter name="K" parameterTypeRef="U8"/>'
                b"</ParameterSet><ContainerSet>"
                b'<SequenceContainer name="P"><BinaryEncoding>'
                b'<ErrorDetectCorrect><CRC width="8" parameterRef="K" '
                b'reflectData="true"><Polynomial>07</Polynomial></CRC>'
                b"</ErrorDetectCorrect></BinaryEncoding><EntryList>"
                b'<ParameterRefEntry parameterRef="A"/>'
                b'<ParameterRefEntry parameterRef="K"/></EntryList>'
                b"</SequenceContainer></ContainerSet>"
                b"</TelemetryMetaData></SpaceSystem>")
        with self.assertRaisesRegex(ValueError,
                                    r"(?s)unsupported XTCE constructs:.*"
                                    r"\(ambiguous 11\).*data-reflect"):
            Mission([text])
        m = Mission([text], resolve_open=["data-reflect:reflect-bits"])
        scratch, store = m.scratch(), m.store()
        m.unpack(m.container(m.top, "/Sat/P"), bytes([1, 0x89]), scratch)
        store.commit(scratch)
        self.assertEqual(store.get(m.parameter(m.top, "/Sat/K")), 0x89)
        with self.assertRaises(PacketError):
            m.unpack(m.container(m.top, "/Sat/P"), bytes([1, 0x07]),
                     m.scratch())

    def test_a_custom_alarm(self):
        # Undefined 42: a CustomAlarm's algorithm returns a boolean, with
        # no level for true. Refused by default; hook-level has the
        # application's hook give the level.
        text = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/'
                b'20250214" name="Sat"><TelemetryMetaData>'
                b'<ParameterTypeSet><IntegerParameterType name="T" '
                b'signed="false"><IntegerDataEncoding sizeInBits="8"/>'
                b"<DefaultAlarm><CustomAlarm>"
                b'<InputAlgorithm name="Level"><InputSet>'
                b'<InputParameterInstanceRef parameterRef="X" '
                b'inputName="x"/></InputSet></InputAlgorithm>'
                b"</CustomAlarm></DefaultAlarm></IntegerParameterType>"
                b'</ParameterTypeSet><ParameterSet><Parameter name="X" '
                b'parameterTypeRef="T"/></ParameterSet><ContainerSet>'
                b'<SequenceContainer name="P"><EntryList>'
                b'<ParameterRefEntry parameterRef="X"/></EntryList>'
                b"</SequenceContainer></ContainerSet>"
                b"</TelemetryMetaData></SpaceSystem>")
        with self.assertRaisesRegex(ValueError,
                                    r"(?s)unsupported XTCE constructs:.*"
                                    r"\(undefined 42\).*"
                                    r"custom-alarm-level"):
            Mission([text])
        Mission([text], resolve_open=["custom-alarm-level:hook-level"])

    def test_a_raising_custom_alarm_leaves_the_monitor_as_it_was(self):
        # W is in alarm only after two samples in a row are over 50. A
        # call whose custom alarm Level raises must leave the monitor as
        # it was: W's sample in it isn't counted, so the next call is
        # W's first violation, as on a monitor that never saw it, not
        # its second.
        text = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/'
                b'20250214" name="Sat"><TelemetryMetaData>'
                b'<ParameterTypeSet><IntegerParameterType name="T" '
                b'signed="false"><IntegerDataEncoding sizeInBits="8"/>'
                b"<DefaultAlarm><CustomAlarm>"
                b'<InputAlgorithm name="Level"><InputSet>'
                b'<InputParameterInstanceRef parameterRef="X" '
                b'inputName="x"/></InputSet></InputAlgorithm>'
                b"</CustomAlarm></DefaultAlarm></IntegerParameterType>"
                b'<IntegerParameterType name="U" signed="false">'
                b'<IntegerDataEncoding sizeInBits="8"/>'
                b'<DefaultAlarm minViolations="2" minConformance="1">'
                b'<StaticAlarmRanges rangeForm="outside">'
                b'<WarningRange maxInclusive="50"/></StaticAlarmRanges>'
                b"</DefaultAlarm></IntegerParameterType>"
                b'</ParameterTypeSet><ParameterSet><Parameter name="X" '
                b'parameterTypeRef="T"/><Parameter name="W" '
                b'parameterTypeRef="U"/></ParameterSet><ContainerSet>'
                b'<SequenceContainer name="P"><EntryList>'
                b'<ParameterRefEntry parameterRef="X"/>'
                b'<ParameterRefEntry parameterRef="W"/></EntryList>'
                b"</SequenceContainer></ContainerSet>"
                b"</TelemetryMetaData></SpaceSystem>")
        m = Mission([text], resolve_open=["custom-alarm-level:hook-level"])
        raising = [True]

        class Refused(Exception):
            pass

        def level(x):
            """Gives X's level, 0, or raises while ``raising`` says so.

            Args:
                x: X's value.

            Returns:
                The level.
            """
            if raising[0]:
                raise Refused(x)
            return 0

        m.set_algorithm("Level", level)
        p = m.container(m.top, "/Sat/P")
        scratch = m.scratch()
        m.unpack(p, bytes([1, 99]), scratch)
        monitor, fresh = m.monitor(), m.monitor()
        with self.assertRaises(Refused):
            m.monitor_alarms(scratch, monitor, 0.0)
        raising[0] = False
        self.assertEqual(m.monitor_alarms(scratch, monitor, 1.0),
                         m.monitor_alarms(scratch, fresh, 1.0))

    def test_a_crc_with_little_endian_data(self):
        # Incomplete 23, on tests/mission/little-endian-crc.xtce, whose
        # packets rust/tests/little_endian_crc.rs works out.
        text = (MISSION / "little-endian-crc.xtce").read_bytes()
        with self.assertRaisesRegex(
                ValueError, r"(?s)\(incomplete 23\).*" r"data-reflect-word"):
            Mission([text],
                    resolve_open=["data-reflect:little-endian",
                                  "crc-init:direct-register"])
        with self.assertRaisesRegex(ValueError, r"(?s)data-reflect-direction"):
            Mission([text],
                    resolve_open=["data-reflect:little-endian",
                                  "data-reflect-word:crc-width",
                                  "data-reflect-tail:pad-front",
                                  "check-span:to-field",
                                  "crc-init:direct-register"])
        with self.assertRaisesRegex(ValueError, r"(?s)data-reflect-tail"):
            Mission([text],
                    resolve_open=["data-reflect:little-endian",
                                  "data-reflect-word:crc-width",
                                  "data-reflect-direction:independent",
                                  "check-span:to-field",
                                  "crc-init:direct-register"])
        common = ["data-reflect:little-endian", "check-span:to-field",
                  "data-reflect-direction:independent",
                  "crc-init:direct-register"]
        for word, tail, odd, bits in [
                ("crc-width", "pad-front", "313233e712", "315f70"),
                ("crc-width", "pad-back", "313233b1e4", "3155b0"),
                ("whole-data", "leave", "31323315ec", "315540")]:
            m = Mission([text],
                        resolve_open=common
                        + ["data-reflect-word:" + word,
                           "data-reflect-tail:" + tail])
            for name, hex_ in [("Odd", odd), ("Bits", bits),
                               ("Dir", "313205aa")]:
                c = m.container(m.top, "/Le/" + name)
                data = bytes.fromhex(hex_)
                m.unpack(c, data, m.scratch())
                with self.assertRaisesRegex(PacketError, "does not match"):
                    m.unpack(c, bytes([data[0] ^ 1]) + data[1:], m.scratch())
        # Under the default data-reflect-tail:reject, data whose size
        # varies is refused when a packet leaves bits over.
        m = Mission([(MISSION / "little-endian-tail.xtce").read_bytes()],
                    resolve_open=["data-reflect:little-endian",
                                  "data-reflect-word:crc-width",
                                  "crc-init:direct-register"])
        c = m.container(m.top, "/Tail/Var")
        m.unpack(c, bytes.fromhex("014133d3"), m.scratch())
        with self.assertRaises(PacketError) as cm:
            m.unpack(c, bytes.fromhex("0241420000"), m.scratch())

        # A run-time message names settings as Python writes them.
        def spell(s: str) -> str:
            return f'resolve_open=["{s}"]'

        self.assertEqual(
            str(cm.exception),
            "the CRC in Sum16 takes its data in little-endian order, 16 bits "
            f"at a time ({spell('data-reflect:little-endian')}), but the data "
            "it covers is 24 bits long, not a whole number of 16-bit words, "
            f"and {spell('data-reflect-tail:reject')} refuses the bits left "
            "over (incomplete 23): see that the sizes in the packet are "
            "right, or take the bits left over with "
            f"{spell('data-reflect-tail:pad-front')}, "
            f"{spell('data-reflect-tail:pad-back')} or "
            f"{spell('data-reflect-tail:leave')}")

    def test_idle_pattern_readings(self):
        # A container with an idlePattern and bits no entry occupies (4 of
        # 8) is refused under idle-pattern:reject, its only reading, naming
        # the setting, under tcs-xtce 0's pin too: whole-container, which
        # ignored the pattern, is gone (contradictory 21).
        text = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/'
                b'20250214" name="Sat"><TelemetryMetaData>'
                b'<ParameterTypeSet><IntegerParameterType name="U4" '
                b'signed="false"><IntegerDataEncoding sizeInBits="4"/>'
                b"</IntegerParameterType></ParameterTypeSet><ParameterSet>"
                b'<Parameter name="A" parameterTypeRef="U4"/></ParameterSet>'
                b'<ContainerSet><SequenceContainer name="P" '
                b'idlePattern="0xAA"><EntryList><ParameterRefEntry '
                b'parameterRef="A"/></EntryList></SequenceContainer>'
                b"</ContainerSet></TelemetryMetaData></SpaceSystem>")
        with self.assertRaisesRegex(ValueError,
                                    r'idle-pattern:reject"\] rejects it'):
            Mission([text],
                    resolve_open=["all:tcsxtce-0", "idle-pattern:reject"])
        with self.assertRaisesRegex(ValueError, "idle-pattern"):
            Mission([text], resolve_open=["all:tcsxtce-0"])
        with self.assertRaisesRegex(ValueError, "whole-container"):
            Mission([text], resolve_open=["idle-pattern:whole-container"])

    def test_a_times_raw_value_is_its_count(self):
        # At is scaled by 0.5 and offset by 10, For is plain seconds: each
        # one's raw value is the count the packet held, not its seconds.
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ParameterTypeSet>'
               b'<AbsoluteTimeParameterType name="Stamp">'
               b'<Encoding scale="0.5" offset="10">'
               b'<IntegerDataEncoding sizeInBits="16"/></Encoding>'
               b"<ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>"
               b"</AbsoluteTimeParameterType>"
               b'<RelativeTimeParameterType name="Span"><Encoding>'
               b'<IntegerDataEncoding sizeInBits="16"/></Encoding>'
               b"</RelativeTimeParameterType></ParameterTypeSet>"
               b'<ParameterSet><Parameter name="At" parameterTypeRef="Stamp"/>'
               b'<Parameter name="For" parameterTypeRef="Span"/>'
               b'</ParameterSet><ContainerSet><SequenceContainer name="P">'
               b'<EntryList><ParameterRefEntry parameterRef="At"/>'
               b'<ParameterRefEntry parameterRef="For"/></EntryList>'
               b"</SequenceContainer></ContainerSet>"
               b"</TelemetryMetaData></SpaceSystem>")
        m = Mission([doc], resolve_open=["all:tcsxtce-0"])
        node = m.container(m.top, "/Sat/P")
        at = m.parameter(m.top, "/Sat/At")
        for_ = m.parameter(m.top, "/Sat/For")
        packet = bytes([0, 4, 0, 7])
        scratch, store = m.scratch(), m.store()
        m.unpack(node, packet, scratch)
        store.commit(scratch)
        for slot, count, seconds in ((at, 4, 12.0), (for_, 7, 7.0)):
            raw = store.get_raw(slot)
            self.assertIsInstance(raw, int)
            self.assertEqual(raw, count)
            self.assertEqual(store.get(slot), seconds)
        store = m.store()
        store.set_raw(at, 4)
        store.set_raw(for_, 7)
        self.assertEqual(m.pack(node, store), packet)

    def test_an_issue_says_where_it_is(self):
        """A parameterTypeRef that names nothing is an issue, since the
        schema's appinfo on Parameter requires the type to exist."""
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat">\n'
               b"<TelemetryMetaData><ParameterSet>\n"
               b'  <Parameter name="P" parameterTypeRef="Nope"/>\n'
               b"</ParameterSet></TelemetryMetaData></SpaceSystem>\n")
        with self.assertRaisesRegex(InvalidError,
                                    "document 1: 3:3: unresolved parameter "
                                    "type reference .Nope."):
            Mission([doc])

    def test_a_reference_no_rule_requires_is_unsupported(self):
        """A parameterRef that names nothing is valid XTCE, as no
        validation rule requires the parameter to exist: it is refused as
        unsupported, a ValueError that is no InvalidError, saying where it
        is."""
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat">\n'
               b"<TelemetryMetaData><ContainerSet>\n"
               b'  <SequenceContainer name="P"><EntryList>\n'
               b'  <ParameterRefEntry parameterRef="Nope"/></EntryList>\n'
               b"  </SequenceContainer>\n"
               b"</ContainerSet></TelemetryMetaData></SpaceSystem>\n")
        with self.assertRaisesRegex(ValueError,
                                    "document 1: 3:3: /Sat/P: unresolved "
                                    "parameter reference .Nope.") as caught:
            Mission([doc])
        self.assertNotIsInstance(caught.exception, InvalidError)

    def test_a_packet_is_recognised_from_a_base_that_is_not_abstract(self):
        """Header, not abstract, holds an 8-bit kind; Body, derived from it
        where kind is 1, adds an 8-bit x. Under non-abstract-base:both,
        classify takes 01 aa as Body, which is Header too, and unpack as
        Header, the container it is given (ambiguous 24), where
        trailing-data:ignore-trailing leaves the byte after it; without it,
        the default refuses that byte (undefined 92), naming the settings
        as a Python program writes them."""
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData>'
               b'<ParameterTypeSet><IntegerParameterType name="U8"'
               b' signed="false"><IntegerDataEncoding sizeInBits="8"/>'
               b"</IntegerParameterType></ParameterTypeSet>"
               b'<ParameterSet><Parameter name="kind" parameterTypeRef="U8"/>'
               b'<Parameter name="x" parameterTypeRef="U8"/></ParameterSet>'
               b'<ContainerSet><SequenceContainer name="Header"><EntryList>'
               b'<ParameterRefEntry parameterRef="kind"/></EntryList>'
               b"</SequenceContainer>"
               b'<SequenceContainer name="Body"><EntryList>'
               b'<ParameterRefEntry parameterRef="x"/></EntryList>'
               b'<BaseContainer containerRef="Header"><RestrictionCriteria>'
               b'<Comparison parameterRef="kind" value="1"/>'
               b"</RestrictionCriteria></BaseContainer></SequenceContainer>"
               b"</ContainerSet></TelemetryMetaData></SpaceSystem>")
        # The byte after Header's is Body's x, which unpacking as Header
        # leaves (undefined 92).
        m = Mission([doc],
                    resolve_open=["non-abstract-base:both",
                                  "trailing-data:ignore-trailing"])
        header = m.container(m.top, "/Sat/Header")
        body = m.container(m.top, "/Sat/Body")
        scratch = m.scratch()
        self.assertEqual(m.unpack(header, b"\x01\xaa", scratch), header)
        got = m.classify(header, b"\x01\xaa", scratch)
        self.assertEqual(got, body)
        self.assertEqual(m.also(got), [header])
        self.assertEqual(m.also(header), [])
        # Without ignore-trailing, the default refuses the byte after
        # Header's, naming the settings as a Python program writes them.
        m = Mission([doc], resolve_open=["non-abstract-base:both"])
        header = m.container(m.top, "/Sat/Header")
        with self.assertRaisesRegex(PacketError, "go on after") as caught:
            m.unpack(header, b"\x01\xaa", m.scratch())
        text = str(caught.exception)
        self.assertIn('resolve_open=["trailing-data:ignore-trailing"]', text)
        self.assertNotIn("Resolutions::parse", text)
        self.assertNotIn("--resolve-open", text)

    def test_an_abstract_container_refusal_names_no_setting(self):
        """Packing an abstract container is refused, and the message names
        no setting, as none packs it (contradictory 61)."""
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat"><TelemetryMetaData><ContainerSet>'
               b'<SequenceContainer name="A" abstract="true"><EntryList/>'
               b"</SequenceContainer>"
               b"</ContainerSet></TelemetryMetaData></SpaceSystem>")
        m = Mission([doc])
        a = m.container(m.top, "/Sat/A")
        with self.assertRaises(UnsupportedError) as caught:
            m.pack(a, m.store())
        text = str(caught.exception)
        self.assertIn("/Sat/A is abstract", text)
        self.assertIn("(contradictory 61", text)
        self.assertNotIn("abstract-packet", text)
        self.assertNotIn("Resolutions::parse", text)
        self.assertNotIn("--resolve-open", text)

    # Each mission of the readings of check-order (undefined 140),
    # auto-invert-count and auto-invert-lock-loss (ambiguous 114) and
    # message-match-layout (incomplete 21), the readings it is read with,
    # and None where it is read, or text its refusal holds.
    BATCH2 = [
        ("check-order.xtce", ["check-span:to-field", CRC_INIT],
         "undefined 140"),
        ("check-order.xtce",
         ["check-span:to-field", CRC_INIT, "check-order:document-order"],
         "check-order:document-order"),
        ("check-order.xtce",
         ["check-span:to-field", CRC_INIT, "check-order:field-order"], None),
        ("check-order.xtce",
         ["check-span:to-field", CRC_INIT, "check-order:as-received"], None),
        ("check-order-tail.xtce",
         ["check-span:exclude-field", CRC_INIT, "check-order:document-order"],
         None),
        ("check-order-tail.xtce",
         ["check-span:exclude-field", CRC_INIT, "check-order:field-order"],
         "check-span:exclude-field"),
        ("auto-invert.xtce",
         ["sync-check:consecutive", "auto-invert-lock-loss:keep"],
         "ambiguous 114"),
        ("auto-invert.xtce",
         ["sync-check:consecutive", "auto-invert-count:failed-verify"],
         "ambiguous 114"),
        ("auto-invert.xtce",
         ["sync-check:consecutive", "auto-invert-count:bits-searched",
          "auto-invert-lock-loss:keep"], None),
        ("auto-invert.xtce",
         ["sync-check:consecutive", "auto-invert-count:failed-verify",
          "auto-invert-lock-loss:revert"], None),
        ("message-match-layout.xtce", [], "incomplete 21"),
        ("message-match-layout.xtce", ["message-match-layout:shared-base"],
         "message-match-layout:each-candidate")]

    def test_batch2_readings_are_taken_or_refused(self):
        for name, readings, refusal in self.BATCH2:
            with self.subTest(name=name, readings=readings):
                doc = (MISSION / name).read_bytes()
                if refusal is None:
                    Mission([doc], resolve_open=readings)
                    continue
                with self.assertRaises(ValueError) as caught:
                    Mission([doc], resolve_open=readings)
                self.assertIn(refusal, str(caught.exception))

    def test_each_message_is_tested_in_its_own_container(self):
        # Under message-match-layout:each-candidate, messages whose
        # containers lay out the value compared each themselves are told
        # apart.
        doc = (MISSION / "message-match-layout.xtce").read_bytes()
        m = Mission([doc], resolve_open=["message-match-layout:each-candidate"])
        scratch = m.scratch()
        for container, data, want in [
                ("/Msg/Own/CX", b"\x01\x07", "/Msg/Own/OX"),
                ("/Msg/Own/CX", b"\x03\x07", "/Msg/Own/CX"),
                ("/Msg/Own/CY", b"\x07\x02", "/Msg/Own/OY"),
                ("/Msg/Shared/Hdr", b"\x02\x09", "/Msg/Shared/SB")]:
            got = m.classify(m.container(m.top, container), data, scratch)
            self.assertEqual(m.path_of(got), want)

    # Two parameters of types that don't exist, at lines 3 and 6: issues,
    # as the schema's appinfo on Parameter requires the type to exist.
    TWO_ISSUES = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
                  b' name="Sat">\n'
                  b"<TelemetryMetaData><ParameterSet>\n"
                  b'  <Parameter name="P" parameterTypeRef="Nope">\n'
                  b"  </Parameter>\n"
                  b"\n"
                  b'  <Parameter name="Q" parameterTypeRef="Gone">\n'
                  b"  </Parameter>\n"
                  b"</ParameterSet></TelemetryMetaData></SpaceSystem>\n")

    VALID_DOC = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/'
                 b'20250214" name="Sat"/>')

    def test_each_issue_says_where_it_is_as_attributes(self):
        with self.assertRaises(InvalidError) as caught:
            Mission([self.TWO_ISSUES], names=["sat.xtce"])
        e = caught.exception
        self.assertEqual((e.document, e.name, e.line, e.column),
                         (0, "sat.xtce", 3, 3))
        self.assertEqual(len(e.issues), 2)
        first, second = e.issues
        self.assertEqual((second.document, second.name, second.line,
                          second.column), (0, "sat.xtce", 6, 3))
        self.assertIn("'Nope'", first.message)
        self.assertIn("'Gone'", second.message)
        self.assertNotIn("sat.xtce", first.message)
        self.assertTrue(str(second).startswith("sat.xtce: 6:3: "))
        self.assertIn("\n  sat.xtce: 6:3: ", str(e))

    def test_a_refusal_names_the_setting_as_missions_argument(self):
        # A document in no namespace is refused unless Yamcs's reading is
        # copied: the message names Mission's argument, not the tcs-xtce
        # program's option, and gives the setting as a value too.
        doc = b'<SpaceSystem name="S"><TelemetryMetaData/></SpaceSystem>'
        with self.assertRaises(ValueError) as caught:
            Mission([doc])
        e = caught.exception
        want = 'match_implementation=["element-namespace:yamcs"]'
        self.assertIn(want, str(e))
        self.assertIn(want, e.issues[0].message)
        self.assertNotIn("--match-implementation", str(e))
        self.assertIn(("relaxes", "match_implementation",
                       "element-namespace:yamcs"), e.issues[0].settings)
        Mission([doc], match_implementation=["element-namespace:yamcs"])

    def test_a_bad_reading_names_missions_argument(self):
        with self.assertRaises(ValueError) as caught:
            Mission([self.TWO_ISSUES], resolve_open=["no-such-issue:x"])
        self.assertTrue(str(caught.exception).startswith("resolve_open: "),
                        str(caught.exception))

    def test_empty_resolve_open_values_and_items_are_refused(self):
        for bad, says in (("name-scope:local,,overlap:overwrite", "item 2"),
                          (",name-scope:local", "item 1"),
                          ("name-scope:local,", "item 2"),
                          ("", "a value is empty")):
            with self.assertRaises(ValueError) as caught:
                Mission([self.TWO_ISSUES], resolve_open=[bad])
            self.assertTrue(str(caught.exception).startswith("resolve_open: "),
                            str(caught.exception))
            self.assertIn(says, str(caught.exception))

    def test_empty_match_implementation_values_and_items_are_refused(self):
        for bad, says in (("bit-order:yamcs,,json-initial:yamcs", "item 2"),
                          (",bit-order:yamcs", "item 1"),
                          ("bit-order:yamcs,", "item 2"),
                          ("", "a value is empty")):
            with self.assertRaises(ValueError) as caught:
                Mission([self.TWO_ISSUES], match_implementation=[bad])
            self.assertTrue(
                str(caught.exception).startswith("match_implementation: "),
                str(caught.exception))
            self.assertIn(says, str(caught.exception))

    def test_allow_behaviour_accepts_kinds_with_comma_spacing(self):
        for good in ("alarms", "alarms,verifiers", "alarms, verifiers", "all"):
            with self.subTest(good=good):
                Mission([self.VALID_DOC], allow_behaviour=[good])

    def test_allow_behaviour_refusals_name_where_and_the_argument(self):
        for bad, says in (("", "a value is empty"),
                          ("alarms,,verifiers", "item 2"),
                          ("alarm", "'alarm' is not a kind of behaviour"),
                          ("alarms ,verifiers",
                           "item 1, column 7: a space comes before the comma"),
                          ("alarms,  verifiers",
                           "item 2, column 9: a space starts the item"),
                          ("alarms,\tverifiers",
                           "item 2, column 8: a tab starts the item")):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError) as caught:
                    Mission([self.VALID_DOC], allow_behaviour=[bad])
                self.assertTrue(
                    str(caught.exception).startswith("allow_behaviour: "),
                    str(caught.exception))
                self.assertIn(says, str(caught.exception))

    def test_the_last_reading_of_an_issue_wins(self):
        # Several values add up, in order, and an issue's last reading
        # overrides every earlier one, in one value or across values.
        doc = (MISSION / "percent-change-baseline.xtce").read_bytes()
        base = "change-too-few:normal"
        zero = "percent-change-baseline-zero"
        m = Mission([doc],
                    resolve_open=[f"{base},{zero}:error", f"{zero}:infinite"])
        self.assertEqual(self.percent_levels(m, (0, 5, -10, -5))[1],
                         ("warning", "warning"))
        with self.assertRaisesRegex(ValueError, f'{zero}:reject"\\]'):
            Mission([doc],
                    resolve_open=[f"{base},{zero}:infinite", f"{zero}:error",
                                  f"{zero}:reject"])

    def percent_levels(self, m, values):
        """Monitors a packet of each value of tests/mission/
        percent-change-baseline.xtce, X and Y both holding it, or X and Y
        each holding its own where a value is a pair.

        Args:
            m:      The mission.
            values: The values, one a second.

        Returns:
            The levels of X and Y in each packet, or, where the monitor
            fails, "PercentOfZero", the value it names and the levels the
            exception carries; the packets after it are still monitored.
        """
        p = m.container(m.top, "/PercentBaseline/P")
        mon, got = m.monitor(), []
        for t, x in enumerate(values):
            x, y = x if isinstance(x, tuple) else (x, x)
            scratch = m.scratch()
            m.unpack(p, bytes([x & 0xff, y & 0xff]), scratch)
            try:
                levels = m.monitor_alarms(scratch, mon, float(t))
            except PacketError as e:
                # The message says the earlier sample is 0, and names the
                # setting in force.
                self.assertIn("that sample is 0", str(e))
                # ... as a Python program writes it, not as Rust or the
                # tcs-xtce program does.
                self.assertIn(
                    'resolve_open=["percent-change-baseline-zero:error"]',
                    str(e))
                self.assertIn(
                    'resolve_open=["percent-change-baseline-zero:no-alarm"]',
                    str(e))
                self.assertNotIn("Resolutions::parse", str(e))
                self.assertNotIn("--resolve-open", str(e))
                named = "X" if "alarm of X" in str(e) else "Y"
                got.append(("PercentOfZero", named,
                            tuple(level for _, level in e.levels)))
                continue
            got.append(tuple(level for _, level in levels))
        return got

    def test_a_percentage_of_0_or_below_follows_its_settings(self):
        # Incomplete 22: the first setting's reject refuses the mission;
        # X and Y are each a warning on a change of 40% or more either
        # way. The ranges compare the percentage's absolute value
        # (contradictory 27), which a negative sample's sign doesn't
        # change, and the issue that read the sign is gone.
        doc = (MISSION / "percent-change-baseline.xtce").read_bytes()
        base = "change-too-few:normal"
        zero = "percent-change-baseline-zero"
        negative = "percent-change-baseline-negative"
        with self.assertRaisesRegex(ValueError,
                                    f'{zero}:reject"\\] rejects it'):
            Mission([doc], resolve_open=[f"{base},{zero}:reject"])
        with self.assertRaisesRegex(ValueError, f"no issue '{negative}'"):
            Mission([doc], resolve_open=[base, f"{negative}:reject"])
        values = (0, 5, 0, 0, -10, -5)
        n, w = "normal", "warning"
        for readings, want in (
                # A change from 0 fails, naming X, but its sample is
                # recorded (Q404): 0 after 5 is judged.
                ([f"{zero}:tcsxtce-0"],
                 [(n, n), ("PercentOfZero", "X", (None, None)), (w, w),
                  ("PercentOfZero", "X", (None, None)),
                  ("PercentOfZero", "X", (None, None)), (w, w)]),
                ([f"{zero}:no-alarm"],
                 [(n, n), (n, n), (w, w), (n, n), (n, n), (w, w)]),
                ([f"{zero}:infinite"],
                 [(n, n), (w, w), (w, w), (n, n), (w, w), (w, w)])):
            m = Mission([doc], resolve_open=[base, *readings])
            self.assertEqual(self.percent_levels(m, values), want, readings)
        m = Mission([doc], resolve_open=[base, "all:tcsxtce-0"])
        self.assertEqual(self.percent_levels(m, (-10, -5)), [(n, n), (w, w)])
        # Q394: X's change from 0 can't be judged, but Y's fall from 10
        # to 5 after it is: the exception carries Y's warning.
        self.assertEqual(self.percent_levels(m, ((0, 10), (5, 5))),
                         [(n, n), ("PercentOfZero", "X", (None, w))])

    def test_a_read_error_says_where_it_is_as_attributes(self):
        with self.assertRaises(ValueError) as caught:
            Mission([self.TWO_ISSUES, b"<SpaceSystem\n  <"],
                    names=["a.xtce", "b.xtce"])
        e = caught.exception
        self.assertNotIsInstance(e, InvalidError)
        self.assertEqual((e.document, e.name), (1, "b.xtce"))
        self.assertIsNotNone(e.line)
        self.assertEqual(len(e.issues), 1)
        self.assertTrue(str(e).startswith(f"b.xtce: {e.line}:{e.column}: "))

    def test_documents_without_names_are_numbered(self):
        with self.assertRaises(InvalidError) as caught:
            Mission([self.TWO_ISSUES])
        self.assertEqual(caught.exception.name, "document 1")

    def test_names_are_one_for_each_document(self):
        with self.assertRaisesRegex(ValueError, "1 names were given for 2"):
            Mission([self.TWO_ISSUES, self.TWO_ISSUES], names=["a"])

    def test_a_name_given_twice_says_where_both_are(self):
        doc = (b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
               b' name="Sat">\n'
               b"<TelemetryMetaData><ContainerSet>\n"
               b'  <SequenceContainer name="P"><EntryList/>\n'
               b"  </SequenceContainer></ContainerSet></TelemetryMetaData>\n"
               b"<CommandMetaData><MetaCommandSet>\n"
               b'  <MetaCommand name="Go">\n'
               b'    <CommandContainer name="P"><EntryList/>\n'
               b"    </CommandContainer></MetaCommand>\n"
               b"</MetaCommandSet></CommandMetaData></SpaceSystem>\n")
        with self.assertRaisesRegex(InvalidError,
                                    "document 1: 7:5: SpaceSystem /Sat: two "
                                    "containers are named 'P' \\(the other at "
                                    "document 1: 3:3\\)"):
            Mission([doc])

    def test_a_type_sized_by_another_is_refused_alone(self):
        m = Mission([(MISSION / "demo.xtce").read_bytes()],
                    resolve_open=DEMO_READINGS)
        t = m.parameter_type(m.top, "/Demo/BatchValuesType")
        with self.assertRaisesRegex(UnsupportedError, "another value's"):
            m.decode(t, bytes([1, 2]))

    def setUp(self):
        self.m = Mission([(MISSION / "demo.xtce").read_bytes()],
                         resolve_open=DEMO_READINGS)
        self.calls = []
        set_algorithms(self.m, self.calls)

    def test_vectors_unpack_and_pack_as_the_generated_codecs_do(self):
        m = self.m
        roots = {"tm": m.container(m.top, "/Demo/CCSDSPacket"),
                 "tc": m.meta_command(m.top, "/Demo/CCSDSCommand"),
                 "hk": m.container(m.top, "/Demo/Housekeeping")}
        vectors = (MISSION / "vectors.txt").read_text().splitlines()
        expected = (MISSION / "vectors.expected").read_text().splitlines()
        scratch, mon = m.scratch(), m.monitor()
        matched, t = 0, 0
        for v, want in zip(vectors, expected):
            words = v.split("#")[0].split()
            if len(words) < 2:
                continue
            kind, data = words[0], bytes.fromhex(words[1])
            parts = want.split(" | ")
            t += 1
            try:
                node = m.unpack(roots[kind], data, scratch)
            except PacketError:
                self.assertTrue(want.startswith("error:"), v)
                matched += 1
                continue
            store = m.store()
            store.commit(scratch)
            try:
                again = m.pack(node, store).hex()
            except PacketError:
                again = "error"
            self.assertEqual(again.split(":")[0], parts[1].split(":")[0], v)
            extra = dict(p.split(": ", 1) for p in parts[2:])
            alarms = m.alarms(scratch)
            monitor = m.monitor_alarms(scratch, mon, float(t - 1))
            # The codec names alarms, validity and algorithm outputs by
            # XTCE names, the generated code by its own identifiers, and
            # Python can't reach the model that maps one to the other: here
            # the levels, validities and values, in order, are compared.
            # The names are compared in full by the Rust vectors test and
            # by the generated code's packet tools in each language (make
            # packet-check).
            got = [lv or "none" for _, lv in alarms]
            if alarms:
                want_a = levels(extra.get("alarms", ""))
                self.assertEqual(got, want_a, v)
                mgot = [lv or "none" for _, lv in monitor]
                self.assertEqual(mgot,
                                 levels(extra.get("monitor", "")) or want_a, v)
            validity = m.validity(scratch)
            names = {True: "valid", False: "invalid", None: "none"}
            want_v = extra.get("validity", "").strip()
            want_v = [x.split("=")[1] for x in want_v.split(", ") if x]
            self.assertEqual([names[x] for _, x in validity], want_v, v)
            derived = m.derived(scratch)
            if derived:
                want_d = [x.split("=")[1] for x in extra["derived"].split(", ")]
                self.assertEqual(len(derived), len(want_d), v)
                for (_, x), w in zip(derived, want_d):
                    if w == "none":
                        self.assertIsNone(x, v)
                    elif w.startswith("error("):
                        self.assertIsInstance(x, PacketError, v)
                        # The message ends with the kind, as in
                        # "(Undefined)", which the vector names in
                        # "error(Undefined)".
                        self.assertTrue(str(x).endswith(w[5:]), v)
                        if w == "error(Undefined)":
                            self.assertIn("undefined-arithmetic", str(x), v)
                    else:
                        self.assertTrue(
                            math.isclose(x, number(w), rel_tol=1e-15), v)
            matched += 1
        self.assertGreater(matched, 290)
        self.assertTrue(self.calls, "Unmask, a function with state")

    def test_command_container_set_containers_decode(self):
        """A CommandContainerSet's container is looked up and decoded as
        any container is."""
        m = self.m
        trailer = m.container(m.top, "/Demo/Trailer")
        scratch, store = m.scratch(), m.store()
        node = m.unpack(trailer, bytes.fromhex("07123400"), scratch)
        self.assertEqual(m.path_of(node), "/Demo/Trailer")
        store.commit(scratch)
        tag = m.parameter(m.top, "/Demo/TrailerTag")
        self.assertEqual(store.get(tag), 0x1234)

    def test_values_lookups_and_streams(self):
        m = self.m
        root = m.container(m.top, "/Demo/CCSDSPacket")
        hk = bytes.fromhex("0864c02a001201a04e2805dc040302013fc00000fffe8050fc")
        scratch, store = m.scratch(), m.store()
        # Decoding runs out of bytes; PacketLength is an ordinary field, so
        # it doesn't say how many more there are.
        self.assertEqual(m.measure(root, hk[:6], scratch)[0], "need")
        self.assertEqual(m.measure(root, hk, scratch), ("length", 25))
        thermal = m.container(m.top, "/Demo/Thermal")
        self.assertEqual(m.measure(thermal, hk, scratch), ("not", 0))
        node = m.unpack(root, hk, scratch)
        self.assertEqual(m.path_of(node), "/Demo/Housekeeping")
        store.commit(scratch)
        seq = m.parameter(m.top, "/Demo/SeqCount")
        mode = m.parameter(m.top, "/Demo/Mode")
        self.assertEqual(store.get(seq), 42)
        # APID, which Housekeeping's restriction criteria fix, keeps the
        # raw value the packet held, as any entry does.
        apid = m.parameter(m.top, "/Demo/APID")
        self.assertEqual(store.get_raw(apid), 100)
        # A boolean's raw value is its encoded value: the integer an
        # integer encoding holds, or the text a string encoding holds, not
        # True or False (a bool, which compares equal to 1).
        flag = m.parameter(m.top, "/Demo/SecHdrFlag")
        self.assertIs(store.get(flag), True)
        self.assertIs(type(store.get_raw(flag)), int)
        self.assertEqual(store.get_raw(flag), 1)
        answer = m.parameter(m.top, "/Demo/Answer")
        store.set(answer, True)
        self.assertEqual(store.get_raw(answer), "yes")
        store.set_raw(answer, "no")
        self.assertEqual(store.get_raw(answer), "no")
        store.clear(answer)
        self.assertEqual(m.kind(mode), "enum")
        store.set(mode, "Safe")
        self.assertEqual(store.get(mode), "Safe")
        self.assertEqual(store.get_raw(mode), 0)
        store.set(mode, 20)
        self.assertEqual(store.get(mode), "Error")
        with self.assertRaises(SetError):
            store.set(mode, 99)
        with self.assertRaises(LookupError):
            m.parameter(m.top, "/Demo/NoSuch")
        store.set(seq, 7)
        again = m.unpack(root, m.pack(node, store), scratch)
        other = m.store()
        other.commit(scratch)
        self.assertEqual(m.path_of(again), "/Demo/Housekeeping")
        self.assertEqual(other.get(seq), 7)
        probes = m.parameter_slots(m.top, "/Demo/Probes")
        self.assertEqual(m.path_of(probes[4]), "/Demo/Probes[1].Gain0")
        self.assertEqual(m.slot_type(probes[4]), m.slot_type(probes[5]))
        mode_type = m.slot_type(mode)
        self.assertNotEqual(mode_type, m.slot_type(seq))
        self.assertEqual(m.kind(mode_type), "enum")
        self.assertIn(("Safe", 0), m.labels(mode_type))
        self.assertEqual(m.labels(mode_type), m.labels(mode))
        self.assertFalse(m.calibrated(mode_type))
        with self.assertRaises(ValueError):
            Mission([(MISSION / "demo.xtce").read_bytes()],
                    resolve_open=DEMO_READINGS).kind(mode_type)
        self.assertTrue(all(a[2] for a in m.algorithms()))
        dl = m.stream("/Demo/Downlink")
        frame = bytes.fromhex("1acffc1d011111111111111111111111")
        # The first frame is found in Search, the next two in Verify, the
        # third locking the stream (verifyToLockGoodFrames is 2), and the
        # fourth's sync gives the third.
        frames = [f for _ in range(4) for f in dl.push(frame)]
        self.assertTrue(frames)
        with self.assertRaises(RuntimeError):
            m.set_algorithm("Invert", lambda bit: bit)
        del dl
        m.set_algorithm("Invert", lambda bit: bit ^ 1)

    def test_the_copies_of_a_repeated_container(self):
        m = self.m
        root = m.meta_command(m.top, "/Demo/CCSDSCommand")
        pairs = bytes.fromhex("112ec00500071002010203040506")
        scratch, store = m.scratch(), m.store()
        node = m.unpack(root, pairs, scratch)
        store.commit(scratch)
        copies = m.entry_slots(node, "Pair")
        self.assertEqual(len(copies), 8)
        self.assertEqual(m.path_of(copies[3]), "/Demo/Pairs#Pair[1].PairB")
        self.assertEqual([store.get(s) for s in copies[:4]],
                         [1, 0x0203, 4, 0x0506])
        store.set(m.entry(node, "Pair[2].PairA"), 9)
        with self.assertRaisesRegex(
                PacketError, "^/Demo/Pairs#Pair\\[2\\].PairB has no value"):
            m.pack(node, store)

    # Command Go includes the command container Pair twice, by a
    # ContainerRefEntry with a Count of 2; Pair holds A, starting at 5,
    # and B, whose type starts it at 6.
    REPEATED_PAIR = (
        b'<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"'
        b' name="Sat"><CommandMetaData><ParameterTypeSet>'
        b'<IntegerParameterType name="U8" signed="false">'
        b'<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>'
        b'<IntegerParameterType name="S6" signed="false" initialValue="6">'
        b'<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>'
        b"</ParameterTypeSet><ParameterSet>"
        b'<Parameter name="A" parameterTypeRef="U8" initialValue="5"/>'
        b'<Parameter name="B" parameterTypeRef="S6"/></ParameterSet>'
        b'<MetaCommandSet><MetaCommand name="Go"><CommandContainer'
        b' name="GoC"><EntryList><ContainerRefEntry containerRef="Pair">'
        b"<RepeatEntry><Count><FixedValue>2</FixedValue></Count>"
        b"</RepeatEntry></ContainerRefEntry></EntryList></CommandContainer>"
        b"</MetaCommand></MetaCommandSet><CommandContainerSet>"
        b'<CommandContainer name="Pair"><EntryList>'
        b'<ParameterRefEntry parameterRef="A"/>'
        b'<ParameterRefEntry parameterRef="B"/></EntryList>'
        b"</CommandContainer></CommandContainerSet></CommandMetaData>"
        b"</SpaceSystem>")

    def test_a_repeated_container_with_initial_values_is_refused(self):
        # XTCE doesn't say what the copies start with (undefined 64); they
        # used to start empty, and packing Go failed.
        with self.assertRaisesRegex(
                ValueError,
                "ContainerRefEntry to container /Sat/Pair, each copy of "
                r"which holds values .*\(/Sat/A, /Sat/B\).*"
                r'resolve_open=\["repeat-initial:reject"\] rejects it'):
            Mission([self.REPEATED_PAIR],
                    resolve_open=["repeat-encode:each-copy"])

    def test_each_copy_starts_with_its_initial_values(self):
        m = Mission([self.REPEATED_PAIR],
                    resolve_open=["repeat-encode:each-copy",
                                  "repeat-initial:each"])
        go = m.meta_command(m.top, "/Sat/Go")
        store = m.store()
        self.assertEqual(m.pack(go, store).hex(), "05060506")
        # A value the program sets replaces its copy's.
        store.set(m.entry(go, "Pair[1].A"), 9)
        self.assertEqual(m.pack(go, store).hex(), "05060906")

    def test_a_copy_that_breaks_its_criteria_is_named(self):
        m = self.m
        root = m.meta_command(m.top, "/Demo/CCSDSCommand")
        bad = bytes.fromhex("112ec003000b130207ffff000108006400c8")
        with self.assertRaisesRegex(
                PacketError,
                "^/Demo/SetManyLimits#LimitsContainer\\[1\\].LimitKind is 8, "
                "but /Demo/Limits requires LimitKind = 7$"):
            m.unpack(root, bad, m.scratch())

    def test_slots_give_the_values_their_nodes_require(self):
        m = self.m

        def required(cmd, slot):
            node = m.meta_command(m.top, cmd)
            return m.required(node, m.entry(node, slot))

        for i in range(2):
            self.assertEqual(required("/Demo/SetManyLimits",
                                      f"LimitsContainer[{i}].LimitKind"), 7)
        self.assertIsNone(
            required("/Demo/SetManyLimits", "LimitsContainer[0].Lo"))
        self.assertEqual(required("/Demo/SetLimits", "LimitKind"), 7)
        self.assertIsNone(required("/Demo/SetLimits", "Lo"))
        self.assertEqual(required("/Demo/SetMode", "APID"), 0x12c)
        self.assertIsNone(required("/Demo/SetMode", "Mode"))

    def test_a_size_set_must_agree_with_the_packet(self):
        m = self.m
        root = m.container(m.top, "/Demo/CCSDSPacket")
        samples = bytes.fromhex(
            "08fac02a0013030001fffe7fff1234568a0ad0d200000005bd5a")
        scratch, store = m.scratch(), m.store()
        node = m.unpack(root, samples, scratch)
        store.commit(scratch)
        size = m.entry(node, "PayloadSize")
        store.set(size, store.get(size) + 1)
        with self.assertRaisesRegex(PacketError,
                                    "^/Demo/PayloadSize is set, but not"):
            m.pack(node, store)
        store.clear(size)
        self.assertEqual(m.pack(node, store), samples)

    def test_a_value_in_segments_inside_a_condition(self):
        m = self.m
        root = m.container(m.top, "/Demo/CCSDSPacket")
        # SegHalf's bytes around SegGap, there only when SegSel is 1.
        chosen = bytes.fromhex("09cdc02a00030112ab34")
        scratch, store = m.scratch(), m.store()
        node = m.unpack(root, chosen, scratch)
        store.commit(scratch)
        half = m.entry(node, "SegHalf")
        self.assertEqual(store.get(half), 0x1234)
        self.assertEqual(store.get(m.entry(node, "SegGap")), 0xab)
        self.assertEqual(m.pack(node, store), chosen)
        store.clear(half)
        with self.assertRaisesRegex(PacketError, "^SegHalf has no value"):
            m.pack(node, store)

    def test_a_count_in_segments_is_worked_out(self):
        m = self.m
        root = m.container(m.top, "/Demo/CCSDSPacket")
        # SegN's halves around SegNMid count SegItems, at most 2.
        counted = bytes.fromhex("09cec02a00030ab20506")
        scratch, store = m.scratch(), m.store()
        node = m.unpack(root, counted, scratch)
        store.commit(scratch)
        self.assertEqual(m.pack(node, store), counted)
        n = m.entry(node, "SegN")
        self.assertEqual(store.get(n), 2)
        with self.assertRaisesRegex(SetError, "out of range"):
            store.set(n, 3)
        store.set(n, 1)
        with self.assertRaisesRegex(PacketError, "^/Demo/SegN is set, but not"):
            m.pack(node, store)
        store.clear(n)
        self.assertEqual(m.pack(node, store), counted)

    def test_an_array_whose_inner_dimension_varies_has_slots(self):
        m = self.m
        root = m.container(m.top, "/Demo/CCSDSPacket")
        # Two rows of three TwoRows; TwoRows[1][2] is 9, so TwoRowNote
        # follows.
        two = bytes.fromhex("0a4ec02a00070301020304050955")
        scratch, store = m.scratch(), m.store()
        node = m.unpack(root, two, scratch)
        store.commit(scratch)
        rows = m.parameter_slots(m.top, "/Demo/TwoRows")
        self.assertEqual(len(rows), 10)
        self.assertEqual(m.path_of(rows[7]), "/Demo/TwoRows[1][2]")
        self.assertEqual([store.get(s) for s in rows],
                         [1, 2, 3, None, None, 4, 5, 9, None, None])
        self.assertEqual(m.pack(node, store), two)
        store.set(m.parameter(m.top, "/Demo/TwoRows[0][3]"), 7)
        with self.assertRaisesRegex(PacketError,
                                    "^invalid size or count for TwoRows"):
            m.pack(node, store)
        store.set(m.parameter(m.top, "/Demo/TwoRows[1][3]"), 8)
        # The packet's length, which the program sets.
        store.set(m.parameter(m.top, "/Demo/PacketLength"), 9)
        self.assertEqual(m.pack(node, store),
                         bytes.fromhex("0a4ec02a000904010203070405090855"))

    def test_an_array_counted_in_segments_has_slots(self):
        m = self.m
        root = m.container(m.top, "/Demo/CCSDSPacket")
        counted = bytes.fromhex("09cec02a00030ab20506")
        scratch, store = m.scratch(), m.store()
        node = m.unpack(root, counted, scratch)
        store.commit(scratch)
        items = m.parameter_slots(m.top, "/Demo/SegItems")
        self.assertEqual([store.get(s) for s in items], [5, 6])
        # One item: SegN is worked out again; the packet's length is the
        # program's to set.
        store.clear(items[1])
        store.set(m.parameter(m.top, "/Demo/PacketLength"), 2)
        self.assertEqual(m.pack(node, store),
                         bytes.fromhex("09cec02a00020ab105"))

    def test_lone_values_encode_and_decode(self):
        m = self.m
        probes = m.parameter_type(m.top, "/Demo/ProbesType")
        self.assertEqual(m.value_count(probes), 6)
        self.assertEqual(m.max_encoded_bytes(probes), 3)
        paths = [p for p, _ in m.value_types(probes)]
        self.assertEqual(paths[4], "[1].Gain0")
        data = m.encode(probes, [1, 2, 3, 4, 5, 6])
        self.assertEqual(data, bytes([0x12, 0x34, 0x56]))
        self.assertEqual(m.decode(probes, data), ([1, 2, 3, 4, 5, 6], 3))
        with self.assertRaises(SetError):
            m.encode(probes, [1, 2, 3])
        with self.assertRaises(SetError):
            m.encode(probes, [16, 2, 3, 4, 5, 6])
        with self.assertRaises(PacketError):
            m.decode(probes, data[:2])
        mode = m.parameter_type(m.top, "/Demo/ModeType")
        self.assertEqual(mode, m.slot_type(m.parameter(m.top, "/Demo/Mode")))
        data = m.encode(mode, ["Safe"])
        self.assertEqual(m.decode(mode, data), (["Safe"], 1))
        name = m.parameter_type(m.top, "/Demo/Name8Type")
        text = m.decode(name, m.encode(name, ["probe"]))[0][0]
        self.assertTrue(text.startswith("probe"), text)
        with self.assertRaises(LookupError):
            m.parameter_type(m.top, "/Demo/NoSuchType")

    def test_argument_types_are_found_by_their_own_paths(self):
        m = self.m
        level = m.argument_type(m.top, "/Demo/LevelType")
        self.assertEqual(m.kind(level), "int")
        setting = m.argument_type(m.top, "/Demo/SettingType")
        self.assertEqual(m.kind(setting), "binary")
        # ArgumentTypes and ParameterTypes are separate namespaces.
        with self.assertRaises(LookupError):
            m.parameter_type(m.top, "/Demo/SettingType")
        with self.assertRaises(LookupError):
            m.argument_type(m.top, "/Demo/ProbesType")
        with self.assertRaises(LookupError):
            m.argument_type(m.top, "/Demo/NoSuchType")

    def test_enumerations_decode_and_get_as_labels(self):
        m = self.m
        mode = m.parameter_type(m.top, "/Demo/ModeType")
        for label, value in m.labels(mode):
            self.assertEqual(m.decode(mode, m.encode(mode, [label])),
                             ([label], 1))
            self.assertEqual(m.decode(mode, m.encode(mode, [value])),
                             ([label], 1))
        # A label may stand for a range of values.
        self.assertEqual(m.decode(mode, bytes([20])), (["Error"], 1))
        # A value no label lists is refused, in both directions, unless
        # --resolve-open unlisted-enum:accept was given; then it decodes
        # as its number.
        with self.assertRaises(PacketError):
            m.decode(mode, bytes([5]))
        with self.assertRaises(SetError):
            m.encode(mode, [5])
        # Its alarms on such types take defaultAlarmLevel, as tcs-xtce 0
        # read them (undefined 46).
        lax = Mission([(MISSION / "demo.xtce").read_bytes()],
                      resolve_open=DEMO_READINGS
                      + ["unlisted-enum:accept",
                         "unlisted-enum-alarm:default-level"])
        lax_mode = lax.parameter_type(lax.top, "/Demo/ModeType")
        self.assertEqual(lax.decode(lax_mode, bytes([5])), ([5], 1))
        self.assertEqual(lax.encode(lax_mode, [5]), bytes([5]))
        root = m.container(m.top, "/Demo/CCSDSPacket")
        hk = bytes.fromhex("0864c02a001201a04e2805dc040302013fc00000fffe8050fc")
        scratch, store = m.scratch(), m.store()
        m.unpack(root, hk, scratch)
        store.commit(scratch)
        slot = m.parameter(m.top, "/Demo/Mode")
        self.assertIn(store.get(slot), [label for label, _ in m.labels(mode)])
        self.assertIsInstance(store.get_raw(slot), int)

    def test_algorithm_outputs_take_their_types(self):
        # Undefined 48: under algorithm-output:typed an output is an int, an
        # enumeration's label, a bool, or the PacketError, returned, not
        # raised, of a value its type doesn't hold.
        doc = (MISSION / "algorithm-output.xtce").read_bytes()
        m = Mission([doc],
                    resolve_open=["algorithm-output:typed",
                                  "algorithm-output-value:raw",
                                  "calibrated-rounding:half-away",
                                  "valid-range:runtime-error"])
        p = m.container(m.top, "/Sat/P")
        scratch = m.scratch()
        m.unpack(p, bytes([101]), scratch)
        got = dict(m.derived(scratch))
        self.assertEqual(got["AoSmall"], 48)
        self.assertIs(type(got["AoSmall"]), int)
        self.assertIsInstance(got["AoRanged"], PacketError)
        self.assertRegex(str(got["AoRanged"]),
                         r"^algorithm output AoRanged: .*\(OutOfRange\)$")
        self.assertIsInstance(got["AoMode"], PacketError)
        self.assertRegex(str(got["AoMode"]), r"\(InvalidValue\)$")
        self.assertIs(got["AoFlag"], True)
        self.assertEqual(got["AoHalf"], 50.5)
        m.unpack(p, bytes([5]), scratch)
        got = dict(m.derived(scratch))
        self.assertEqual((got["AoSmall"], got["AoMode"]), (-1, "ON"))
        with self.assertRaisesRegex(Exception, "algorithm-output:reject"):
            Mission([doc], resolve_open=["valid-range:runtime-error"])

    def test_algorithm_outputs_round_half_to_even(self):
        # Undefined 14: calibrated-rounding:half-even rounds 47.5 to 48 and
        # 50.5 to 50, and toward-zero both down.
        doc = (MISSION / "algorithm-output.xtce").read_bytes()
        for rounding, want in [("half-even", (48, 50)),
                               ("toward-zero", (47, 50))]:
            m = Mission([doc],
                        resolve_open=["algorithm-output:typed",
                                      "algorithm-output-value:raw",
                                      "calibrated-rounding:" + rounding,
                                      "valid-range:runtime-error"])
            p = m.container(m.top, "/Sat/P")
            scratch = m.scratch()
            m.unpack(p, bytes([101]), scratch)
            got = dict(m.derived(scratch))
            self.assertEqual((got["AoSmall"], got["AoRanged"]), want, rounding)

    def test_outputs_and_validity_take_their_xtce_names(self):
        # Reported by the names the document gives, not the identifiers
        # generated code gives them: w, r, value and len are reserved
        # there, and seqCount, upTime and W aren't in snake case.
        doc = (MISSION / "derived-names.xtce").read_bytes()
        m = Mission([doc])
        p = m.container(m.top, "/Sat/P")
        scratch = m.scratch()
        m.unpack(p, bytes([1, 7, 9]), scratch)
        self.assertEqual(m.derived(scratch),
                         [("w", 2.0), ("r", 3.0), ("seqCount", 4.0),
                          ("value", 5.0), ("W", 6.0)])
        self.assertEqual(m.validity(scratch), [("len", True), ("upTime", True)])

    def test_value_space_is_reused(self):
        m = self.m
        probes = m.parameter_type(m.top, "/Demo/ProbesType")
        mode = m.parameter_type(m.top, "/Demo/ModeType")
        space = m.value_space(probes)
        self.assertIsInstance(space, ValueSpace)
        for i in range(3):
            values = [i, 2, 3, 4, 5, 6]
            data = m.encode(probes, values, space=space)
            self.assertEqual(data, m.encode(probes, values))
            self.assertEqual(m.decode(probes, data, space=space), (values, 3))
        # A slot gives its type's storage too.
        mode_space = m.value_space(m.parameter(m.top, "/Demo/Mode"))
        data = m.encode(mode, ["Science"], space=mode_space)
        self.assertEqual(m.decode(mode, data, space=mode_space),
                         (["Science"], 1))
        # Storage of another type, or another mission's, is refused.
        with self.assertRaisesRegex(ValueError, "another type"):
            m.encode(mode, ["Safe"], space=space)
        with self.assertRaisesRegex(ValueError, "another type"):
            m.decode(mode, bytes([0]), space=space)
        other = Mission([(MISSION / "demo.xtce").read_bytes()],
                        resolve_open=DEMO_READINGS)
        foreign = other.value_space(
            other.parameter_type(other.top, "/Demo/ProbesType"))
        with self.assertRaises(ValueError):
            m.encode(probes, [1, 2, 3, 4, 5, 6], space=foreign)
        with self.assertRaises(ValueError):
            m.decode(probes, data, space=foreign)
        with self.assertRaises(ValueError):
            m.value_space(other.parameter_type(other.top, "/Demo/ModeType"))
        with self.assertRaises(TypeError):
            m.encode(probes, [1, 2, 3, 4, 5, 6], space=object())

    def test_one_value_space_from_several_threads(self):
        m = self.m
        probes = m.parameter_type(m.top, "/Demo/ProbesType")
        space = m.value_space(probes)
        failures = []

        def run(first: int):
            """Encodes and decodes values through the shared storage,
            noting any failure.

            Args:
                first: The first scalar of the thread's values.
            """
            try:
                values = [first, 2, 3, 4, 5, 6]
                for _ in range(200):
                    data = m.encode(probes, values, space=space)
                    if m.decode(probes, data, space=space) != (values, 3):
                        failures.append("decoded differently")
            except Exception as e:  # noqa: BLE001 -- reported below
                failures.append(repr(e))

        threads = [threading.Thread(target=run, args=(i,)) for i in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(failures, [])

    def test_an_exception_in_a_function_is_raised(self):
        m = self.m

        def broken(b):
            raise ZeroDivisionError("on purpose")

        m.set_algorithm("Unmask", broken)
        root = m.container(m.top, "/Demo/CCSDSPacket")
        with self.assertRaises(ZeroDivisionError):
            m.unpack(root, bytes.fromhex("0a62c02a0004f0e1968777"), m.scratch())


    def test_one_mission_from_several_threads(self):
        m = self.m
        root = m.container(m.top, "/Demo/CCSDSPacket")
        hk = bytes.fromhex("0864c02a001201a04e2805dc040302013fc00000fffe8050fc")
        failures = []

        def run():
            """Unpacks and packs a packet again, with a scratch and store
            of the thread's own, noting any failure."""
            try:
                scratch, store = m.scratch(), m.store()
                for _ in range(50):
                    node = m.unpack(root, hk, scratch)
                    store.commit(scratch)
                    if m.pack(node, store) != hk:
                        failures.append("packed differently")
            except Exception as e:  # noqa: BLE001 -- reported below
                failures.append(repr(e))

        threads = [threading.Thread(target=run) for _ in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(failures, [])


#: What every refusal of AncillaryData kept for tcs-xtce says.
OWN = ("is not supported (names starting tcs-xtce. are kept for tcs-xtce, "
       "which defines none)")

#: What every refusal of a Yamcs extension says.
YAMCS = ("is not supported (a Yamcs extension to XTCE; see Extensions to XTCE "
         "in other implementations)")

#: A U8 parameter type.
U8 = ('<IntegerParameterType name="U8" signed="false"><IntegerDataEncoding '
      'sizeInBits="8"/></IntegerParameterType>')


def one_packet_doc(root_ads: str = "", types: str = "", l_ads: str = "",
                   l_type: str = "U8") -> bytes:
    """Builds a document of one packet, P, holding parameter L.

    Args:
        root_ads: The XML of the SpaceSystem's AncillaryDataSet, if any.
        types:    The XML of parameter types besides U8.
        l_ads:    The XML inside parameter L.
        l_type:   The name of L's type.

    Returns:
        The document's bytes.
    """
    return ('<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" '
            f'name="Sat">{root_ads}<TelemetryMetaData>'
            f'<ParameterTypeSet>{U8}{types}</ParameterTypeSet><ParameterSet>'
            f'<Parameter name="L" parameterTypeRef="{l_type}">{l_ads}'
            '</Parameter></ParameterSet><ContainerSet><SequenceContainer '
            'name="P"><EntryList><ParameterRefEntry parameterRef="L"/>'
            '</EntryList></SequenceContainer></ContainerSet>'
            '</TelemetryMetaData></SpaceSystem>').encode()


def ancillary(name: str) -> str:
    """Builds an AncillaryDataSet of one AncillaryData.

    Args:
        name: The AncillaryData's name.

    Returns:
        The AncillaryDataSet's XML.
    """
    return (f'<AncillaryDataSet><AncillaryData name="{name}">1</AncillaryData>'
            '</AncillaryDataSet>')


class GivenInputsTest(unittest.TestCase):
    """Algorithms whose InputSets have inputs are given them."""

    def test_transforms_and_a_checksum_are_given_their_inputs(self):
        # KeyK 0x10 is the key: KeyB 01 02 is 11 12 on the wire, KeyT 6 s
        # is 6 / 2 + 0x10, 13, KeyC 05 in KeyBox is 15, and KeyS is the
        # sum of 10 11 12 13 15, 5B, plus the key and the bias 3: 6E.
        m = assigned()

        def xor(b, key):
            return bytes(x ^ key for x in b)

        m.set_algorithm("Unkey", lambda b, key: (len(b), xor(b, key)))
        m.set_algorithm("Key", xor)
        m.set_algorithm("Unseal",
                        lambda b, seal_key: (len(b), xor(b, seal_key)))
        m.set_algorithm("Seal", lambda b, seal_key: xor(b, seal_key))
        m.set_algorithm(
            "Unclock",
            lambda b, key, step: (1, ((b[0] - key) & 0xFF) * int(step)))
        m.set_algorithm(
            "Clock",
            lambda s, key, step: bytes([(int(s / int(step)) + key) & 0xFF]))
        m.set_algorithm("KeySum",
                        lambda d, s, e, key, bias: sum(d[s // 8:e // 8]) + key
                        + int(bias))
        keyed = m.container(m.top, "/Asg/Keyed")
        store = m.store()
        for name, v in [("KeyK", 0x10), ("KeyB", bytes([1, 2])), ("KeyT", 6.0),
                        ("KeyC", 5)]:
            store.set(m.parameter(m.top, "/Asg/" + name), v)
        want = bytes([0x10, 0x11, 0x12, 0x13, 0x15, 0x6E])
        self.assertEqual(m.pack(keyed, store), want)
        scratch, back = m.scratch(), m.store()
        self.assertEqual(m.path_of(m.unpack(keyed, want, scratch)),
                         "/Asg/Keyed")
        back.commit(scratch)
        self.assertEqual(back.get(m.parameter(m.top, "/Asg/KeyT")), 6.0)
        self.assertEqual(back.get(m.parameter(m.top, "/Asg/KeyC")), 5)
        with self.assertRaises(PacketError):
            m.unpack(keyed, bytes([0x10, 0x11, 0x12, 0x13, 0x15, 0x6F]),
                     scratch)
        # SealData A0 0B is XORed with SealKey 0F on the wire: AF 04.
        cmd = m.meta_command(m.top, "/Asg/SetSealed")
        store = m.store()
        store.set(m.entry(cmd, "SealKey"), 0x0F)
        store.set(m.entry(cmd, "SealData"), bytes([0xA0, 0x0B]))
        self.assertEqual(m.pack(cmd, store), bytes([0x0F, 0xAF, 0x04]))

    def test_stream_algorithms_are_given_their_constants(self):
        # Veiled's bytes are XORed with its Unveil's mask, 0x0F; Unveiled
        # finds Clear's frames among them once Turn, given ones, inverts.
        m = Mission([(MISSION / "demo.xtce").read_bytes()],
                    resolve_open=DEMO_READINGS)
        set_algorithms(m, [])
        lines = dict(line.split("#")[0].split()
                     for line in (MISSION
                                  / "streams.txt").read_text().splitlines()
                     if line.split("#")[0].strip())
        expected = dict(
            line.split(": ", 1)
            for line in (MISSION / "streams.expected").read_text().splitlines())
        for name in ["veiled", "unveiled"]:
            stream = m.stream("/Demo/" + name.capitalize())
            frames = stream.push(bytes.fromhex(lines[name]))
            self.assertEqual(" ".join(f.hex() for f in frames), expected[name])

    def test_a_raising_function_leaves_the_stream_as_it_was(self):
        # Unveiled searches the veiled bytes, inverts the stream, and asks
        # Turn; Turn raising, or Unveil raising, must leave the stream and
        # the one it is fed by as they were before the push, so that the
        # same bytes pushed again give what a new stream gives.
        lines = dict(line.split("#")[0].split()
                     for line in (MISSION
                                  / "streams.txt").read_text().splitlines()
                     if line.split("#")[0].strip())
        data = bytes.fromhex(lines["unveiled"])
        m = Mission([(MISSION / "demo.xtce").read_bytes()],
                    resolve_open=DEMO_READINGS)
        set_algorithms(m, [])
        raising = {"Turn": False, "Unveil": False}

        class Refused(Exception):
            pass

        def turn(bit, ones):
            """The demo's Turn, raising while ``raising`` says so.

            Args:
                bit:  The bit.
                ones: Its Constant.

            Returns:
                The bit once inverted.
            """
            if raising["Turn"]:
                raise Refused(bit)
            return bit ^ int(ones)

        def unveil(b, mask):
            """The demo's Unveil, raising while ``raising`` says so.

            Args:
                b:    The bytes.
                mask: Its Constant.

            Returns:
                The bytes unveiled.
            """
            if raising["Unveil"]:
                raise Refused(b)
            return bytes(x ^ int(mask) for x in b)

        m.set_algorithm("Turn", turn)
        m.set_algorithm("Unveil", unveil)
        want = m.stream("/Demo/Unveiled").push(data)
        self.assertTrue(want)
        for name in ["Turn", "Unveil"]:
            s = m.stream("/Demo/Unveiled")
            before = repr(s.status())
            raising[name] = True
            with self.assertRaises(Refused):
                s.push(data)
            raising[name] = False
            self.assertEqual(repr(s.status()), before, name)
            self.assertEqual(s.push(data), want, name)

    def test_a_stream_algorithm_that_fails_stops_the_stream(self):
        # An exception Invert raises is raised from the push, and an
        # answer of None, or of neither 0 nor 1, is a PacketError naming
        # the stream and the algorithm, never the bit's complement; so is
        # a DecodingAlgorithm's None.
        lines = dict(line.split("#")[0].split()
                     for line in (MISSION
                                  / "streams.txt").read_text().splitlines()
                     if line.split("#")[0].strip())

        def push(path: str, name: str, algorithm: str, f) -> None:
            """Pushes a line of streams.txt into a stream of a demo mission
            whose algorithm is a function.

            Args:
                path:      The stream's qualified name.
                name:      The line's stream name in streams.txt.
                algorithm: The name of the algorithm of the stream, or of
                           one its input comes from.
                f:         Its function.
            """
            m = Mission([(MISSION / "demo.xtce").read_bytes()],
                        resolve_open=DEMO_READINGS)
            set_algorithms(m, [])
            m.set_algorithm(algorithm, f)
            m.stream(path).push(bytes.fromhex(lines[name]))

        class Refused(Exception):
            pass

        def raises(bit):
            raise Refused(bit)

        with self.assertRaises(Refused):
            push("/Demo/Clear", "clear", "Invert", raises)
        with self.assertRaises(Refused):
            push("/Demo/Nested", "clear", "Invert", raises)
        with self.assertRaisesRegex(PacketError,
                                    "/Demo/Clear.*InvertAlgorithm Invert"):
            push("/Demo/Clear", "clear", "Invert", lambda bit: None)
        with self.assertRaisesRegex(PacketError, "answered 2"):
            push("/Demo/Clear", "clear", "Invert", lambda bit: 2)
        with self.assertRaisesRegex(PacketError,
                                    "/Demo/Unveiled.*InvertAlgorithm Turn"):
            push("/Demo/Unveiled", "unveiled", "Turn", lambda bit, ones: 3)
        with self.assertRaisesRegex(ValueError, "answered 256"):
            push("/Demo/Clear", "clear", "Invert", lambda bit: 256)
        # A DecodingAlgorithm that returns None, saying it can't decode
        # the bytes, stops the stream it decodes and those it feeds.
        for path in ("/Demo/Scrambled", "/Demo/Clear"):
            with self.assertRaisesRegex(PacketError,
                                        "/Demo/Scrambled.*DecodingAlgorithm "
                                        "Descramble"):
                push(path, "clear", "Descramble", lambda b: None)
        with self.assertRaises(Refused):
            push("/Demo/Clear", "clear", "Descramble", raises)

    def test_a_streams_sync_status_follows_its_state_machine(self):
        # As streams.txt's comments say: Downlink is in Verify after B's
        # sync, locked by C's, in Check where F's is missing, and locked
        # again by G's.
        m = Mission([(MISSION / "demo.xtce").read_bytes()],
                    resolve_open=DEMO_READINGS)
        set_algorithms(m, [])
        downlink = [bytes.fromhex(line.split("#")[0].split()[1])
                    for line in (MISSION
                                 / "streams.txt").read_text().splitlines()
                    if line.startswith("downlink ")]
        dl = m.stream("/Demo/Downlink")
        start = dl.status()
        self.assertEqual((start.state, start.entered), ("Search", (0, 0, 0, 0)))
        states = []
        for data in downlink:
            dl.push(data)
            states.append(dl.status().state)
        self.assertEqual(states,
                         ["Verify"] + ["Lock"] * 3 + ["Check"] + ["Lock"] * 2)
        end = dl.status()
        self.assertEqual((end.good, end.inverted, end.entered),
                         (0, False, (0, 1, 2, 1)))
        self.assertIn("state='Lock'", repr(end))
        self.assertIsNone(dl.status(1))
        # A CustomStream has no sync states; Unveiled locks once Turn
        # inverts its bits.
        self.assertIsNone(m.stream("/Demo/Veiled").status())
        unveiled = m.stream("/Demo/Unveiled")
        line = next(
            line for line in (MISSION / "streams.txt").read_text().splitlines()
            if line.startswith("unveiled "))
        unveiled.push(bytes.fromhex(line.split()[1]))
        status = unveiled.status(depth=0)
        self.assertEqual((status.state, status.inverted), ("Lock", True))

    def test_a_raw_value_of_2_127_or_more_is_given_whole(self):
        # U, a float halved from a 128-bit unsigned encoding, has the raw
        # value 2^127 + 5; Peek is given its engineering value, 2^126 as a
        # double, while P is packed, as decoding gives it; S is Peek's
        # checksum, 7.
        doc = (
            '<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" '
            'name="Sat"><TelemetryMetaData><ParameterTypeSet>'
            '<FloatParameterType name="UT" sizeInBits="64">'
            '<IntegerDataEncoding sizeInBits="128"><DefaultCalibrator>'
            '<PolynomialCalibrator><Term coefficient="0.5" exponent="1"/>'
            '</PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>'
            f'</FloatParameterType>{U8}</ParameterTypeSet><ParameterSet>'
            '<Parameter name="U" parameterTypeRef="UT"/><Parameter name="S" '
            'parameterTypeRef="U8"/></ParameterSet><ContainerSet>'
            '<SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>'
            '<Checksum name="custom" parameterRef="S"><InputAlgorithm '
            'name="Peek"><InputSet><InputParameterInstanceRef '
            'parameterRef="U" inputName="u"/></InputSet></InputAlgorithm>'
            '</Checksum></ErrorDetectCorrect></BinaryEncoding><EntryList>'
            '<ParameterRefEntry parameterRef="U"/><ParameterRefEntry '
            'parameterRef="S"/></EntryList></SequenceContainer></ContainerSet>'
            '</TelemetryMetaData></SpaceSystem>').encode()
        m = Mission([doc],
                    resolve_open=["wide-calibration:double",
                                  "calibrated-rounding:half-up"])
        seen = []
        m.set_algorithm("Peek", lambda d, s, e, u: seen.append(u) or 7)
        p = m.container(m.top, "/Sat/P")
        u = m.entry(p, "U")
        x = (1 << 127) + 5
        store = m.store()
        store.set_raw(u, x)
        self.assertEqual(store.get_raw(u), x)
        want = x.to_bytes(16, "big") + bytes([7])
        self.assertEqual(m.pack(p, store), want)
        self.assertEqual(seen, [float(2 ** 126)])
        scratch, back = m.scratch(), m.store()
        m.unpack(p, want, scratch)
        back.commit(scratch)
        self.assertEqual(back.get_raw(u), x)

    def test_an_input_reading_a_raw_value_with_no_engineering_value(self):
        # U, an 8-bit unsigned integer ten times its 8-bit raw value, set
        # raw to 100, calibrates to 1000, which U doesn't hold: Peek's
        # input reads the engineering value, so packing fails, naming U,
        # 100 and the input, and Peek isn't called.
        doc = (
            '<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" '
            'name="Sat"><TelemetryMetaData><ParameterTypeSet>'
            '<IntegerParameterType name="UT" signed="false" sizeInBits="8">'
            '<IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>'
            '<PolynomialCalibrator><Term coefficient="10" exponent="1"/>'
            '</PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>'
            f'</IntegerParameterType>{U8}</ParameterTypeSet><ParameterSet>'
            '<Parameter name="U" parameterTypeRef="UT"/><Parameter name="S" '
            'parameterTypeRef="U8"/></ParameterSet><ContainerSet>'
            '<SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>'
            '<Checksum name="custom" parameterRef="S"><InputAlgorithm '
            'name="Peek"><InputSet><InputParameterInstanceRef '
            'parameterRef="U" inputName="u"/></InputSet></InputAlgorithm>'
            '</Checksum></ErrorDetectCorrect></BinaryEncoding><EntryList>'
            '<ParameterRefEntry parameterRef="U"/><ParameterRefEntry '
            'parameterRef="S"/></EntryList></SequenceContainer></ContainerSet>'
            '</TelemetryMetaData></SpaceSystem>').encode()
        m = Mission([doc], resolve_open=["calibrated-rounding:half-up"])
        seen = []
        m.set_algorithm("Peek", lambda d, s, e, u: seen.append(u) or 7)
        p = m.container(m.top, "/Sat/P")
        u = m.entry(p, "U")
        store = m.store()
        store.set_raw(u, 100)
        with self.assertRaises(PacketError) as cm:
            m.pack(p, store)
        said = str(cm.exception)
        start = ("/Sat/U is set raw, to 100, which gives no engineering value "
                 "of its type")
        self.assertTrue(said.startswith(start), said)
        self.assertIn("but input u of the algorithm Peek reads its engineering "
                      "value", said)
        self.assertEqual(seen, [])


class RefusedExtensionsTest(unittest.TestCase):
    """AncillaryData kept for tcs-xtce, and Yamcs's extensions to XTCE,
    are refused through Python too, each naming the construct."""

    def refused(self, doc: bytes, what: str, why: str = YAMCS):
        """Checks that reading a document is refused for an extension.

        Args:
            doc:  The document.
            what: Text the refusal must contain, naming the construct.
            why:  Text it must contain after that, saying why.
        """
        with self.assertRaises(ValueError) as cm:
            Mission([doc])
        self.assertIn(what, str(cm.exception))
        self.assertIn(why, str(cm.exception))

    def test_own_ancillary_on_a_parameter(self):
        self.refused(one_packet_doc(l_ads=ancillary("tcs-xtce.size")),
                     "AncillaryData tcs-xtce.size", OWN)

    def test_own_ancillary_on_a_space_system(self):
        for name in ["tcs-xtce.limit", "tcs-xtce.mode"]:
            self.refused(one_packet_doc(root_ads=ancillary(name)),
                         f"AncillaryData {name}", OWN)

    def test_other_ancillary_data_is_ignored(self):
        self.assertIsNotNone(
            Mission([one_packet_doc(l_ads=ancillary("Yamcs:Anything"))]).top)

    def test_binary_size_of_minus_one(self):
        blob = ('<BinaryParameterType name="Blob"><BinaryDataEncoding>'
                '<SizeInBits><FixedValue>-1</FixedValue></SizeInBits>'
                '</BinaryDataEncoding></BinaryParameterType>')
        doc = one_packet_doc(types=blob, l_type="Blob")
        # Invalid (undefined 52; the user's decision Q-dp-2, 2026-12-31).
        with self.assertRaises(InvalidError) as cm:
            Mission([doc])
        self.assertIn("binary size -1 is negative", str(cm.exception))
        self.assertIn('match_implementation=["negative-size:yamcs"]',
                      str(cm.exception))
        # Yamcs's reading of it.
        m = Mission([doc], match_implementation=["negative-size:yamcs"])
        self.assertIsNotNone(m.top)

    def test_array_member(self):
        types = ('<ArrayParameterType name="Pair" arrayTypeRef="U8">'
                 '<DimensionList><Dimension><StartingIndex><FixedValue>0'
                 '</FixedValue></StartingIndex><EndingIndex><FixedValue>1'
                 '</FixedValue></EndingIndex></Dimension></DimensionList>'
                 '</ArrayParameterType><AggregateParameterType name="H">'
                 '<MemberList><Member name="V" typeRef="Pair"/></MemberList>'
                 '</AggregateParameterType>')
        doc = one_packet_doc(types=types, l_type="H")
        # Laid out packed, as any member, with no option (contradictory
        # 77).
        self.assertIsNotNone(Mission([doc]).top)


def param(name: str, instance: int = 0, calibrated: bool = True) -> dict:
    """Builds a reference to a parameter of Sat, as the codec gives one.

    Args:
        name:       The parameter's name.
        instance:   Which instance.
        calibrated: Whether its calibrated value is read.

    Returns:
        The reference's dict.
    """
    return {"parameter": f"/Sat/{name}", "path": "", "instance": instance,
            "calibrated": calibrated}


def compare(left: dict, op: str, right: dict) -> dict:
    """Builds a comparison, as the codec gives one.

    Args:
        left:  The parameter compared.
        op:    The operator.
        right: What it is compared with.

    Returns:
        The comparison's dict.
    """
    return {"kind": "compare", "left": left, "op": op, "right": right}


def value(v: str) -> dict:
    """Builds a comparison's value, as the codec gives one.

    Args:
        v: The value, as written.

    Returns:
        The operand's dict.
    """
    return {"kind": "value", "value": v}


def seconds(n: int) -> dict:
    """Builds a duration of whole seconds, as the codec gives one.

    Args:
        n: The seconds.

    Returns:
        The duration's dict.
    """
    return {"negative": False, "years": 0, "months": 0, "days": 0, "hours": 0,
            "minutes": 0, "seconds": n, "nanoseconds": 0,
            "fixed_nanoseconds": n * 10**9}


class CommandingTest(unittest.TestCase):
    """A meta-command's verifiers, significances, transmission constraints,
    Interlock, parameters to set and alarm suspensions, as data, from
    tests/mission/commanding.xtce."""

    def setUp(self):
        self.m = Mission([(MISSION / "commanding.xtce").read_bytes()],
                         resolve_open=COMMANDING_READINGS)
        self.cmd = self.m.meta_command(self.m.top, "/Sat/Sub/Cmd")

    def test_each_kind_of_verifier(self):
        v = self.m.verifiers(self.cmd)
        self.assertEqual([(x["stage"], x["name"]) for x in v],
                         [("Accepted", ""), ("Execution", "Going"),
                          ("Execution", "Half"), ("Complete", "Done"),
                          ("Failed", "")])
        self.assertTrue(all(x["by"] == "/Sat/Sub/Cmd" for x in v))
        self.assertEqual(v[0]["condition"],
                         {"kind": "container", "name": "/Sat/Ack"})
        self.assertEqual(v[0]["window"],
                         {"kind": "times", "start": "PT1S", "stop": "PT5S",
                          "relative_to": "timeLastVerifierPassed",
                          "start_duration": seconds(1),
                          "stop_duration": seconds(5)})
        self.assertEqual(v[1]["condition"],
                         {"kind": "change", "parameter": param("F"),
                          "delta": 2.5})
        # No timeToStartChecking: the window's origin, under
        # check-window-start:window-origin (undefined 144).
        self.assertEqual(v[1]["window"]["start"], "PT0S")
        self.assertEqual(v[1]["window"]["start_duration"], seconds(0))
        self.assertEqual(v[1]["window"]["stop_duration"],
                         dict(seconds(0), minutes=1,
                              fixed_nanoseconds=60 * 10**9))
        self.assertEqual(v[1]["percent"],
                         {"kind": "parameter", "parameter": param("T"),
                          "slope": 0.5, "intercept": 0.0})
        self.assertEqual(
            v[2]["condition"],
            {"kind": "algorithm", "name": "Halfway",
             "inputs": [{"kind": "parameter", "name": "t",
                         "parameter": param("T", instance=-1)},
                        {"kind": "constant", "name": "k", "value": "2"}]})
        self.assertEqual(v[2]["percent"], {"kind": "fixed", "value": 50.0})
        raw_before = param("T", instance=-1, calibrated=False)
        self.assertEqual(
            v[3]["condition"],
            {"kind": "any",
             "conditions": [compare(param("Mode"), "==", value("On")),
                            {"kind": "all",
                             "conditions": [
                                 compare(raw_before, "<",
                                         {"kind": "parameter",
                                          "parameter": param("F")}),
                                 compare(param("On"), "!=", value("false"))]}]})
        self.assertEqual(
            v[3]["window"],
            {"kind": "algorithms", "start": "StartAt", "stop": "StopAt",
             "start_inputs": [{"kind": "parameter", "name": "F",
                               "parameter": param("F", calibrated=False)}],
             "stop_inputs": []})
        self.assertEqual(v[3]["arguments"], [("Op", "3")])
        self.assertEqual(v[3]["returns"], param("T"))
        self.assertIsNone(v[3]["percent"])
        self.assertIsNone(v[0]["returns"])
        self.assertEqual(v[4]["returns"], param("F"))
        self.assertEqual(
            v[4]["condition"],
            {"kind": "all",
             "conditions": [compare(param("T"), ">=", value("9"))]})

    def test_significances_in_force_the_default_first(self):
        """Base's DefaultSignificance, which Cmd's own overrides, isn't
        in force (the Element Description's Table 4-20), and so isn't
        given."""
        s = self.m.significance(self.cmd)
        self.assertEqual(
            [(x["by"], x["level"], x["reason"], x["at_risk"]) for x in s],
            [("/Sat/Sub/Cmd", "normal", "own", "/Sat/Sub"),
             ("/Sat/Sub/Cmd", "critical", None, "/Sat/Sub")])
        self.assertIsNone(s[0]["context"])
        self.assertEqual(s[1]["context"], compare(param("T"), "==", value("4")))
        self.assertEqual(self.m.default_significance(self.cmd), s[0])
        # The nearest DefaultSignificance alone, as the Element
        # Description's Table 4-20 says (incomplete 27).
        self.assertEqual(self.m.default_significances(self.cmd), [s[0]])

    def test_a_reason_left_out_is_told_from_one_given_empty(self):
        """A reasonForWarning left out is None; one given empty is ""."""
        self.assertIsNone(self.m.significance(self.cmd)[1]["reason"])
        ping = self.m.meta_command(self.m.top, "/Sat/Ping")
        self.assertEqual(self.m.default_significance(ping)["reason"], "")

    def test_significance_inheritance_is_no_open_issue(self):
        """significance-inheritance, which read whether a base's
        DefaultSignificance adds to a derived meta-command's, is gone:
        the Element Description settles it (incomplete 27)."""
        with self.assertRaises(ValueError):
            Mission([(MISSION / "commanding.xtce").read_bytes()],
                    resolve_open=[*COMMANDING_READINGS,
                                  "significance-inheritance:additive"])

    def test_significance_confirm_is_gone(self):
        """A significance says nothing of confirming (contradictory 91):
        the specification leaves that to the commanding system, and
        --resolve-open significance-confirm is gone."""
        doc = (MISSION / "commanding.xtce").read_bytes()
        m = Mission([doc], resolve_open=COMMANDING_READINGS)
        s = m.significance(m.meta_command(m.top, "/Sat/Sub/Cmd"))
        self.assertTrue(all("confirm_required" not in x for x in s))
        with self.assertRaises(ValueError) as e:
            Mission([doc],
                    resolve_open=[*COMMANDING_READINGS,
                                  "significance-confirm:confirm-optional"])
        self.assertIn("significance-confirm", str(e.exception))

    def test_check_window_start_reject(self):
        """--resolve-open check-window-start:reject (undefined 144)
        refuses a CheckWindow without timeToStartChecking;
        window-origin, the readings', is checked above."""
        doc = (MISSION / "commanding.xtce").read_bytes()
        with self.assertRaises(ValueError) as e:
            Mission([doc],
                    resolve_open=[*COMMANDING_READINGS,
                                  "check-window-start:reject"])
        self.assertIn("check-window-start:reject", str(e.exception))

    def test_constraints_the_bases_first(self):
        c = self.m.constraints(self.cmd)
        self.assertEqual(
            c,
            [{"by": "/Sat/Base",
              "condition": compare(param("On"), "==", value("true")),
              "arguments": [], "time_out": None, "suspendable": False,
              "time_out_duration": None, "send_when_true": False},
             {"by": "/Sat/Sub/Cmd",
              "condition": {
                  "kind": "all",
                  "conditions": [compare(param("Mode"), "==", value("On")),
                                 compare(param("T"), "<", value("2"))]},
              "arguments": [("Op", "7")], "time_out": "PT3S",
              "suspendable": True, "time_out_duration": seconds(3),
              "send_when_true": False}])

    def test_constraint_sense_yamcs(self):
        """Contradictory 64: --match-implementation constraint-sense:yamcs
        gives each constraint as holding the command until its condition
        is true, as Yamcs does; the default, holding it while the
        condition is true, is checked above. constraint-sense is no
        longer an issue --resolve-open names."""
        doc = (MISSION / "commanding.xtce").read_bytes()
        with self.assertRaises(ValueError) as e:
            Mission([doc],
                    resolve_open=[*COMMANDING_READINGS,
                                  "constraint-sense:block-when-true"])
        self.assertIn("constraint-sense", str(e.exception))
        m = Mission([doc], resolve_open=COMMANDING_READINGS,
                    match_implementation=["constraint-sense:yamcs"])
        c = m.constraints(m.meta_command(m.top, "/Sat/Sub/Cmd"))
        self.assertEqual([x["send_when_true"] for x in c], [True, True])

    def test_the_interlock(self):
        self.assertEqual(self.m.interlock(self.cmd),
                         {"by": "/Sat/Sub/Cmd", "scope": "/Sat",
                          "wait_for": "executing", "percent": 75.0,
                          "suspendable": True})

    def test_parameters_to_set_by_value_and_by_derivation(self):
        s = self.m.parameters_to_set(self.cmd)
        self.assertEqual(s[0],
                         {"by": "/Sat/Sub/Cmd", "parameter": param("Mode"),
                          "value": value("On"), "set_on": "accepted",
                          "failed_when": None, "check_alarm": False})
        raw_before = param("F", instance=-1, calibrated=False)
        self.assertEqual(
            s[1]["value"],
            {"kind": "derivation",
             "postfix": [{"kind": "this"},
                         {"kind": "parameter", "parameter": raw_before},
                         {"kind": "operator", "operator": "+"},
                         {"kind": "argument", "argument": "Op"},
                         {"kind": "operator", "operator": "*"}, value("2"),
                         {"kind": "operator", "operator": "-"}]})
        self.assertEqual((s[1]["parameter"], s[1]["set_on"]),
                         (param("T"), "executing"))
        self.assertEqual(len(s), 2)

    def test_set_on_failed_readings(self):
        """--resolve-open set-on-failed (undefined 154) and
        set-on-failed-unverified (undefined 155) on set-on-failed.xtce:
        each one's reject, the default, refuses a parameter to set at
        failed, and each reading that accepts it gives its failed_when;
        one at another stage has none."""
        doc = (MISSION / "set-on-failed.xtce").read_bytes()
        with self.assertRaises(ValueError) as e:
            Mission([doc])
        self.assertIn("set-on-failed:reject", str(e.exception))
        on = "set-on-failed:failed-verifier"
        with self.assertRaises(ValueError) as e:
            Mission([doc], resolve_open=[on])
        self.assertIn("set-on-failed-unverified:reject", str(e.exception))
        cases = [("never", "/Sat/Checked", "failed-verifier"),
                 ("never", "/Sat/Unchecked", "never"),
                 ("assumed", "/Sat/Unchecked", "at-release")]
        for unverified, name, when in cases:
            given = [on, "set-on-failed-unverified:" + unverified]
            m = Mission([doc], resolve_open=given)
            s = m.parameters_to_set(m.meta_command(m.top, name))
            self.assertEqual([(x["set_on"], x["failed_when"]) for x in s],
                             [("failed", when), ("complete", None)],
                             (name, unverified))

    def test_interlock_without_verifiers(self):
        """--resolve-open stage-without-verifier (incomplete 12) on
        interlock-no-verifier.xtce, whose meta-command Hold has no
        verifiers and an Interlock waiting for complete: reject, the
        default, refuses it, naming the Interlock and the setting that
        relaxes it; assumed reads the Interlock as given."""
        doc = (MISSION / "interlock-no-verifier.xtce").read_bytes()
        with self.assertRaises(ValueError) as e:
            Mission([doc])
        for says in ["stage-without-verifier:reject", "meta-command /Sat/Hold",
                     "its Interlock (given by /Sat/Hold)",
                     "verificationToWaitFor=\"complete\"", "assumed"]:
            self.assertIn(says, str(e.exception))
        m = Mission([doc], resolve_open=["stage-without-verifier:assumed"])
        self.assertEqual(m.interlock(m.meta_command(m.top, "/Sat/Hold")),
                         {"by": "/Sat/Hold", "scope": "/Sat",
                          "wait_for": "complete", "percent": None,
                          "suspendable": False})

    def test_alarm_suspensions(self):
        self.assertEqual(
            self.m.alarm_suspensions(self.cmd),
            [{"by": "/Sat/Sub/Cmd", "parameter": param("T"), "time": "PT10S",
              "trigger_on": "executing", "time_duration": seconds(10)},
             {"by": "/Sat/Sub/Cmd", "parameter": param("F"), "time": "PT1S",
              "trigger_on": "release", "time_duration": seconds(1)}])

    def test_a_meta_command_by_the_name_a_reference_gives(self):
        self.assertEqual(self.m.meta_command(self.m.top, "/Sat/Sub/Ping"),
                         self.m.meta_command(self.m.top, "/Sat/Ping"))

    def test_a_blocks_steps(self):
        seq = self.m.block(self.m.top, "/Sat/Sub/Seq")
        sub = self.m.space_system(self.m.top, "/Sat/Sub")
        self.assertEqual(self.m.block(sub, "Seq"), seq)
        self.assertEqual(self.m.block_path(seq), "/Sat/Sub/Seq")
        ping = self.m.meta_command(self.m.top, "/Sat/Ping")
        self.assertEqual(self.m.block_steps(seq),
                         [{"command": self.cmd, "arguments": [("Op", "5")]},
                          {"command": ping, "arguments": []},
                          {"command": self.cmd, "arguments": [("Op", "6")]}])
        with self.assertRaises(LookupError):
            self.m.block(self.m.top, "/Sat/Sub/Cmd")
        other = Mission([(MISSION / "commanding.xtce").read_bytes()],
                        resolve_open=COMMANDING_READINGS)
        for f in (other.block_path, other.block_steps, other.pack_block):
            with self.assertRaises(ValueError):
                f(seq)

    def test_a_blocks_packets(self):
        # Ambiguous 110: a packet for each step under block-packets:per-step,
        # one joining them under block-packets:joined.
        seq = self.m.block(self.m.top, "/Sat/Sub/Seq")
        per_step = self.m.pack_block(seq)
        self.assertEqual(len(per_step), 3)
        readings = [r for r in COMMANDING_READINGS
                    if not r.startswith("block-packets:")]
        joined = Mission([(MISSION / "commanding.xtce").read_bytes()],
                         resolve_open=readings + ["block-packets:joined"])
        seq = joined.block(joined.top, "/Sat/Sub/Seq")
        self.assertEqual(joined.pack_block(seq), [b"".join(per_step)])

    def test_a_container_has_none(self):
        ack = self.m.container(self.m.top, "/Sat/Ack")
        self.assertEqual(self.m.verifiers(ack), [])
        self.assertEqual(self.m.significance(ack), [])
        self.assertIsNone(self.m.default_significance(ack))
        self.assertEqual(self.m.default_significances(ack), [])
        self.assertEqual(self.m.constraints(ack), [])
        self.assertIsNone(self.m.interlock(ack))
        self.assertEqual(self.m.parameters_to_set(ack), [])
        self.assertEqual(self.m.alarm_suspensions(ack), [])

    def test_another_missions_node_is_refused(self):
        other = Mission([(MISSION / "commanding.xtce").read_bytes()],
                        resolve_open=COMMANDING_READINGS)
        for f in (other.verifiers, other.significance,
                  other.default_significance, other.default_significances,
                  other.constraints, other.interlock, other.parameters_to_set,
                  other.alarm_suspensions):
            with self.assertRaises(ValueError):
                f(self.cmd)


class ValidityWithholdTest(unittest.TestCase):
    """What a false ValidityCondition does to what its value feeds
    (undefined 119), on tests/mission/validity-withhold.xtce, as
    rust/tests/validity_withhold.rs tries it in the Rust and generated
    code."""

    BASE = ["calibrated-rounding:half-up"]
    # The packets: M, X, Y, Z and W. X is invalid in the first, M being
    # 0, and valid in the second.
    PACKETS = [bytes([0, 1, 9, 7, 3]), bytes([1, 1, 9, 7, 3])]
    VALID = (True, True, "critical", 30.0, 2.0, 100.0)
    # Each reading, with what it gives the first packet: X's and Z's
    # validity, Y's level, W, Sum and Saw.
    READINGS = [("validity-effect:no-alarm",
                 (False, True, "critical", 30.0, 2.0, 100.0)),
                ("validity-effect:withhold,withheld-input:absent",
                 (False, None, "warning", 30.0, None, -1.0)),
                ("validity-effect:withhold,withheld-input:skip",
                 (False, None, "warning", 30.0, None, None)),
                ("validity-effect:withhold-calibration,withheld-input:absent",
                 (False, None, "warning", 3.0, None, -1.0))]

    def read(self, flags: str) -> Mission:
        """Reads the mission under some readings, after BASE.

        Args:
            flags: The readings, as --resolve-open gives them.

        Returns:
            The mission.
        """
        doc = (MISSION / "validity-withhold.xtce").read_bytes()
        return Mission([doc], resolve_open=self.BASE + flags.split(","))

    def test_each_reading(self):
        """Each reading gives what the Rust tests expect."""
        for flags, first in self.READINGS:
            m = self.read(flags)
            m.set_algorithm("Seen",
                            lambda x: [-1.0 if x is None else x * 100.0])
            p = m.container(m.top, "/Sat/P")
            w = m.parameter(m.top, "/Sat/W")
            got = []
            for data in self.PACKETS:
                scratch = m.scratch()
                m.unpack(p, data, scratch)
                store = m.store()
                store.commit(scratch)
                (_, x), (_, z) = m.validity(scratch)
                ((_, y),) = m.alarms(scratch)
                (_, s), (_, saw) = m.derived(scratch)
                got.append((x, z, str(y), store.get(w), s, saw))
            self.assertEqual(got, [first, self.VALID], flags)

    def test_the_default_refuses(self):
        """The default refuses X's condition, naming what it feeds, and
        withheld-input's an algorithm given X."""
        with self.assertRaisesRegex(ValueError,
                                    "which feeds the algorithm giving "
                                    "Sum.*validity-effect:reject"):
            self.read("validity-effect:reject")
        with self.assertRaisesRegex(
                ValueError, "the algorithm giving Sum.*withheld-input:reject"):
            self.read("validity-effect:withhold")


class StringEscapesTest(unittest.TestCase):
    """A string initialValue's \\u escape is read as C reads a universal
    character name (ISO/IEC 9899:2024, 6.4.3) with no option, the Element
    Description settling that \\u is an escape (undefined 23, contradictory
    41); escapes C refuses are refused through Python too."""

    @staticmethod
    def doc(value: str) -> bytes:
        """Gives a document whose command Go sends a 64-bit UTF-8 string
        argument S, starting with an initialValue.

        Args:
            value: The initialValue, as written in the document.

        Returns:
            The document.
        """
        return ('<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" '
                'name="Sat"><CommandMetaData><ArgumentTypeSet>'
                f'<StringArgumentType name="T" initialValue="{value}">'
                '<StringDataEncoding encoding="UTF-8"><SizeInBits><Fixed>'
                '<FixedValue>64</FixedValue></Fixed><TerminationChar>00'
                '</TerminationChar></SizeInBits></StringDataEncoding>'
                '</StringArgumentType></ArgumentTypeSet><MetaCommandSet>'
                '<MetaCommand name="Go"><ArgumentList><Argument name="S" '
                'argumentTypeRef="T"/></ArgumentList><CommandContainer '
                'name="GoC"><EntryList><ArgumentRefEntry argumentRef="S"/>'
                '</EntryList></CommandContainer></MetaCommand>'
                '</MetaCommandSet></CommandMetaData></SpaceSystem>').encode()

    def read(self, value: str, resolve: list[str] | None = None) -> Mission:
        """Reads the document of doc, T's size counting its terminator
        (string-size-includes:counted-in, since undefined 12 is refused by
        default).

        Args:
            value:   T's initialValue, as written in the document.
            resolve: Further --resolve-open readings.

        Returns:
            The mission.
        """
        return Mission([self.doc(value)],
                       resolve_open=["string-size-includes:counted-in",
                                     *(resolve or [])])

    def packed(self, value: str, resolve: list[str]) -> bytes:
        """Packs command Go with S at its initialValue.

        Args:
            value:   S's initialValue, as written in the document.
            resolve: Further --resolve-open readings.

        Returns:
            The packed command.
        """
        m = self.read(value, resolve)
        return m.pack(m.meta_command(m.top, "/Sat/Go"), m.store())

    def test_u_is_read_with_no_option(self):
        for resolve in [[], ["string-escapes:full-escapes"]]:
            self.assertEqual(self.packed(r"a\u00e9\u0041", resolve),
                             b"a\xc3\xa9A\x00\x00\x00\x00")

    def test_too_few_digits_are_refused(self):
        with self.assertRaisesRegex(
                ValueError,
                r"\\u0e9, with 3 hexadecimal digits at the end of the value,"
                r" where \\u takes exactly four.*ISO/IEC 9899:2024, 6\.4\.3"):
            self.read(r"\u0e9")

    def test_a_surrogate_is_refused(self):
        with self.assertRaisesRegex(
                ValueError, r"\\uD800, naming D800, a surrogate code point"):
            self.read(r"\uD800")

    def test_big_u_is_refused_unless_full_escapes(self):
        with self.assertRaisesRegex(
                ValueError,
                r"\\U, that tcs-xtce doesn't read; "
                r'resolve_open=\["string-escapes:full-escapes"\]'):
            self.read(r"\U0001F600")
        self.assertEqual(
            self.packed(r"\U0001F600", ["string-escapes:full-escapes"]),
            b"\xf0\x9f\x98\x80\x00\x00\x00\x00")


class UnitsTest(unittest.TestCase):
    """Mission.units gives the Units of a slot's type, with the schema's
    defaults for the attributes not given, in document order, inherited
    from a base type."""

    DOC = b"""<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="U">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Plain">
        <UnitSet><Unit>m</Unit></UnitSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <FloatParameterType name="Given">
        <UnitSet>
          <Unit power="-2" factor="1E3" description="per area"
              form="raw">m</Unit>
        </UnitSet>
        <FloatDataEncoding sizeInBits="32"/>
      </FloatParameterType>
      <FloatParameterType name="Accel">
        <UnitSet>
          <Unit>m</Unit>
          <Unit power="-2" form="uncalibrated">s</Unit>
        </UnitSet>
        <FloatDataEncoding sizeInBits="32"/>
      </FloatParameterType>
      <IntegerParameterType name="Derived" baseType="Plain"/>
      <IntegerParameterType name="None">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="PlainP" parameterTypeRef="Plain"/>
      <Parameter name="GivenP" parameterTypeRef="Given"/>
      <Parameter name="AccelP" parameterTypeRef="Accel"/>
      <Parameter name="DerivedP" parameterTypeRef="Derived"/>
      <Parameter name="NoneP" parameterTypeRef="None"/>
    </ParameterSet>
  </TelemetryMetaData>
</SpaceSystem>"""

    # A Unit of m with the schema's defaults.
    METRE = {"text": "m", "power": 1.0, "factor": "1", "form": "calibrated",
             "description": None}

    def setUp(self):
        self.m = Mission([self.DOC])

    def units(self, name: str) -> list[dict]:
        """Gives a parameter's Units.

        Args:
            name: The parameter's name, in the SpaceSystem U.

        Returns:
            Its Units.
        """
        return self.m.units(self.m.parameter(self.m.top, f"/U/{name}"))

    def test_absent_attributes_take_the_schema_defaults(self):
        self.assertEqual(self.units("PlainP"), [self.METRE])

    def test_given_attributes_are_kept(self):
        self.assertEqual(self.units("GivenP"),
                         [{"text": "m", "power": -2.0, "factor": "1E3",
                           "form": "raw", "description": "per area"}])

    def test_several_units_keep_document_order(self):
        self.assertEqual(self.units("AccelP"),
                         [self.METRE,
                          {"text": "s", "power": -2.0, "factor": "1",
                           "form": "uncalibrated", "description": None}])

    def test_a_derived_type_inherits_its_base_types(self):
        self.assertEqual(self.units("DerivedP"), [self.METRE])

    def test_no_unit_set_gives_no_units(self):
        self.assertEqual(self.units("NoneP"), [])

    def test_another_missions_slot_is_refused(self):
        other = Mission([self.DOC])
        slot = other.parameter(other.top, "/U/PlainP")
        with self.assertRaises(ValueError):
            self.m.units(slot)


class UnitReadingsTest(unittest.TestCase):
    """A Unit's text with white space at an end, as unit-text-space reads
    it, and units as Yamcs inherits them (unit-inheritance:yamcs)."""

    DOC = b"""<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="U">
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Spaced">
        <UnitSet><Unit> m </Unit></UnitSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <IntegerParameterType name="Derived" baseType="Spaced"/>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="SpacedP" parameterTypeRef="Spaced"/>
      <Parameter name="DerivedP" parameterTypeRef="Derived"/>
    </ParameterSet>
  </TelemetryMetaData>
</SpaceSystem>"""

    def texts(self, m: Mission, name: str) -> list[str]:
        """Gives the texts of a parameter's Units.

        Args:
            m:    The mission.
            name: The parameter's name, in the SpaceSystem U.

        Returns:
            Each Unit's text.
        """
        return [u["text"] for u in m.units(m.parameter(m.top, f"/U/{name}"))]

    def test_white_space_at_an_end_is_refused_by_default(self):
        with self.assertRaisesRegex(ValueError, "unit-text-space"):
            Mission([self.DOC])

    def test_as_written_keeps_the_white_space(self):
        m = Mission([self.DOC], resolve_open=["unit-text-space:as-written"])
        self.assertEqual(self.texts(m, "SpacedP"), [" m "])

    def test_trim_drops_the_white_space_at_its_ends(self):
        m = Mission([self.DOC], resolve_open=["unit-text-space:trim"])
        self.assertEqual(self.texts(m, "SpacedP"), ["m"])
        self.assertEqual(self.texts(m, "DerivedP"), ["m"])

    def test_yamcs_never_inherits_units(self):
        m = Mission([self.DOC], resolve_open=["unit-text-space:trim"],
                    match_implementation=["unit-inheritance:yamcs"])
        self.assertEqual(self.texts(m, "DerivedP"), [])


class CommandAlarmCheckTest(unittest.TestCase):
    """The alarm of a value of a CommandMetaData's parameter type that is
    set rather than decoded, as --resolve-open command-alarm-check reads
    it (undefined 153): Lvl, whose type has a warning outside 0 to 10, is
    set by Cmd's ParameterToSet and packed by Cmd."""

    DOC = b"""<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="Sat">
  <CommandMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Level" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <DefaultAlarm><StaticAlarmRanges rangeForm="outside">
          <WarningRange minInclusive="0" maxInclusive="10"/>
        </StaticAlarmRanges></DefaultAlarm>
      </IntegerParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="Lvl" parameterTypeRef="Level"/>
    </ParameterSet>
    <ArgumentTypeSet>
      <IntegerArgumentType name="A8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerArgumentType>
    </ArgumentTypeSet>
    <MetaCommandSet>
      <MetaCommand name="Cmd">
        <ArgumentList>
          <Argument name="Op" argumentTypeRef="A8" initialValue="0"/>
        </ArgumentList>
        <CommandContainer name="CmdC"><EntryList>
          <ArgumentRefEntry argumentRef="Op"/>
          <ParameterRefEntry parameterRef="Lvl"/>
        </EntryList></CommandContainer>
        <ParameterToSetList>
          <ParameterToSet parameterRef="Lvl"><NewValue>5</NewValue>
          </ParameterToSet>
        </ParameterToSetList>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
</SpaceSystem>"""

    def set_alarms(self, m: Mission) -> list:
        """Sets Op to 1 and Lvl to 11 and gives the alarms of the values
        set.

        Args:
            m: The mission.

        Returns:
            What Mission.set_alarms gives.
        """
        cmd = m.meta_command(m.top, "/Sat/Cmd")
        store = m.store()
        store.set(m.argument(cmd, "Op"), 1)
        store.set(m.parameter(m.top, "/Sat/Lvl"), 11)
        return m.set_alarms(cmd, store)

    def check_alarm(self, m: Mission) -> bool:
        """Gives whether Lvl's ParameterToSet asks for its alarm.

        Args:
            m: The mission.

        Returns:
            Its check_alarm.
        """
        (s,) = m.parameters_to_set(m.meta_command(m.top, "/Sat/Cmd"))
        return s["check_alarm"]

    def test_reject_refuses_the_document_by_default(self):
        with self.assertRaisesRegex(ValueError, "command-alarm-check"):
            Mission([self.DOC])

    def test_on_set_checks_the_alarm_of_a_value_set(self):
        m = Mission([self.DOC], resolve_open=["command-alarm-check:on-set"])
        self.assertTrue(self.check_alarm(m))
        self.assertEqual(self.set_alarms(m), [("Lvl", "warning")])

    def test_decode_only_refuses_to_check_a_value_set(self):
        m = Mission([self.DOC],
                    resolve_open=["command-alarm-check:decode-only"])
        self.assertFalse(self.check_alarm(m))
        with self.assertRaisesRegex(UnsupportedError,
                                    "command-alarm-check:on-set"):
            self.set_alarms(m)


class MetadataTest(unittest.TestCase):
    """What SpaceSystems say of themselves, AncillaryData,
    ParameterProperties, algorithms, an integer type's own sizeInBits and
    a string type's characterWidth, all of Unicode where it is left
    out."""

    DOC = b"""<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
    name="M" systemType="asset" assetType="lander">
  <AncillaryDataSet>
    <AncillaryData name="owner" mimeType="text/csv">a,b</AncillaryData>
  </AncillaryDataSet>
  <Header validationStatus="Working"/>
  <TelemetryMetaData>
    <ParameterTypeSet>
      <IntegerParameterType name="Plain" sizeInBits="16">
        <AncillaryDataSet>
          <AncillaryData name="x" href="http://example.com">y</AncillaryData>
        </AncillaryDataSet>
        <IntegerDataEncoding sizeInBits="8"/>
      </IntegerParameterType>
      <StringParameterType name="Narrow" characterWidth="16">
        <StringDataEncoding encoding="UTF-16BE">
          <Variable maxSizeInBits="64">
            <TerminationChar>0000</TerminationChar>
          </Variable>
        </StringDataEncoding>
      </StringParameterType>
      <StringParameterType name="Open">
        <StringDataEncoding encoding="UTF-8">
          <Variable maxSizeInBits="64">
            <TerminationChar>00</TerminationChar>
          </Variable>
        </StringDataEncoding>
      </StringParameterType>
    </ParameterTypeSet>
    <ParameterSet>
      <Parameter name="PlainP" parameterTypeRef="Plain">
        <ParameterProperties dataSource="local"/>
      </Parameter>
      <Parameter name="NarrowP" parameterTypeRef="Narrow"/>
      <Parameter name="OpenP" parameterTypeRef="Open"/>
    </ParameterSet>
    <ContainerSet>
      <SequenceContainer name="B" abstract="true">
        <AncillaryDataSet>
          <AncillaryData name="k">base</AncillaryData>
        </AncillaryDataSet>
        <EntryList/>
      </SequenceContainer>
      <SequenceContainer name="D">
        <AncillaryDataSet>
          <AncillaryData name="k">own</AncillaryData>
        </AncillaryDataSet>
        <EntryList/>
        <BaseContainer containerRef="B"/>
      </SequenceContainer>
    </ContainerSet>
    <AlgorithmSet>
      <CustomAlgorithm name="A">
        <AlgorithmText language="c">x++;</AlgorithmText>
      </CustomAlgorithm>
    </AlgorithmSet>
  </TelemetryMetaData>
  <CommandMetaData>
    <MetaCommandSet>
      <MetaCommand name="BaseC" abstract="true">
        <AncillaryDataSet>
          <AncillaryData name="k">base</AncillaryData>
        </AncillaryDataSet>
      </MetaCommand>
      <MetaCommand name="C">
        <AncillaryDataSet>
          <AncillaryData name="k">own</AncillaryData>
        </AncillaryDataSet>
        <BaseMetaCommand metaCommandRef="BaseC"/>
      </MetaCommand>
    </MetaCommandSet>
  </CommandMetaData>
  <SpaceSystem name="Sub"/>
</SpaceSystem>"""

    def mission(self, *readings: str) -> Mission:
        """Reads DOC with tcs-xtce 0's readings and then those given.

        Args:
            readings: Further --resolve-open readings.

        Returns:
            The mission.
        """
        return Mission([self.DOC], resolve_open=["all:tcsxtce-0", *readings])

    def setUp(self):
        self.m = self.mission()

    def slot(self, name: str):
        """Gives a parameter's slot.

        Args:
            name: The parameter's name, in the SpaceSystem M.

        Returns:
            Its slot.
        """
        return self.m.parameter(self.m.top, f"/M/{name}")

    def test_a_space_systems_information(self):
        m = self.m
        self.assertEqual(m.space_system_info(m.space_system(m.top, "/M")),
                         {"classification": "NotClassified",
                          "system_type": "asset", "asset_type": "lander"})
        self.assertEqual(m.space_system_info(m.space_system(m.top, "/M/Sub")),
                         {"classification": None, "system_type": "unknown",
                          "asset_type": "unknown"})
        self.assertIsNone(m.space_system_info(m.top))

    def test_ancillary_data(self):
        m = self.m
        ss = m.item(m.top, "SpaceSystem", "/M")
        self.assertEqual(m.ancillary_data(ss),
                         [{"name": "owner", "value": "a,b",
                           "mime_type": "text/csv", "href": None}])
        t = m.item(m.top, "ParameterType", "/M/Plain")
        self.assertEqual(m.ancillary_data(t),
                         [{"name": "x", "value": "y", "mime_type": "text/plain",
                           "href": "http://example.com"}])
        p = m.item(m.top, "Parameter", "/M/NarrowP")
        self.assertEqual(m.ancillary_data(p), [])

    def test_derived_items_have_their_own_then_their_bases(self):
        m = self.m
        for kind, path in (("Container", "/M/D"), ("MetaCommand", "/M/C")):
            values = [a["value"]
                      for a in m.ancillary_data(m.item(m.top, kind, path))]
            self.assertEqual(values, ["own", "base"], path)

    def test_an_unknown_kind_or_path_is_refused(self):
        with self.assertRaisesRegex(ValueError, "ParameterType"):
            self.m.item(self.m.top, "Nothing", "/M/Plain")
        with self.assertRaises(LookupError):
            self.m.item(self.m.top, "Parameter", "/M/Plain")

    def test_parameter_properties(self):
        m = self.m
        p = m.item(m.top, "Parameter", "/M/PlainP")
        self.assertEqual(m.parameter_properties(p),
                         {"data_source": "local", "read_only": False,
                          "persistence": True})
        n = m.item(m.top, "Parameter", "/M/NarrowP")
        self.assertIsNone(m.parameter_properties(n))
        with self.assertRaisesRegex(ValueError, "isn't a parameter"):
            m.parameter_properties(m.item(m.top, "Algorithm", "/M/A"))

    def test_algorithm_info(self):
        m = self.m
        a = m.item(m.top, "Algorithm", "/M/A")
        self.assertEqual(m.algorithm_info(a),
                         {"thread": False,
                          "text": {"language": "c", "text": "x++;"}})
        with self.assertRaisesRegex(ValueError, "isn't an algorithm"):
            m.algorithm_info(m.item(m.top, "Parameter", "/M/PlainP"))

    def test_integer_size(self):
        self.assertEqual(self.m.integer_size(self.slot("PlainP")), 16)
        with self.assertRaisesRegex(ValueError, "isn't an integer type"):
            self.m.integer_size(self.slot("NarrowP"))

    def test_a_given_character_width(self):
        self.assertEqual(self.m.character_width(self.slot("NarrowP")), 16)
        with self.assertRaisesRegex(ValueError, "isn't a string type"):
            self.m.character_width(self.slot("PlainP"))

    def test_an_absent_character_width_is_all_of_unicode(self):
        self.assertEqual(self.m.character_width(self.slot("OpenP")), "unicode")


# Containers whose checks name no field: Crc's CRC, its attributes left
# out, and Par's Parity, counted from the end; and Placed, whose sum8
# Checksum names its field.
CHECKS = b"""<SpaceSystem name="Demo"
    xmlns="http://www.omg.org/spec/XTCE/20250214"><TelemetryMetaData>
  <ParameterTypeSet>
    <IntegerParameterType name="U32" signed="false" sizeInBits="32">
      <IntegerDataEncoding sizeInBits="32"/></IntegerParameterType>
    <IntegerParameterType name="U8" signed="false" sizeInBits="8">
      <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
    <Parameter name="d" parameterTypeRef="U32"/>
    <Parameter name="s" parameterTypeRef="U8"/>
  </ParameterSet>
  <ContainerSet>
    <SequenceContainer name="Crc">
      <BinaryEncoding><ErrorDetectCorrect>
        <CRC width="8"><Polynomial>07</Polynomial></CRC>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList><ParameterRefEntry parameterRef="d"/></EntryList>
    </SequenceContainer>
    <SequenceContainer name="Par">
      <BinaryEncoding><ErrorDetectCorrect>
        <Parity type="Even" reference="end"/>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList><ParameterRefEntry parameterRef="d"/></EntryList>
    </SequenceContainer>
    <SequenceContainer name="Placed">
      <BinaryEncoding><ErrorDetectCorrect>
        <Checksum name="sum8" parameterRef="s"/>
      </ErrorDetectCorrect></BinaryEncoding>
      <EntryList><ParameterRefEntry parameterRef="d"/>
        <ParameterRefEntry parameterRef="s"/></EntryList>
    </SequenceContainer>
  </ContainerSet></TelemetryMetaData></SpaceSystem>"""

# The readings CHECKS is read with, but check-location's.
CHECKS_READINGS = ["checksum-sum:octets", "check-span:to-field"]


class ContainerChecksTest(unittest.TestCase):
    """Mission.container_checks: a container's checks, as written with the
    schema's defaults filled in, kept under --resolve-open
    check-location:ignore though they are then unused (undefined 104)."""

    def setUp(self):
        self.m = Mission(
            [CHECKS], resolve_open=["check-location:ignore"] + CHECKS_READINGS)

    def checks(self, path: str) -> list[dict]:
        """Gives a container's checks.

        Args:
            path: The container's path.

        Returns:
            Its checks.
        """
        return self.m.container_checks(self.m.container(self.m.top, path))

    def test_an_unplaced_check_is_given_as_written_under_ignore(self):
        self.assertEqual(self.checks("/Demo/Crc"),
                         [{"algorithm": "CRC", "checksum": None,
                           "reference": "start", "reflect_data": False,
                           "reflect_remainder": False, "parameter": None}])
        self.assertEqual(self.checks("/Demo/Par"),
                         [{"algorithm": "Parity", "checksum": None,
                           "reference": "end", "reflect_data": None,
                           "reflect_remainder": None, "parameter": None}])

    def test_a_placed_check_gives_its_field(self):
        placed = self.m.container(self.m.top, "/Demo/Placed")
        [c] = self.m.container_checks(placed)
        self.assertEqual((c["algorithm"], c["checksum"]), ("Checksum", "sum8"))
        self.assertEqual(c["parameter"], self.m.entry(placed, "s"))

    def test_an_unplaced_check_is_refused_under_reject(self):
        with self.assertRaisesRegex(Exception, "check-location"):
            Mission([CHECKS],
                    resolve_open=["check-location:reject"] + CHECKS_READINGS)


class IncludedAssignmentsTest(unittest.TestCase):
    """Mission.included_assignments on the demo mission: SetLimits holds
    Limits' container plainly, whose LimitKind the codec writes under
    every reading of --resolve-open included-assignment, then where Both
    holds, whose LimitKind the application sets under checked and the
    codec writes under fixed (undefined 39)."""

    def test_each_reading(self):
        doc = (MISSION / "demo.xtce").read_bytes()
        for reading, set_by in [("checked", "application"), ("fixed", "codec")]:
            with self.subTest(reading=reading):
                m = Mission([doc],
                            resolve_open=DEMO_READINGS
                            + ["included-assignment:" + reading])
                sl = m.meta_command(m.top, "/Demo/SetLimits")
                plain, cond = m.included_assignments(sl)
                self.assertEqual(plain,
                                 {"argument": "LimitsContainer[0].LimitKind",
                                  "by": "/Demo/Limits", "value": "7",
                                  "set_by": "codec", "slot": None})
                self.assertEqual((cond["argument"], cond["set_by"]),
                                 ("LimitsContainer[1].LimitKind", set_by))
                if set_by == "application":
                    self.assertEqual(cond["slot"],
                                     m.entry(sl,
                                             "LimitsContainer[1].LimitKind"))
                else:
                    self.assertIsNone(cond["slot"])
                limits = m.meta_command(m.top, "/Demo/Limits")
                self.assertEqual(m.included_assignments(limits), [])



class CalibratorThisTest(unittest.TestCase):
    """--match-implementation calibrator-this:yamcs reads a calibrator's
    ThisParameterOperand as the raw value being calibrated, as Yamcs
    5.14.2 does (ambiguous 5), on tests/mission/calibrator-this.xtce; the
    schema makes it a calibrated value, which calibrated-self refuses by
    default."""

    READINGS = ["calibrated-rounding:half-up", "argument-no-value:zero"]

    def test_refused_without_it(self):
        doc = (MISSION / "calibrator-this.xtce").read_bytes()
        with self.assertRaises(ValueError) as e:
            Mission([doc], resolve_open=self.READINGS)
        self.assertIn("calibrated-self:reject", str(e.exception))
        self.assertIn("calibrator-this:yamcs", str(e.exception))

    def test_each_place_calibrates_the_raw_value(self):
        doc = (MISSION / "calibrator-this.xtce").read_bytes()
        m = Mission([doc], resolve_open=self.READINGS,
                    match_implementation=["calibrator-this:yamcs"])
        p = m.container(m.top, "/Sat/P")
        scratch = m.scratch()
        m.unpack(p, bytes([1, 2, 3, 4, 5, 6, 7, 8]), scratch)
        store = m.store()
        store.commit(scratch)
        got = [store.get(m.parameter(m.top, "/Sat/" + n))
               for n in ["X", "Y", "K", "G.Hi", "R[0]", "R[1]"]]
        self.assertEqual(got, [9.0, 13.0, 40.0, 25.0, 29.0, 33.0])
        c = m.meta_command(m.top, "/Sat/C")
        scratch = m.scratch()
        m.unpack(c, bytes([3]), scratch)
        store = m.store()
        store.commit(scratch)
        self.assertEqual(store.get(m.argument(c, "A")), 13.0)

if __name__ == "__main__":
    unittest.main()
