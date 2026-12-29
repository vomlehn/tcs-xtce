"""Tests of tcsxtce_parse.dynxtce's current value table, Cvt, on
tests/mission/cvt.xtce: each field of an Entry, decoding and encoding
that read the table, who may set a value, earlier values, saving and
restoring, and the exception each refusal raises."""

import unittest
from pathlib import Path

from tcsxtce_parse.dynxtce import (Cvt, Entry, Mission, PacketError, SetError,
                                   UnsupportedError)

MISSION = Path(__file__).resolve().parents[2] / "tests" / "mission"
# The --resolve-open readings cvt.xtce is read with, as it says.
READINGS = ["no-value-yet-decode:false", "string-fixed-padding:keep-padding"]
TEXT = (MISSION / "cvt.xtce").read_bytes()


class CvtTest(unittest.TestCase):
    """The table, read through the bridge to the Rust one."""

    def setUp(self):
        """Reads the mission and makes a table and a scratch."""
        self.m = Mission([TEXT], resolve_open=READINGS)
        self.t = self.m.cvt()
        self.scratch = self.m.scratch()

    def slot(self, name: str):
        """Gives a parameter's slot.

        Args:
            name: Its name in SpaceSystem Cvt.

        Returns:
            The slot.
        """
        return self.m.parameter(self.m.top, f"/Cvt/{name}")

    def container(self, name: str):
        """Gives a container.

        Args:
            name: Its name in SpaceSystem Cvt.

        Returns:
            The container.
        """
        return self.m.container(self.m.top, f"/Cvt/{name}")

    def commit_a(self, q: int, n: int, time: int):
        """Unpacks a packet of A, reading the table, and commits it.

        Args:
            q:    Q's value.
            n:    N's value.
            time: The time to commit it with.
        """
        self.m.unpack_with(self.container("A"), bytes([q, n]) + b"abcd", self.t,
                           self.scratch)
        self.t.commit(self.scratch, time)

    def test_new_table_holds_initial_values(self):
        e = self.t.entry(self.slot("S"))
        self.assertIsInstance(e, Entry)
        self.assertEqual((e.value, e.state, e.origin, e.time, e.sequence),
                         (5, "initial", None, None, 0))
        e = self.t.entry(self.slot("Q"))
        self.assertEqual((e.value, e.raw, e.state, e.validity),
                         (None, None, "unset", "unjudged"))
        self.assertIsInstance(self.t, Cvt)

    def test_commit_records_each_field(self):
        self.commit_a(7, 1, 100)
        e = self.t.entry(self.slot("Q"))
        self.assertEqual((e.value, e.raw, e.state, e.origin),
                         (7, 7, "recorded", "packet"))
        self.assertEqual(e.node, self.container("A"))
        self.assertEqual((e.time, e.sequence), (100, 1))
        self.assertEqual(self.t.entry(self.slot("T")).value, "abcd")
        self.assertIn("sequence=1", repr(e))

    def test_decoding_reads_the_table(self):
        b = self.container("B")
        self.m.unpack_with(b, b"\x09", self.t, self.scratch)
        self.commit_a(1, 0, 1)
        with self.assertRaises(PacketError):
            self.m.unpack_with(b, b"\x09", self.t, self.scratch)
        self.assertEqual(
            self.m.classify_with(b, b"\x09\x04", self.t, self.scratch), b)
        self.t.commit(self.scratch, 2)
        self.assertEqual(self.t.entry(self.slot("Y")).value, 4)
        self.assertEqual(self.m.measure_with(b, b"\x09", self.t, self.scratch),
                         ("need", 1))

    def test_decoding_without_the_table_is_refused(self):
        with self.assertRaisesRegex(UnsupportedError, "unpack_with"):
            self.m.unpack(self.container("B"), b"\x09", self.scratch)

    def test_packing_reads_the_table(self):
        store = self.m.store()
        store.set(self.slot("X"), 9)
        b = self.container("B")
        self.assertEqual(self.m.pack_with(b, store, self.t), b"\x09")
        # A Y given where the table says it is left out would be lost.
        store.set(self.slot("Y"), 4)
        with self.assertRaises(PacketError):
            self.m.pack_with(b, store, self.t)
        self.commit_a(1, 0, 1)
        self.assertEqual(self.m.pack_with(b, store, self.t), b"\x09\x04")

    def test_set_records_its_origin(self):
        self.t.set(self.slot("Q"), 3, 50)
        e = self.t.entry(self.slot("Q"))
        self.assertEqual((e.value, e.raw, e.origin, e.time, e.node),
                         (3, 3, "operator", 50, None))

    def test_read_only_is_set_by_its_data_source(self):
        r = self.slot("R")
        with self.assertRaisesRegex(SetError, "^/Cvt/R: .*readOnly"):
            self.t.set(r, 3, 1)
        self.assertIsNone(self.t.entry(r).value)
        self.t.set(r, 3, 1, origin="data_source")
        self.assertEqual(self.t.entry(r).origin, "data_source")

    def test_set_refuses_another_origin(self):
        with self.assertRaisesRegex(ValueError, 'origin "packet"'):
            self.t.set(self.slot("Q"), 3, 1, origin="packet")

    def test_set_refuses_a_value_the_slot_cant_hold(self):
        with self.assertRaises(TypeError):
            self.t.set(self.slot("Q"), "x", 1)
        with self.assertRaises(SetError):
            self.t.set(self.slot("Q"), 256, 1)
        self.assertIsNone(self.t.entry(self.slot("Q")).value)

    def test_commit_needs_a_packet(self):
        with self.assertRaisesRegex(ValueError, "nothing to commit"):
            self.t.commit(self.m.scratch(), 1)

    def test_earlier_values_come_from_the_ring(self):
        n = self.slot("N")
        self.assertEqual(self.t.earlier(n, 1).state, "unset")
        self.commit_a(0, 1, 10)
        self.commit_a(0, 2, 20)
        e = self.t.earlier(n, 1)
        self.assertEqual((e.value, e.time, e.sequence), (1, 10, 1))
        self.m.unpack_with(self.container("H"), b"\x09\x04", self.t,
                           self.scratch)
        with self.assertRaisesRegex(ValueError, "^/Cvt/N: "):
            self.t.earlier(n, 2)
        with self.assertRaises(ValueError):
            self.t.earlier(self.slot("Q"), 1)

    def test_another_missions_slot_is_refused(self):
        other = Mission([TEXT], resolve_open=READINGS)
        with self.assertRaises(ValueError):
            self.t.entry(other.parameter(other.top, "/Cvt/Q"))

    def test_save_and_restore(self):
        self.commit_a(7, 1, 100)
        self.t.set(self.slot("V"), 6, 1)
        save = self.t.save()
        self.assertLessEqual(len(save), self.t.save_size())
        back = self.m.cvt_restored(save)
        e = back.entry(self.slot("Q"))
        self.assertEqual((e.value, e.raw, e.origin, e.time, e.sequence),
                         (7, 7, "restore", 100, 1))
        self.assertEqual(back.entry(self.slot("T")).value, "abcd")
        self.assertIsNone(back.entry(self.slot("V")).value)

    def test_restore_refuses_what_isnt_a_save(self):
        save = bytearray(self.t.save())
        save[0] ^= 1
        with self.assertRaisesRegex(ValueError, "at byte 0"):
            self.m.cvt_restored(bytes(save))
        save[0] ^= 1
        with self.assertRaisesRegex(ValueError, "at byte"):
            self.m.cvt_restored(bytes(save[:-1]))
        text = TEXT.replace(b'<Parameter name="Y"',
                            b'<Parameter name="Z" parameterTypeRef="U8"/>'
                            b'<Parameter name="Y"')
        other = Mission([text], resolve_open=READINGS)
        with self.assertRaisesRegex(ValueError,
                                    "its digest is .* and the mission's"):
            other.cvt_restored(bytes(save))

    def test_restore_refuses_a_save_under_other_readings(self):
        save = self.t.save()
        other = Mission([TEXT], resolve_open=READINGS
                        + ["withheld-across-packets:no-value"])
        with self.assertRaisesRegex(
                ValueError,
                "withheld-across-packets:reject.*"
                "withheld-across-packets:no-value"):
            other.cvt_restored(save)

    def test_history_depth_bounds_an_earlier_instance(self):
        # cvt.xtce reads the value of N one before the latest.
        Mission([TEXT], resolve_open=READINGS, history_depth=1)
        with self.assertRaisesRegex(ValueError, "history_depth"):
            Mission([TEXT], resolve_open=READINGS, history_depth=0)

    def test_a_room_for_no_parameter_is_refused(self):
        with self.assertRaisesRegex(ValueError,
                                    "session_room names /Cvt/Nope"):
            Mission([TEXT], resolve_open=READINGS,
                    session_room={"/Cvt/Nope": 4})


    def test_a_stated_room_bounds_a_session_string(self):
        # Name has no data encoding and nothing in its type bounds it.
        doc = (b'<?xml version="1.0" encoding="UTF-8"?>'
               b'<SpaceSystem name="S" '
               b'xmlns="http://www.omg.org/spec/XTCE/20250214">'
               b'<TelemetryMetaData><ParameterTypeSet>'
               b'<StringParameterType name="T"/></ParameterTypeSet>'
               b'<ParameterSet><Parameter name="Name" parameterTypeRef="T">'
               b'<ParameterProperties dataSource="local"/></Parameter>'
               b'</ParameterSet></TelemetryMetaData></SpaceSystem>')
        with self.assertRaisesRegex(ValueError, "session_room"):
            Mission([doc])
        m = Mission([doc], session_room={"/S/Name": 4})
        t = m.cvt()
        name = m.parameter(m.top, "/S/Name")
        t.set(name, "abcd", 1)
        self.assertEqual(t.entry(name).value, "abcd")
        with self.assertRaises(SetError):
            t.set(name, "abcde", 2)


if __name__ == "__main__":
    unittest.main()
