"""Tests of --resolve-open: its parsing, each issue's resolutions in the
generated Python codecs and the run-time codec, and the values Yamcs and
space_packet_parser gave for tests/interop's documents, which tcs-xtce must
give with the resolutions that copy them."""

import dataclasses
import sys
import types
import unittest
from pathlib import Path

import tcs_xtce
from tcs_xtce.binding.wrap import wrap
from tcs_xtce.compiler import emit_c, emit_python, emit_rust
from tcs_xtce.compiler import resolve
from tcs_xtce.compiler.compile import compile_documents
from tcs_xtce.compiler.model import Unsupported
from tcs_xtce.dynxtce import Mission
from tcsxtce import packet
from tcsxtce.packet import PacketError

INTEROP = Path(__file__).resolve().parents[2] / "tests" / "interop"
NS = "http://www.omg.org/spec/XTCE/20250214"

# The resolutions that make tcs-xtce read as each implementation does, as
# the manual lists them.
YAMCS = ("bit-order:ignore,little-endian:yamcs,byte-order-mark:yamcs,"
         "fixed-value-short:refuse,container-size:none,base-type:yamcs,"
         "alarm-bounds:yamcs,command-base:yamcs,name-path:yamcs")
SPP = ("bit-order:ignore,little-endian:spp,byte-order-mark:none,"
       "charset-byte-order:byte-order")


def generated(text: str, flags: str = "", name: str = "gen"):
    """Compiles an XTCE document to Python and loads the module.

    Args:
        text:  The document.
        flags: A --resolve-open value.
        name:  The module's name.

    Returns:
        The module, and the compiled mission.
    """
    root = tcs_xtce.Document.from_bytes(text.encode()).root
    m = compile_documents([root], resolve=resolve.parse([flags]))
    src = wrap(emit_python.emit(m, "test.xtce"), "python")
    mod = types.ModuleType(name)
    sys.modules[name] = mod
    exec(compile(src, f"{name}.py", "exec"), mod.__dict__)
    return mod, m


def values(p) -> list:
    """Gives a decoded packet's field values.

    Args:
        p: The packet.

    Returns:
        Its fields' values, in order.
    """
    return [getattr(p, f.name) for f in dataclasses.fields(p)]


def mission(tm: str = "", tc: str = "") -> str:
    """Builds a document of one SpaceSystem, Sat.

    Args:
        tm: The TelemetryMetaData's content.
        tc: The CommandMetaData's content.

    Returns:
        The document.
    """
    tm = f"<TelemetryMetaData>{tm}</TelemetryMetaData>" if tm else ""
    tc = f"<CommandMetaData>{tc}</CommandMetaData>" if tc else ""
    return f'<SpaceSystem xmlns="{NS}" name="Sat">{tm}{tc}</SpaceSystem>'


def container(types_: str, params: str, entries: str, binary: str = "") -> str:
    """Builds a document with one telemetry container, P.

    Args:
        types_:  The ParameterTypeSet's content.
        params:  The ParameterSet's content.
        entries: The container's EntryList content.
        binary:  The container's BinaryEncoding, or "".

    Returns:
        The document.
    """
    return mission(tm=f"<ParameterTypeSet>{types_}</ParameterTypeSet>"
                      f"<ParameterSet>{params}</ParameterSet><ContainerSet>"
                      f'<SequenceContainer name="P">{binary}'
                      f'<EntryList>{entries}</EntryList></SequenceContainer>'
                      '</ContainerSet>')


U = ('<IntegerParameterType name="U{0}" signed="false"><IntegerDataEncoding '
     'sizeInBits="{0}"/></IntegerParameterType>')


class ParseTests(unittest.TestCase):
    def test_items_and_errors(self):
        r = resolve.parse(["bit-order:ignore, little-endian:yamcs",
                           "little-endian:spp"])
        self.assertEqual(r.changed(), ["bit-order:ignore", "little-endian:spp"])
        self.assertEqual(r["overlap"], "overwrite")
        for bad, says in (("bit-order=ignore", "is not issue:resolution"),
                          ("nope:x", "no issue 'nope'"),
                          ("bit-order:maybe", "has no resolution 'maybe'")):
            with self.subTest(bad=bad):
                with self.assertRaises(Unsupported) as cm:
                    resolve.parse([bad])
                self.assertIn(says, str(cm.exception))
        with self.assertRaises(ValueError):
            Mission([mission()], resolve_open=["nope:x"])

    def test_the_generated_header_names_them(self):
        _, m = generated(mission(), "overlap:refuse")
        self.assertEqual(m.resolve_open, ["overlap:refuse"])


class InteropTests(unittest.TestCase):
    """The values Yamcs 5.14.1 and space_packet_parser 6.2.0 gave, which
    tools/ in tests/interop made."""

    def check(self, doc: str, flags: str, expected: str) -> None:
        """Decodes a document's vectors in both codecs and compares.

        Args:
            doc:      The document's name in tests/interop.
            flags:    The --resolve-open value.
            expected: The suffix of the file of values to compare with.
        """
        text = (INTEROP / f"{doc}.xtce").read_text()
        want = (INTEROP / f"{doc}.{expected}").read_text().splitlines()
        vectors = (INTEROP / f"{doc}.vectors").read_text().split()
        mod, _ = generated(text, flags, f"interop_{doc}_{expected}")
        m = Mission([text], resolve_open=[flags])
        got_gen, got_dyn = [], []
        for c in ("BeMsb", "BeLsb", "LeMsb", "LeLsb"):
            node = m.container(m.top, f"/Orders/{c}")
            slots = []
            while True:
                try:
                    path = f"/Orders/{c}F{len(slots)}"
                    slots.append(m.parameter(m.top, path))
                except Exception:
                    break
            for h in vectors:
                p = getattr(mod, c).decode(bytes.fromhex(h))
                got_gen.append(f"{c} {h}: "
                               + " ".join(f"{v:x}" for v in values(p)))
                if expected != "spp":
                    # space_packet_parser can't encode, and its values of
                    # more than a byte that isn't whole bytes may not fit
                    # their bits.
                    self.assertEqual(
                        values(getattr(mod, c).decode(p.to_bytes())), values(p),
                        f"{c} {h}")
                s, st = m.scratch(), m.store()
                m.unpack(node, bytes.fromhex(h), s)
                st.commit(s)
                got_dyn.append(f"{c} {h}: "
                               + " ".join(f"{st.get(x):x}" for x in slots))
        self.assertEqual(got_gen, want)
        self.assertEqual(got_dyn, want)

    def test_yamcs(self):
        for doc in ("orders", "aligned"):
            with self.subTest(doc=doc):
                self.check(doc, YAMCS, "yamcs")

    def test_space_packet_parser(self):
        for doc in ("orders", "aligned"):
            with self.subTest(doc=doc):
                self.check(doc, SPP, "spp")


class ResolutionTests(unittest.TestCase):
    def string_doc(self, cs: str, bo: str = "") -> str:
        """A container with one string of a character set, after an 8-bit
        size tag.

        Args:
            cs: The character set.
            bo: The byteOrder, or "".

        Returns:
            The document.
        """
        bo = f' byteOrder="{bo}"' if bo else ""
        return container('<StringParameterType name="T"><StringDataEncoding '
                         f'encoding="{cs}"{bo}><Variable maxSizeInBits="128">'
                         '<LeadingSize sizeInBitsOfSizeTag="8"/></Variable>'
                         '</StringDataEncoding></StringParameterType>',
                         '<Parameter name="S" parameterTypeRef="T"/>',
                         '<ParameterRefEntry parameterRef="S"/>')

    def test_byte_order_mark(self):
        for flags, cs, wire, bare in (
                ("", "UTF-16", "04feff0041", False),
                ("byte-order-mark:yamcs", "UTF-16", "04feff0041", True),
                ("byte-order-mark:yamcs", "UTF-32", "0400000041", True),
                ("byte-order-mark:none", "UTF-16", "020041", True),
                ("", "UTF-32", "080000feff00000041", False)):
            with self.subTest(flags=flags, cs=cs):
                mod, _ = generated(self.string_doc(cs), flags,
                                   f"bom{len(flags)}{cs[-2:]}")
                self.assertEqual(mod.P(s="A").to_bytes().hex(), wire)
                self.assertEqual(mod.P.decode(bytes.fromhex(wire)).s, "A")
                unit = 2 if "16" in cs else 4
                plain = bytes([unit]) + "A".encode(f"utf-{8 * unit}-be")
                if bare:
                    self.assertEqual(mod.P.decode(plain).s, "A")
                else:
                    with self.assertRaises(PacketError) as cm:
                        mod.P.decode(plain)
                    self.assertEqual(cm.exception.kind, "InvalidString")

    def test_fixed_string(self):
        doc = container('<StringParameterType name="T"><StringDataEncoding>'
                        '<SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>'
                        '</SizeInBits></StringDataEncoding>'
                        '</StringParameterType>',
                        '<Parameter name="S" parameterTypeRef="T"/>',
                        '<ParameterRefEntry parameterRef="S"/>')
        # The whole field, as the Green Book says, a shorter string padded
        # with zeros, as Yamcs writes it.
        mod, _ = generated(doc, "", "fs1")
        self.assertEqual(mod.P.decode(b"AB\0C").s, "AB\0C")
        self.assertEqual(mod.P(s="AB").to_bytes(), b"AB\0\0")
        m = Mission([doc])
        s, st = m.scratch(), m.store()
        m.unpack(m.container(m.top, "/Sat/P"), b"AB\0C", s)
        st.commit(s)
        self.assertEqual(st.get(m.parameter(m.top, "/Sat/S")), "AB\0C")
        # Or ending at the first zero byte, as a TerminationChar of 00.
        mod, _ = generated(doc, "fixed-string:zero", "fs2")
        self.assertEqual(mod.P.decode(b"AB\0C").s, "AB")
        m = Mission([doc], resolve_open=["fixed-string:zero"])
        s, st = m.scratch(), m.store()
        m.unpack(m.container(m.top, "/Sat/P"), b"AB\0C", s)
        st.commit(s)
        self.assertEqual(st.get(m.parameter(m.top, "/Sat/S")), "AB")

    def test_charset_byte_order(self):
        doc = self.string_doc("UTF-16LE", "mostSignificantByteFirst")
        mod, m = generated(doc, "", "cbo1")
        self.assertEqual(mod.P(s="A").to_bytes().hex(), "024100")
        self.assertTrue(any("UTF-16LE's own byte order" in w
                            for w in m.warnings), m.warnings)
        mod, m = generated(doc, "charset-byte-order:byte-order", "cbo2")
        self.assertEqual(mod.P(s="A").to_bytes().hex(), "020041")
        with self.assertRaises(Unsupported):
            generated(doc, "charset-byte-order:refuse", "cbo3")

    def command_doc(self, entries: str, binary: str = "") -> str:
        """A document with one meta-command, C, of one 8-bit argument A.

        Args:
            entries: Its container's entries after A.
            binary:  Its container's BinaryEncoding, or "".

        Returns:
            The document.
        """
        return mission(
            tc=('<ArgumentTypeSet><IntegerArgumentType name="U8" '
                'signed="false"><IntegerDataEncoding sizeInBits="8"/>'
                '</IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>'
                '<MetaCommand name="C"><ArgumentList><Argument name="A" '
                'argumentTypeRef="U8"/></ArgumentList><CommandContainer '
                f'name="CC">{binary}<EntryList><ArgumentRefEntry '
                f'argumentRef="A"/>{entries}</EntryList></CommandContainer>'
                '</MetaCommand></MetaCommandSet>'))

    def test_fixed_value_short(self):
        doc = self.command_doc('<FixedValueEntry binaryValue="01" '
                               'sizeInBits="16"/>')
        mod, _ = generated(doc, "", "fvs1")
        self.assertEqual(mod.C(a=7).to_bytes().hex(), "070001")
        with self.assertRaises(Unsupported) as cm:
            generated(doc, "fixed-value-short:refuse", "fvs2")
        self.assertIn("fewer than its 16 bits", str(cm.exception))

    def test_container_size(self):
        doc = self.command_doc("",
                               "<BinaryEncoding><SizeInBits><FixedValue>32"
                               "</FixedValue></SizeInBits></BinaryEncoding>")
        mod, _ = generated(doc, "", "cs1")
        self.assertEqual(mod.C(a=7).to_bytes().hex(), "07000000")
        mod, _ = generated(doc, "container-size:none", "cs2")
        self.assertEqual(mod.C(a=7).to_bytes().hex(), "07")

    def gap_doc(self) -> str:
        """A container of a 4-bit field, then an 8-bit one 4 bits later.

        Returns:
            The document.
        """
        return container(
            U.format(4) + U.format(8),
            '<Parameter name="A" parameterTypeRef="U4"/><Parameter name="B" '
            'parameterTypeRef="U8"/>',
            '<ParameterRefEntry parameterRef="A"/><ParameterRefEntry '
            'parameterRef="B"><LocationInContainerInBits '
            'referenceLocation="previousEntry"><FixedValue>4</FixedValue>'
            '</LocationInContainerInBits></ParameterRefEntry>')

    def test_unused_bits(self):
        doc = self.gap_doc()
        for flags, name in (("", "ub1"), ("unused-bits:check", "ub2")):
            mod, _ = generated(doc, flags, name)
            m = Mission([doc], resolve_open=[flags])
            node = m.container(m.top, "/Sat/P")
            self.assertEqual(values(mod.P.decode(bytes.fromhex("a055"))),
                             [10, 0x55])
            m.unpack(node, bytes.fromhex("a055"), m.scratch())
            if flags:
                with self.assertRaises(PacketError) as cm:
                    mod.P.decode(bytes.fromhex("a555"))
                self.assertEqual(cm.exception.kind, "Unused")
                with self.assertRaises(Exception) as cm:
                    m.unpack(node, bytes.fromhex("a555"), m.scratch())
                self.assertIn("aren't zero", str(cm.exception))
            else:
                self.assertEqual(values(mod.P.decode(bytes.fromhex("a555"))),
                                 [10, 0x55])
                m.unpack(node, bytes.fromhex("a555"), m.scratch())

    def test_unused_bits_at_the_end(self):
        doc = container(U.format(4),
                        '<Parameter name="A" parameterTypeRef="U4"/>',
                        '<ParameterRefEntry parameterRef="A"/>')
        mod, _ = generated(doc, "unused-bits:check", "ube")
        self.assertEqual(values(mod.P.decode(bytes.fromhex("a0"))), [10])
        with self.assertRaises(PacketError) as cm:
            mod.P.decode(bytes.fromhex("a1"))
        self.assertEqual(cm.exception.kind, "Unused")

    def test_overlap(self):
        doc = container(
            U.format(8),
            '<Parameter name="A" parameterTypeRef="U8"/><Parameter name="B" '
            'parameterTypeRef="U8"/>',
            '<ParameterRefEntry parameterRef="A"/><ParameterRefEntry '
            'parameterRef="B"><LocationInContainerInBits '
            'referenceLocation="previousEntry"><FixedValue>-4</FixedValue>'
            '</LocationInContainerInBits></ParameterRefEntry>')
        mod, _ = generated(doc, "", "ov1")
        # B is the last 4 bits of A and 4 more.
        self.assertEqual(values(mod.P.decode(bytes.fromhex("1234"))),
                         [0x12, 0x23])
        mod, _ = generated(doc, "overlap:refuse", "ov2")
        with self.assertRaises(PacketError) as cm:
            mod.P.decode(bytes.fromhex("1234"))
        self.assertEqual(cm.exception.kind, "BadPosition")
        m = Mission([doc], resolve_open=["overlap:refuse"])
        with self.assertRaises(Exception) as cm:
            m.unpack(m.container(m.top, "/Sat/P"), bytes.fromhex("1234"),
                     m.scratch())
        self.assertIn("before the packet start", str(cm.exception))

    def test_base_type(self):
        types_ = ('<IntegerParameterType name="I" signed="false">'
                  '<IntegerDataEncoding sizeInBits="16"/>'
                  '</IntegerParameterType><IntegerParameterType name="C" '
                  'baseType="I" signed="true"><IntegerDataEncoding '
                  'sizeInBits="8"/></IntegerParameterType>'
                  '<EnumeratedParameterType name="E"><IntegerDataEncoding '
                  'sizeInBits="8"/><EnumerationList><Enumeration value="1" '
                  'label="A"/></EnumerationList></EnumeratedParameterType>'
                  '<EnumeratedParameterType name="F" baseType="E">'
                  '<EnumerationList><Enumeration value="2" label="B"/>'
                  '</EnumerationList></EnumeratedParameterType>')
        doc = container(types_,
                        '<Parameter name="X" parameterTypeRef="C"/><Parameter '
                        'name="Y" parameterTypeRef="F"/>',
                        '<ParameterRefEntry parameterRef="X"/>'
                        '<ParameterRefEntry parameterRef="Y"/>')
        wire = bytes.fromhex("ffff01")
        # The Element Description's Tables 4-1 and 4-2: C's encoding and
        # signed="true" don't change I's, and F has both labels.
        mod, m = generated(doc, "", "bt1")
        p = mod.P.decode(wire)
        self.assertEqual((p.x, p.y.name), (0xFFFF, "A"))
        self.assertEqual(mod.P(x=1, y=mod.F.B).to_bytes().hex(), "000102")
        self.assertTrue(any("signed isn't its base type's" in w
                            for w in m.warnings))
        dm = Mission([doc])
        s, st = dm.scratch(), dm.store()
        dm.unpack(dm.container(dm.top, "/Sat/P"), wire, s)
        st.commit(s)
        self.assertEqual(st.get(dm.parameter(dm.top, "/Sat/X")), 0xFFFF)
        self.assertEqual(st.get(dm.parameter(dm.top, "/Sat/Y")), 1)
        # As Yamcs reads it: C's encoding is 8 bits, and F has only its
        # own label.
        mod, _ = generated(doc, "base-type:yamcs", "bt2")
        p = mod.P.decode(bytes.fromhex("ff02"))
        self.assertEqual((p.x, p.y.name), (0xFF, "B"))
        self.assertFalse(hasattr(mod.F, "A"))
        dm = Mission([doc], resolve_open=["base-type:yamcs"])
        s, st = dm.scratch(), dm.store()
        dm.unpack(dm.container(dm.top, "/Sat/P"), bytes.fromhex("ff02"), s)
        st.commit(s)
        self.assertEqual(st.get(dm.parameter(dm.top, "/Sat/X")), 0xFF)
        self.assertEqual(st.get(dm.parameter(dm.top, "/Sat/Y")), 2)

    def test_base_type_calibrators(self):
        types_ = ('<IntegerParameterType name="I" signed="false">'
                  '<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>'
                  '<IntegerParameterType name="C" baseType="I">'
                  '<IntegerDataEncoding sizeInBits="16"><DefaultCalibrator>'
                  '<PolynomialCalibrator><Term coefficient="2" exponent="1"/>'
                  '</PolynomialCalibrator></DefaultCalibrator>'
                  '</IntegerDataEncoding></IntegerParameterType>')
        doc = container(types_, '<Parameter name="X" parameterTypeRef="C"/>',
                        '<ParameterRefEntry parameterRef="X"/>')
        # The calibrator is C's, the 8 bits I's, with a warning.
        mod, m = generated(doc, "", "btc1")
        self.assertEqual(mod.P.decode(bytes.fromhex("03")).x, 6)
        self.assertTrue(any("data encoding it gives isn't" in w
                            for w in m.warnings))
        mod, _ = generated(doc, "base-type:yamcs", "btc2")
        self.assertEqual(mod.P.decode(bytes.fromhex("0003")).x, 6)
        # A type may not give an encoding its base type hasn't got.
        bare = container('<IntegerParameterType name="I"/>'
                         '<IntegerParameterType name="C" baseType="I">'
                         '<IntegerDataEncoding/></IntegerParameterType>',
                         '<Parameter name="X" parameterTypeRef="C"/>',
                         '<ParameterRefEntry parameterRef="X"/>')
        with self.assertRaises(Unsupported) as cm:
            generated(bare, "", "btc3")
        self.assertIn("its base type has none", str(cm.exception))
        with self.assertRaises(Exception) as cm:
            Mission([bare])
        self.assertIn("its base type has none", str(cm.exception))
        generated(bare, "base-type:yamcs", "btc4")
        Mission([bare], resolve_open=["base-type:yamcs"])

    def test_alarm_bounds(self):
        # The Element Description's example (4.3.2.3.7.2.1): "the normal
        # range is -5 < x < 5; the warning range is -20 < x <= -5 and
        # 5 <= x < 20; the critical range is x <= -20 and x >= 20".
        doc = container('<FloatParameterType name="F"><FloatDataEncoding '
                        'sizeInBits="32"/><DefaultAlarm><StaticAlarmRanges>'
                        '<WarningRange minInclusive="-5" maxInclusive="5"/>'
                        '<CriticalRange minInclusive="-20" maxInclusive="20"/>'
                        '</StaticAlarmRanges></DefaultAlarm>'
                        '</FloatParameterType>',
                        '<Parameter name="X" parameterTypeRef="F"/>',
                        '<ParameterRefEntry parameterRef="X"/>')
        cases = ((4.5, "NORMAL", "NORMAL"), (5.0, "WARNING", "NORMAL"),
                 (-5.0, "WARNING", "NORMAL"), (19.5, "WARNING", "WARNING"),
                 (20.0, "CRITICAL", "WARNING"), (-20.0, "CRITICAL", "WARNING"))
        for i, flags in enumerate(("", "alarm-bounds:yamcs")):
            mod, _ = generated(doc, flags, f"ab{i}")
            m = Mission([doc], resolve_open=[flags])
            for case in cases:
                x, want = case[0], case[1 + i]
                with self.subTest(flags=flags, x=x):
                    wire = mod.P(x=x).to_bytes()
                    ((_, level),) = mod.P.decode(wire).alarms()
                    self.assertEqual(level.name, want)
                    s = m.scratch()
                    m.unpack(m.container(m.top, "/Sat/P"), wire, s)
                    ((_, lv),) = m.alarms(s)
                    self.assertEqual((lv or "normal").upper(), want)

    def test_command_base(self):
        # Ping derives from Cmd, which places Op, and assigns Op 1, but its
        # CommandContainer has no BaseContainer.
        doc = mission(
            tc=('<ArgumentTypeSet><IntegerArgumentType name="U8" '
                'signed="false"><IntegerDataEncoding sizeInBits="8"/>'
                '</IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>'
                '<MetaCommand name="Cmd" abstract="true"><ArgumentList>'
                '<Argument name="Op" argumentTypeRef="U8"/></ArgumentList>'
                '<CommandContainer name="CmdC"><EntryList><ArgumentRefEntry '
                'argumentRef="Op"/></EntryList></CommandContainer>'
                '</MetaCommand><MetaCommand name="Ping"><BaseMetaCommand '
                'metaCommandRef="Cmd"><ArgumentAssignmentList>'
                '<ArgumentAssignment argumentName="Op" argumentValue="1"/>'
                '</ArgumentAssignmentList></BaseMetaCommand><CommandContainer '
                'name="PingC"><EntryList><FixedValueEntry binaryValue="AA" '
                'sizeInBits="8"/></EntryList></CommandContainer></MetaCommand>'
                '</MetaCommandSet>'))
        # Its container is "only inherited if the BaseContainer is
        # explicitly set" (Element Description, 4.4.5.2.3.4); as Yamcs
        # reads it, it is inherited anyway.
        for i, (flags, wire) in enumerate((("", "aa"),
                                           ("command-base:yamcs", "01aa"))):
            with self.subTest(flags=flags):
                mod, _ = generated(doc, flags, f"cb{i}")
                self.assertEqual(mod.Ping().to_bytes().hex(), wire)
                m = Mission([doc], resolve_open=[flags])
                ping = m.meta_command(m.top, "/Sat/Ping")
                self.assertEqual(m.pack(ping, m.store()).hex(), wire)

    def test_container_size_is_inherited(self):
        # The Element Description's Table 4-19: Kid, without a
        # BinaryEncoding, gets Hdr's 32 bits, which size the whole packet.
        def doc(abstract: str) -> str:
            """Hdr, of 32 bits, holding I, and Kid, from it, holding X.

            Args:
                abstract: Hdr's abstract attribute.

            Returns:
                The document.
            """
            return mission(
                tm=(f"<ParameterTypeSet>{U.format(8)}</ParameterTypeSet>"
                    '<ParameterSet><Parameter name="I" parameterTypeRef="U8"/>'
                    '<Parameter name="X" parameterTypeRef="U8"/>'
                    '</ParameterSet><ContainerSet><SequenceContainer '
                    f'name="Hdr" abstract="{abstract}"><BinaryEncoding>'
                    '<SizeInBits><FixedValue>32</FixedValue></SizeInBits>'
                    '</BinaryEncoding><EntryList><ParameterRefEntry '
                    'parameterRef="I"/></EntryList></SequenceContainer>'
                    '<SequenceContainer name="Kid"><EntryList>'
                    '<ParameterRefEntry parameterRef="X"/></EntryList>'
                    '<BaseContainer containerRef="Hdr"><RestrictionCriteria>'
                    '<Comparison parameterRef="I" value="1"/>'
                    '</RestrictionCriteria></BaseContainer>'
                    '</SequenceContainer></ContainerSet>'))
        mod, _ = generated(doc("true"), "", "csi1")
        self.assertEqual(mod.Kid(x=0xAA).to_bytes().hex(), "01aa0000")
        self.assertEqual(mod.Kid.decode(bytes.fromhex("01aa0000")).x, 0xAA)
        m = Mission([doc("true")])
        kid = m.container(m.top, "/Sat/Kid")
        s, st = m.scratch(), m.store()
        m.unpack(kid, bytes.fromhex("01aa0000"), s)
        st.commit(s)
        self.assertEqual(st.get(m.parameter(m.top, "/Sat/X")), 0xAA)
        self.assertEqual(m.pack(kid, st).hex(), "01aa0000")
        # A concrete Hdr would be a packet of 32 bits too, as would Kid.
        with self.assertRaises(Unsupported) as cm:
            generated(doc("false"), "", "csi2")
        self.assertIn("a SizeInBits on a concrete container", str(cm.exception))
        with self.assertRaises(Exception) as cm:
            Mission([doc("false")])
        self.assertIn("a SizeInBits on a concrete container", str(cm.exception))

    def test_restriction_criteria_in_commanding_fix_values(self):
        # "In CommandMetaData, RestrictionCriteria are assertions"
        # (Element Description, 4.4.5.2.4.8): K == 3 is written.
        doc = mission(
            tm=(f"<ParameterTypeSet>{U.format(8)}</ParameterTypeSet>"
                '<ParameterSet><Parameter name="K" parameterTypeRef="U8"/>'
                '</ParameterSet><ContainerSet><SequenceContainer name="Head">'
                '<EntryList><ParameterRefEntry parameterRef="K"/></EntryList>'
                '</SequenceContainer></ContainerSet>'),
            tc=('<MetaCommandSet><MetaCommand name="C"><CommandContainer '
                'name="CC"><EntryList><FixedValueEntry binaryValue="AA" '
                'sizeInBits="8"/></EntryList><BaseContainer '
                'containerRef="Head"><RestrictionCriteria><Comparison '
                'parameterRef="K" value="3"/></RestrictionCriteria>'
                '</BaseContainer></CommandContainer></MetaCommand>'
                '</MetaCommandSet>'))
        mod, _ = generated(doc, "", "rc1")
        self.assertEqual(mod.C().to_bytes().hex(), "03aa")
        self.assertEqual(mod.C.decode(bytes.fromhex("03aa")).to_bytes().hex(),
                         "03aa")
        m = Mission([doc])
        c = m.meta_command(m.top, "/Sat/C")
        self.assertEqual(m.pack(c, m.store()).hex(), "03aa")

    def test_repeat_count(self):
        # XTCE 1.3: "A Count of 1 indicates no repetition"; the Element
        # Description (5.3.3): "the original entry + (the original entry x
        # repeat count)", and 0 is no RepeatEntry.
        def doc(count: str) -> str:
            """A container of N, then X repeated by a Count.

            Args:
                count: The Count's content.

            Returns:
                The document.
            """
            return container(U.format(8),
                             '<Parameter name="N" parameterTypeRef="U8"/>'
                             '<Parameter name="X" parameterTypeRef="U8"/>',
                             '<ParameterRefEntry parameterRef="N"/>'
                             '<ParameterRefEntry parameterRef="X">'
                             f'<RepeatEntry><Count>{count}</Count>'
                             '</RepeatEntry></ParameterRefEntry>')
        fixed = doc("<FixedValue>2</FixedValue>")
        dyn = doc('<DynamicValue><ParameterInstanceRef parameterRef="N"/>'
                  '</DynamicValue>')
        for i, (flags, n) in enumerate((("", 2),
                                        ("repeat-count:green-book", 3))):
            with self.subTest(flags=flags):
                mod, _ = generated(fixed, flags, f"rc{i}")
                self.assertEqual(mod.P.decode(bytes(range(1, 5))).x,
                                 list(range(2, 2 + n)))
                mod, _ = generated(dyn, flags, f"rcd{i}")
                self.assertEqual(mod.P.decode(bytes([2, 7, 8, 9])).x,
                                 [7, 8, 9][:n])
                m = Mission([fixed], resolve_open=[flags])
                sc, st = m.scratch(), m.store()
                m.unpack(m.container(m.top, "/Sat/P"), bytes(range(1, 5)), sc)
                st.commit(sc)
                self.assertEqual(m.pack(m.container(m.top, "/Sat/P"), st),
                                 bytes(range(1, 2 + n)))
        # A Count of 0: refused as not positive, or a single X.
        zero = doc("<FixedValue>0</FixedValue>")
        with self.assertRaises(Unsupported):
            generated(zero, "", "rcz1")
        mod, _ = generated(zero, "repeat-count:green-book", "rcz2")
        self.assertEqual(mod.P.decode(bytes([1, 2])).x, 2)

    def test_range_form(self):
        # The schema's default rangeForm is outside; the Element
        # Description (4.3.2.3.7.6): "Inside, the default".
        doc = container(
            U.format(8).replace(
                "</IntegerParameterType>",
                "<DefaultAlarm><StaticAlarmRanges><WarningRange "
                'minInclusive="0" maxInclusive="10"/></StaticAlarmRanges>'
                '</DefaultAlarm></IntegerParameterType>'),
            '<Parameter name="X" parameterTypeRef="U8"/>',
            '<ParameterRefEntry parameterRef="X"/>')
        for i, (flags, at5, at20) in enumerate((("", "NORMAL", "WARNING"),
                                                ("range-form:inside", "WARNING",
                                                 "NORMAL"))):
            with self.subTest(flags=flags):
                mod, _ = generated(doc, flags, f"rf{i}")
                m = Mission([doc], resolve_open=[flags])
                for x, want in ((5, at5), (20, at20)):
                    ((_, level),) = mod.P.decode(bytes([x])).alarms()
                    self.assertEqual(level.name, want)
                    sc = m.scratch()
                    m.unpack(m.container(m.top, "/Sat/P"), bytes([x]), sc)
                    ((_, lv),) = m.alarms(sc)
                    self.assertEqual((lv or "normal").upper(), want)

    def test_instance_zero(self):
        # The Element Description (3.4.4): "An instance of zero means the
        # last decommutated value"; the schema: "the first value in a
        # container".  N is twice, then D, of N bytes.
        doc = container(
            U.format(8)
            + '<BinaryParameterType name="B"><BinaryDataEncoding><SizeInBits>'
              '<DynamicValue><ParameterInstanceRef parameterRef="N"/>'
              '<LinearAdjustment slope="8"/></DynamicValue></SizeInBits>'
              '</BinaryDataEncoding></BinaryParameterType>',
            '<Parameter name="N" parameterTypeRef="U8"/><Parameter name="D" '
            'parameterTypeRef="B"/>',
            '<ParameterRefEntry parameterRef="N"/><ParameterRefEntry '
            'parameterRef="N"/><ParameterRefEntry parameterRef="D"/>')
        wire = bytes.fromhex("0102aabb")
        for i, (flags, d) in enumerate((("", "aabb"),
                                        ("instance-zero:first", "aa"))):
            with self.subTest(flags=flags):
                mod, _ = generated(doc, flags, f"iz{i}")
                p = mod.P.decode(wire[:2 + len(d) // 2])
                self.assertEqual(p.d.hex(), d)
                m = Mission([doc], resolve_open=[flags])
                sc, st = m.scratch(), m.store()
                m.unpack(m.container(m.top, "/Sat/P"), wire[:2 + len(d) // 2],
                         sc)
                st.commit(sc)
                self.assertEqual(st.get(m.parameter(m.top, "/Sat/D")).hex(), d)

    def test_dynamic_container_matching_is_refused(self):
        # Main includes abstract Abs, from which CA derives: the Element
        # Description (4.3.4.8.5.2) would include CA if its criteria
        # match, which tcs-xtce doesn't do, so it refuses Main.
        def doc(abstract: str) -> str:
            """Main, including Abs, and CA, derived from Abs.

            Args:
                abstract: Abs's abstract attribute.

            Returns:
                The document.
            """
            return mission(
                tm=(f"<ParameterTypeSet>{U.format(8)}</ParameterTypeSet>"
                    '<ParameterSet><Parameter name="X" parameterTypeRef="U8"/>'
                    '<Parameter name="Id" parameterTypeRef="U8"/>'
                    '</ParameterSet><ContainerSet><SequenceContainer '
                    'name="Main"><EntryList><ContainerRefEntry '
                    'containerRef="Abs"/></EntryList></SequenceContainer>'
                    f'<SequenceContainer name="Abs" abstract="{abstract}">'
                    '<EntryList><ParameterRefEntry parameterRef="X"/>'
                    '</EntryList></SequenceContainer><SequenceContainer '
                    'name="CA"><EntryList><ParameterRefEntry '
                    'parameterRef="Id"/></EntryList><BaseContainer '
                    'containerRef="Abs"><RestrictionCriteria><Comparison '
                    'parameterRef="X" value="1"/></RestrictionCriteria>'
                    '</BaseContainer></SequenceContainer></ContainerSet>'))
        says = "dynamic container matching"
        with self.assertRaises(Unsupported) as cm:
            generated(doc("true"), "", "dm1")
        self.assertIn(says, str(cm.exception))
        with self.assertRaises(Exception) as cm:
            Mission([doc("true")])
        self.assertIn(says, str(cm.exception))
        # A concrete container is included as itself.
        mod, _ = generated(doc("false"), "", "dm2")
        self.assertEqual(mod.Main.decode(bytes([1])).x, 1)

    def rounded_doc(self, signed: str) -> str:
        """P holds C, an 8-bit integer calibrated as half its raw value,
        then F, a float on an 8-bit signed integer encoding.

        Args:
            signed: C's type's signed attribute.

        Returns:
            The document.
        """
        return container(
            f'<IntegerParameterType name="CT" signed="{signed}" sizeInBits="8">'
            '<IntegerDataEncoding sizeInBits="8" encoding="twosComplement">'
            '<DefaultCalibrator><PolynomialCalibrator><Term coefficient="0.5" '
            'exponent="1"/></PolynomialCalibrator></DefaultCalibrator>'
            '</IntegerDataEncoding></IntegerParameterType><FloatParameterType '
            'name="FT"><IntegerDataEncoding sizeInBits="8" '
            'encoding="twosComplement"/></FloatParameterType>',
            '<Parameter name="C" parameterTypeRef="CT"/><Parameter name="F" '
            'parameterTypeRef="FT"/>',
            '<ParameterRefEntry parameterRef="C"/><ParameterRefEntry '
            'parameterRef="F"/>')

    def test_rounding_in_the_runtime(self):
        r = packet
        for x, mode, want in (
                (2.5, r.ROUND_HALF_AWAY, 3), (-2.5, r.ROUND_HALF_AWAY, -3),
                (-0.5, r.ROUND_HALF_AWAY, -1), (2.5, r.ROUND_HALF_UP, 3),
                (-2.5, r.ROUND_HALF_UP, -2), (-0.5, r.ROUND_HALF_UP, 0),
                (0.5, r.ROUND_HALF_UP, 1), (2.7, r.ROUND_TRUNC, 2),
                (-2.7, r.ROUND_TRUNC, -2), (-0.5, r.ROUND_TRUNC, 0)):
            with self.subTest(x=x, mode=mode):
                self.assertEqual(r.rounded(x, mode, False), want)
        self.assertEqual(r.rounded(-3.7, r.ROUND_HALF_UP, True), 0)
        self.assertEqual(r.round_to_int(-3.7, 0, 256, "x", r.ROUND_HALF_UP), 0)
        self.assertEqual(r.float_to_int(-3.7, 8, "unsigned", "x",
                                        r.ROUND_HALF_UP), 0)
        for mode in (r.ROUND_HALF_AWAY, r.ROUND_TRUNC):
            with self.assertRaises(PacketError):
                r.float_to_int(-3.7, 8, "unsigned", "x", mode)

    def test_rounding(self):
        # As Yamcs does: a calibrated value half up (Math.round), a float
        # into an integer encoding without a calibrator towards zero; or
        # half away from zero everywhere.  Raw 5 is 2.5, fb -2.5, ff -0.5.
        for i, (flags, want) in enumerate(
                (("", {0x05: 3, 0xFB: -2, 0xFF: 0, 2.5: "0602", -2.5: "06fe"}),
                 ("rounding:half-away",
                  {0x05: 3, 0xFB: -3, 0xFF: -1, 2.5: "0603", -2.5: "06fd"}))):
            with self.subTest(flags=flags):
                doc = self.rounded_doc("true")
                mod, _ = generated(doc, flags, f"rnd{i}")
                m = Mission([doc], resolve_open=[flags])
                for raw in (0x05, 0xFB, 0xFF):
                    self.assertEqual(mod.P.decode(bytes([raw, 0])).c, want[raw])
                    sc, st = m.scratch(), m.store()
                    m.unpack(m.container(m.top, "/Sat/P"), bytes([raw, 0]), sc)
                    st.commit(sc)
                    self.assertEqual(st.get(m.parameter(m.top, "/Sat/C")),
                                     want[raw])
                for f in (2.5, -2.5):
                    self.assertEqual(mod.P(c=3, f=f).to_bytes().hex(), want[f])
                    st = m.store()
                    st.set(m.parameter(m.top, "/Sat/C"), 3)
                    st.set(m.parameter(m.top, "/Sat/F"), f)
                    self.assertEqual(m.pack(m.container(m.top, "/Sat/P"),
                                            st).hex(), want[f])
                # A negative calibrated value of an unsigned type, raw f9,
                # -3.5: 0 as Yamcs makes it, or out of range.
                doc = self.rounded_doc("false")
                mod, _ = generated(doc, flags, f"rndu{i}")
                if flags:
                    with self.assertRaises(PacketError) as cm:
                        mod.P.decode(bytes([0xF9, 0]))
                    self.assertEqual(cm.exception.kind, "OutOfRange")
                else:
                    self.assertEqual(mod.P.decode(bytes([0xF9, 0])).c, 0)

    def test_rounding_in_rust_and_c(self):
        # The generated Rust and C pass the chosen rounding to their
        # runtimes.
        doc = self.rounded_doc("true")
        root = tcs_xtce.Document.from_bytes(doc.encode()).root
        for flags, rust, c in (("", ("HalfUp", "Trunc"), ("HALF_UP", "TRUNC")),
                               ("rounding:half-away", ("HalfAway",),
                                ("HALF_AWAY",))):
            with self.subTest(flags=flags):
                m = compile_documents([root], resolve=resolve.parse([flags]))
                rs = emit_rust.emit(m, "test.xtce")
                cs = emit_c.emit(m, "test.xtce")
                for name in rust:
                    self.assertIn(f"pk::Rounding::{name})", rs)
                for name in c:
                    self.assertIn(f"XTCE_PK_ROUND_{name},", cs)
                for name in {"HalfAway", "HalfUp", "Trunc"} - set(rust):
                    self.assertNotIn(f"pk::Rounding::{name})", rs)


if __name__ == "__main__":
    unittest.main()
