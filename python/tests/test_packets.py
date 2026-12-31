"""Tests of the packet codecs generated from tests/mission/demo.xtce."""

import dataclasses
import io
import math
import random
import struct
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "mission"))
MISSION = Path(__file__).resolve().parents[2] / "tests" / "mission"

import demo  # noqa: E402
from tcsxtce import ManagedBuffer  # noqa: E402
from tcsxtce.packet import (  # noqa: E402
    AlarmLevel, Batch, alarm_index, alarm_name, BitReader, BitWriter, Codec,
    FlagSync, PacketError, bcd_decode, bcd_encode, checksum, decode_text,
    encode_text, enum_value, float_decode, float_encode, float_to_raw,
    from_unsigned, math_op, read_string, spline_orders, to_signed, write_string)


def housekeeping(**kw) -> demo.Housekeeping:
    """Makes a valid Housekeeping packet.

    Args:
        **kw: Fields whose values replace the defaults.

    Returns:
        The packet.
    """
    args = dict(sec_hdr_flag=True, seq_flags=demo.SeqFlagsType.UNSEGMENTED,
                seq_count=42, mode=demo.ModeType.NOMINAL, temperature=25.0,
                battery_voltage=12.0, charging=True, bus_current=1.5,
                uptime=0x01020304, attitude=1.5, delta=-2, offset=-5, trim=-3)
    args.update(kw)
    return demo.Housekeeping(**args)


class PacketTests(unittest.TestCase):
    def kind(self, packet) -> str:
        with self.assertRaises(PacketError) as cm:
            packet.to_bytes()
        return cm.exception.kind

    def test_a_value_in_segments_inside_a_condition(self):
        # SegHalf's bytes around SegGap, there only when SegSel is 1.
        data = bytes.fromhex("09cdc02a00030112ab34")
        p = demo.SegChosen.decode(data)
        self.assertEqual((p.seg_sel, p.seg_half, p.seg_gap), (1, 0x1234, 0xab))
        self.assertEqual(p.to_bytes(), data)
        none = dataclasses.replace(p, packet_length=0, seg_sel=0, seg_half=None,
                                   seg_gap=None)
        self.assertEqual(none.to_bytes(), bytes.fromhex("09cdc02a000000"))
        self.assertEqual(self.kind(dataclasses.replace(p, seg_half=None)),
                         "Missing")

    def test_a_count_in_segments_is_worked_out_and_unchecked(self):
        # SegN's halves around SegNMid count SegItems, at most 2.
        data = bytes.fromhex("09cec02a00030ab20506")
        p = demo.SegCount.decode(data)
        self.assertEqual((p.seg_n_mid, p.seg_items), (0xab, [5, 6]))
        self.assertEqual(p.to_bytes(), data)
        # Too many items fail as with a count that isn't in segments.
        longer = dataclasses.replace(p, seg_items=[5, 6, 7])
        self.assertEqual(self.kind(longer), "BadSize")

    def test_alarm_names_and_indices(self):
        self.assertEqual(alarm_name("grid[][]", [2, 5]), "grid[2][5]")
        self.assertEqual(alarm_name("recs[].temp", [3]), "recs[3].temp")
        self.assertEqual(alarm_name("s.x", []), "s.x")
        # Two rows from 1 of three columns from 0: the last fastest.
        self.assertEqual(alarm_index(4, 6, [2, 3], [1, 0]), [2, 1])
        # One dimension whose count varies, from 5.
        self.assertEqual(alarm_index(3, 4, [0], [5]), [8])

    def test_members_and_elements_have_alarms_of_their_own(self):
        p = demo.MemberAlarmed(
            sec_hdr_flag=True, seq_flags=demo.SeqFlagsType.UNSEGMENTED,
            seq_count=42, ma_mode=0, ma_att=demo.MaAttType(roll=2.0, rate=10),
            ma_grid=[1, 2, 3, 4, 150, 6],
            ma_recs=[demo.MaRecType(id_=1, temp=60)],
            ma_probes=[demo.MaProbeType(gain0=1, gain1=101),
                       demo.MaProbeType(gain0=0, gain1=0)])
        levels = dict(p.alarms())
        self.assertEqual(levels["ma_grid[2][1]"], AlarmLevel.WARNING)
        self.assertEqual(levels["ma_grid[1][0]"], AlarmLevel.NORMAL)
        self.assertEqual(levels["ma_probes[0].gain1"], AlarmLevel.WARNING)
        self.assertEqual(levels["ma_recs[0].temp"], AlarmLevel.WARNING)
        self.assertNotIn("ma_recs[1].temp", levels)
        m = demo.AlarmMonitor()
        self.assertEqual(dict(p.monitor(m, 0.0))["ma_recs[0].temp"],
                         AlarmLevel.NORMAL)
        self.assertEqual(dict(p.monitor(m, 1.0))["ma_recs[0].temp"],
                         AlarmLevel.WARNING)

    def test_binary32_rounding(self):
        # The Rust and C runtimes must give the same bits.
        for x, raw in ((3.4028235e38, 0x7F7FFFFF), (-3.4028235e38, 0xFF7FFFFF),
                       (3.4028235677973362e38, 0x7F7FFFFF),
                       (3.4028235677973366e38, 0x7F800000), (1e39, 0x7F800000),
                       (-1e39, 0xFF800000)):
            self.assertEqual(float_to_raw(x, 32), raw, x)

    def test_inherited_constants(self):
        data = housekeeping().to_bytes()
        self.assertEqual(data[:2], b"\x08\x64")
        self.assertEqual(len(data), demo.Housekeeping.MAX_BYTES)
        hk = demo.CCSDSPacketKind.decode(data)
        self.assertIsInstance(hk, demo.Housekeeping)
        self.assertAlmostEqual(hk.temperature, 25.0, delta=0.5)
        self.assertEqual(hk.trim, -3)

    def test_dispatch(self):
        data = demo.ScienceHousekeeping(temperature=20.0,
                                        science_count=2**64 - 1).to_bytes()
        p = demo.CCSDSPacketKind.decode(data)
        self.assertIsInstance(p, demo.ScienceHousekeeping)
        self.assertEqual(p.science_count, 2**64 - 1)
        # Its base container's entries end before the packet does: decoding
        # ignores the bytes after them, and PacketLength, an ordinary field.
        self.assertEqual(demo.Housekeeping.decode(data).seq_count, p.seq_count)

    def test_encode_errors(self):
        self.assertEqual(self.kind(demo.ScienceHousekeeping(temperature=45.0)),
                         "Mismatch")
        self.assertEqual(self.kind(housekeeping(seq_count=1 << 14)),
                         "OutOfRange")
        self.assertEqual(self.kind(housekeeping(temperature=150.0)),
                         "Calibration")
        self.assertEqual(self.kind(housekeeping(offset=-2048)), "OutOfRange")
        self.assertEqual(self.kind(demo.Thermal()), "NotInvertible")

    def test_strings_and_binary(self):
        ev = demo.Event(origin="ORBIT", message="x" * 32, source="abc",
                        data_=b"\x01\x02\x03\x04")
        self.assertEqual(demo.Event.decode(ev.to_bytes()), ev)
        for change, kind in [(dict(message="x" * 33), "TooLong"),
                             (dict(origin="NINE BYTE"), "TooLong"),
                             (dict(origin="a\0b"), "InvalidString"),
                             (dict(data_=b"\x01\x02\x03"), "OutOfRange")]:
            self.assertEqual(self.kind(dataclasses.replace(ev, **change)), kind,
                             change)

    def test_commands(self):
        cmd = demo.Reboot(seq_count=6, packet_length=10, delay=30.0, force=True,
                          reason="maint")
        data = cmd.to_bytes()
        self.assertEqual(data.hex(), "112cc006000a02012c0100056d61696e74")
        self.assertEqual(demo.CCSDSCommandKind.decode(data), cmd)
        # A mode no label lists is refused, as --resolve-open
        # unlisted-enum:runtime-error, the default, asks.
        unlisted = enum_value(demo.ModeArgType, 9)
        self.assertIsNone(unlisted.label)
        with self.assertRaises(PacketError) as e:
            demo.SetMode(mode=unlisted).to_bytes()
        self.assertEqual(e.exception.kind, "InvalidValue")
        self.assertEqual(demo.ModeType(16).label, "Error")
        self.assertEqual(enum_value(demo.ModeType, 20).label, "Error")

    def test_initial_values_are_the_defaults(self):
        # Each argument starts with its initialValue, else its type's; a
        # string's C escapes are read, and binary data is padded on the
        # left to its size. An aggregate's and an array's are JSON: a
        # Member's own takes precedence over its type's, and an
        # argument's own over both.
        p = demo.Preset()
        self.assertEqual(
            (p.preset_count, p.preset_own, p.preset_level, p.preset_mode.label,
             p.preset_name, p.preset_flag, p.preset_tag, p.preset_pair.first,
             p.preset_pair.second, p.preset_pair_own.first,
             p.preset_pair_own.second, p.preset_list),
            (5, 6, 2.5, "Nominal", "ab\tc", True, b"\x00\xbe\xef", 9, 7, 9, 4,
             [1, 2, 3]))
        self.assertEqual(
            bytes(p.to_bytes()[7:]).hex(),
            "050640200000010004616209630100beef0907090401020309070907")
        # Each object gets lists and members of its own.
        p.preset_list.append(4)
        self.assertEqual(demo.Preset().preset_list, [1, 2, 3])
        # A fixed-size array whose elements have starting values starts
        # full, each element an object of its own; one whose elements
        # have none starts empty, to be filled.
        self.assertEqual([(e.first, e.second) for e in p.preset_fill],
                         [(9, 7), (9, 7)])
        p.preset_fill[0].first = 1
        self.assertEqual(p.preset_fill[1].first, 9)
        self.assertEqual(demo.Samples().valid, [])

    def test_packet_length_field(self):
        # The CCSDS length is an ordinary field: encoding writes what the
        # program sets, and decoding gives what the packet holds without
        # checking it against the packet's size.
        cmd = demo.Reboot(packet_length=1234, reason="maint")
        data = bytes(cmd.to_bytes())
        self.assertEqual(len(data), 17)
        self.assertEqual(int.from_bytes(data[4:6], "big"), 1234)
        self.assertEqual(demo.Reboot.decode(data), cmd)
        # Bytes after the packet's entries are ignored.
        self.assertEqual(demo.Reboot.decode(data + b"\xee\xee"), cmd)
        # Data that ends inside the entries is too short.
        with self.assertRaises(PacketError) as cm:
            demo.Reboot.decode(data[:15])
        self.assertEqual(cm.exception.kind, "Truncated")

    def test_codec_reuses_buffers(self):
        codec = Codec.for_packet(demo.CCSDSPacketKind)
        caps = (codec.input_capacity, codec.output_capacity)
        self.assertGreaterEqual(caps[1], demo.CCSDSPacketKind.MAX_BYTES)
        packets = [housekeeping(), demo.Event(data_=bytes(4)),
                   demo.ScienceHousekeeping()]
        for _ in range(100):
            for p in packets:
                with codec.encode(p) as v:
                    data = bytes(v)
                codec.load(data)
                back = codec.decode(demo.CCSDSPacketKind)
                with codec.encode(back) as v:
                    self.assertEqual(bytes(v), data)
        self.assertEqual((codec.input_capacity, codec.output_capacity), caps)

    def test_raw_comparisons_read_the_raw_values(self):
        data = bytes.fromhex(
            "0ab2c02a0014074040000000757075700105140102030405060708")
        p = demo.RawChosen.decode(data)
        # Raw RawCount 7 is 24 calibrated; raw RawLevel 64 is 12.
        self.assertEqual((p.raw_count, p.raw_level, p.raw_seven), (24, 12.0, 8))
        self.assertEqual(p.to_bytes(), data)
        # Calibrated 26 is raw 8, which RawChosen's criterion refuses once
        # the values are written.
        self.assertEqual(self.kind(dataclasses.replace(p, raw_count=26)),
                         "Mismatch")
        # RawFlag true is written as raw 1, which includes RawFlagOne.
        self.assertEqual(self.kind(dataclasses.replace(p, raw_flag_one=None)),
                         "Missing")

    def test_indirect_entry_not_chosen(self):
        # DwellSel chooses DwellTemp, which is written; a value given for
        # DwellVolt, which it didn't choose, would be lost, which
        # --resolve-open excluded-value:runtime-error, the default,
        # refuses (undefined 97).
        d = demo.Dwell(dwell_sel=demo.DwellSelType.DWELL_TEMP, dwell_temp=-5,
                       dwell_alias_sel=demo.DwellAliasSelType.V1, dwell_volt2=3,
                       dwell_end=9)
        back = demo.Dwell.decode(d.to_bytes())
        self.assertEqual((back.dwell_temp, back.dwell_volt2), (-5, 3))
        with self.assertRaises(PacketError) as cm:
            dataclasses.replace(d, dwell_volt=7).to_bytes()
        self.assertEqual(cm.exception.kind, "Excluded")
        self.assertEqual(cm.exception.what,
                         ("DwellVolt",
                          "/Demo/DwellSel == DwellTemp chose parameter "
                          "/Demo/DwellTemp for the IndirectParameterRefEntry "
                          "that could hold it"))
        self.assertIn("excluded-value:ignore", str(cm.exception))
        self.assertEqual(self.kind(dataclasses.replace(d, dwell_temp2=1)),
                         "Excluded")

    def test_include_condition(self):
        ev = demo.Event(sec_hdr_flag=True, data_=bytes(4), coarse_time=1.6e9,
                        fine_time=0.5)
        full = ev.to_bytes()
        self.assertEqual(demo.Event.decode(full).fine_time, 0.5)
        # A time stamp given without the flag would be lost: refused, as
        # --resolve-open excluded-value:runtime-error, the default, asks
        # (undefined 97).
        untimed = dataclasses.replace(ev, sec_hdr_flag=False)
        with self.assertRaises(PacketError) as cm:
            untimed.to_bytes()
        self.assertEqual(cm.exception.kind, "Excluded")
        self.assertEqual(cm.exception.what,
                         ("CoarseTime",
                          "its include condition /Demo/SecHdrFlag == true "
                          "doesn't hold"))
        self.assertIn("excluded-value:ignore", str(cm.exception))
        untimed = dataclasses.replace(untimed, coarse_time=None)
        self.assertEqual(self.kind(untimed), "Excluded")
        short = dataclasses.replace(untimed, fine_time=None).to_bytes()
        self.assertEqual(len(short) + 6, len(full))
        self.assertIsNone(demo.Event.decode(short).coarse_time)
        self.assertEqual(self.kind(dataclasses.replace(ev, fine_time=None)),
                         "Missing")

    def test_arrays_and_sizes_from_other_fields(self):
        s = demo.Samples(sec_hdr_flag=True, readings=[-1, 7],
                         grid=[1, 2, 3, 4, 5, 6],
                         valid=[True, False, False, True], label_size=4,
                         label_="abc", payload=b"\x5a")
        self.assertEqual(demo.Samples.decode(s.to_bytes()), s)
        # SampleCount and PayloadSize come from the data, which must fit them.
        self.assertEqual(s.to_bytes()[6], 2)
        for more in (dataclasses.replace(s, readings=[-1, 7, 3]),
                     dataclasses.replace(s, payload=b"")):
            self.assertEqual(demo.Samples.decode(more.to_bytes()), more)
        # Their ValidRanges allow 6 readings and 8 bytes.
        self.assertEqual(self.kind(dataclasses.replace(s, readings=[0] * 7)),
                         "BadSize")
        self.assertEqual(self.kind(dataclasses.replace(s, payload=bytes(9))),
                         "BadSize")
        # A count that the application sets must still match its data.
        self.assertEqual(self.kind(dataclasses.replace(s, valid=[True])),
                         "BadSize")
        self.assertEqual(self.kind(dataclasses.replace(s, label_size=11)),
                         "OutOfRange")
        self.assertEqual(self.kind(dataclasses.replace(s, label_="abcde")),
                         "TooLong")
        # A label that fills its size leaves no room for its terminator,
        # which must lie within it, under --resolve-open
        # missing-terminator:runtime-error, the default; and a packet whose
        # label holds none within its size is refused.
        self.assertEqual(self.kind(dataclasses.replace(s, label_="abcd")),
                         "TooLong")
        # Its label is "hello" in a size of 5 bytes.
        hello = bytes.fromhex(
            "08fac02a0013030001fffe7fff1234568a0ad0cad8d8de05bd5a")
        with self.assertRaises(PacketError) as cm:
            demo.Samples.decode(hello)
        self.assertEqual(cm.exception.kind, "Unterminated")
        self.assertEqual(cm.exception.what[0], "Label")
        self.assertIn("missing-terminator:fill-allocation", str(cm.exception))
        self.assertEqual(self.kind(dataclasses.replace(s, grid=None)),
                         "Missing")

        up = demo.Upload(words=[1, 2, 3], gains=[1.0, 2.5], tag_size=4,
                         tag="ab")
        self.assertEqual(demo.Upload.decode(up.to_bytes()), up)
        self.assertEqual(self.kind(dataclasses.replace(up, gains=[1.0])),
                         "BadSize")
        # Lists are not shared between instances.
        self.assertIsNot(demo.Upload().words, demo.Upload().words)

    def test_aggregates(self):
        target = demo.TargetType(id_=3, mode=demo.ModeType.SAFE, name_="a",
                                 where_=demo.PositionType(2, 3), weight0=1,
                                 weight1=2)
        t = demo.Targets(sec_hdr_flag=True, start=demo.PositionType(1, -1),
                         targets=[target], home=demo.PositionType(4, 5))
        self.assertEqual(demo.Targets.decode(t.to_bytes()), t)
        # Members are checked like fields.
        bad = dataclasses.replace(target, id_=16)
        self.assertEqual(self.kind(dataclasses.replace(t, targets=[bad])),
                         "OutOfRange")
        bad = dataclasses.replace(target, weight1=16)
        self.assertEqual(self.kind(dataclasses.replace(t, targets=[bad])),
                         "OutOfRange")
        self.assertEqual(self.kind(dataclasses.replace(t, home=None)),
                         "Missing")
        # Aggregates are not shared between instances.
        self.assertIsNot(demo.Targets().start, demo.Targets().start)

        g = demo.Goto(
            waypoint=demo.WaypointType(north=1.5, east=2.0, hold=True))
        self.assertEqual(demo.Goto.decode(g.to_bytes()), g)

    def test_calibrated_integers_and_sizes_from_the_packet_length(self):
        d = demo.Dump(sec_hdr_flag=True, packet_length=3, board_temp=25,
                      record_count=2, records=[7, 8])
        b = d.to_bytes()
        # Raw values: 25 = -100 + 125 and 2 = -4 + 12 / 2.
        self.assertEqual(bytes(b[6:]), bytes([0x7D, 0x0C, 7, 8]))
        self.assertEqual(demo.Dump.decode(b), d)
        self.assertEqual(self.kind(dataclasses.replace(d, record_count=200)),
                         "OutOfRange")
        self.assertEqual(self.kind(dataclasses.replace(d, record_count=3)),
                         "BadSize")

        # 21 needs raw 5.5, which rounds to 6 and decodes as 22. Data's size
        # is PacketLength's, which encoding works out from it.
        b = demo.Poke(level=21, data_=b"\xbe\xef").to_bytes()
        self.assertEqual(int.from_bytes(b[4:6], "big"), 3)
        q = demo.Poke.decode(b)
        self.assertEqual((q.level, q.data_), (22, b"\xbe\xef"))

    def test_repeated_containers_and_container_sizes(self):
        log = demo.Log(sec_hdr_flag=True,
                       log_record=[demo.LogRecord(channel=3, reading=0x1234),
                                   demo.LogRecord(channel=15, reading=-1)],
                       closed=True)
        b = log.to_bytes()
        # Each record is 4 + 2 + 16 bits padded to 32; the trailer 1 padded to
        # 16.
        self.assertEqual(bytes(b[6:]).hex(), "023048d000f3fffc008000")
        self.assertEqual(demo.Log.decode(b), log)
        # Padding must be there, though its value is ignored.
        with self.assertRaises(PacketError) as cm:
            demo.Log.decode(b[:-1])
        self.assertEqual((cm.exception.kind, cm.exception.what),
                         ("Truncated", ("/Demo/Log",)))
        # LogCount's ValidRange allows 6 records.
        self.assertEqual(self.kind(dataclasses.replace(
                                       log, log_record=[demo.LogRecord()] * 7)),
                         "BadSize")

    def test_a_repeat_count_of_zero_is_refused(self):
        # XTCE: a RepeatEntry Count "must be positive".
        log = demo.Log(sec_hdr_flag=True, log_record=[demo.LogRecord()],
                       closed=True)
        b = bytes(log.to_bytes())
        self.assertEqual(b[6], 1)
        empty = b[:6] + b"\x00" + b[-2:]
        with self.assertRaises(PacketError) as cm:
            demo.Log.decode(empty)
        self.assertEqual(cm.exception.kind, "BadSize")
        self.assertEqual(self.kind(dataclasses.replace(log, log_record=[])),
                         "BadSize")

    def test_sizes_from_each_copy(self):
        b = demo.Batches(sec_hdr_flag=True,
                         batch=[demo.Batch(batch_size=2,
                                           batch_values=[0xAA, 0xBB]),
                                demo.Batch(batch_size=0, batch_values=[])])
        data = b.to_bytes()
        self.assertEqual(bytes(data[6:]).hex(), "022aabb0")
        self.assertEqual(demo.Batches.decode(data), b)
        # Each copy's size must match its own values.
        bad = dataclasses.replace(
            b, batch=[b.batch[0], demo.Batch(batch_size=1, batch_values=[])])
        self.assertEqual(self.kind(bad), "BadSize")

    def test_booleans_and_strings_with_other_encodings(self):
        r = demo.Reply(sec_hdr_flag=True, answer=True, code="ABC", note_size=2,
                       note="\u00e9")
        b = r.to_bytes()
        self.assertEqual(bytes(b[6:]), b"yes\0ABC\x02\xc3\xa9")
        self.assertEqual(demo.Reply.decode(b), r)
        self.assertEqual(
            bytes(dataclasses.replace(r, answer=False).to_bytes()[6:10]),
            b"no\0\0")
        # Strings encoded as binary fill their field exactly.
        self.assertEqual(self.kind(dataclasses.replace(r, code="AB")),
                         "OutOfRange")
        self.assertEqual(self.kind(dataclasses.replace(r, code="ABCD")),
                         "TooLong")
        self.assertEqual(self.kind(dataclasses.replace(r, note="e")), "BadSize")

    def test_lookups_and_locations_from_other_values(self):
        f = demo.Frame(sec_hdr_flag=True, frame_kind=1, frame_gap=3,
                       frame_body=b"\xab\xcd", frame_end=True)
        b = f.to_bytes()
        # Kind 1 means a 2-byte body; FrameEnd comes 3 bits after it.
        self.assertEqual(bytes(b[6:]).hex(), "013abcd1")
        self.assertEqual(demo.Frame.decode(b), f)
        self.assertEqual(self.kind(dataclasses.replace(f, frame_kind=2)),
                         "BadSize")

        t = demo.Tune(mode=demo.ModeArgType.SCIENCE, setting=b"\x01\x02\x03")
        self.assertEqual(demo.Tune.decode(t.to_bytes()), t)
        # Nominal takes the default of 1 byte.
        self.assertEqual(
            self.kind(dataclasses.replace(t, mode=demo.ModeArgType.NOMINAL)),
            "BadSize")

    def test_references_to_aggregate_members(self):
        r = demo.Route(sec_hdr_flag=True,
                       route_hdr=demo.RouteHeaderType(kind=2, count=3),
                       stops=[1, 2, 3], detour=9)
        b = r.to_bytes()
        self.assertEqual(bytes(b[6:]).hex(), "2301020309")
        self.assertEqual(demo.Route.decode(b), r)
        # RouteHdr.Kind 2 includes the detour, and RouteHdr.Count counts the
        # stops.
        self.assertEqual(self.kind(dataclasses.replace(r, detour=None)),
                         "Missing")
        short = dataclasses.replace(
            r, route_hdr=demo.RouteHeaderType(kind=1, count=3), detour=None)
        self.assertEqual(demo.Route.decode(short.to_bytes()), short)
        self.assertEqual(self.kind(dataclasses.replace(short, stops=[1])),
                         "BadSize")

        p = demo.Plan(leg=demo.LegType(mode=demo.ModeArgType.NOMINAL, count=2),
                      points=[10, 20])
        self.assertEqual(demo.Plan.decode(p.to_bytes()), p)

    def test_boolean_expressions(self):
        # GateSpan is there when GateLo < GateHi, or both are zero.
        g = demo.Gate(sec_hdr_flag=True, gate_lo=1, gate_hi=2, gate_span=0xABCD)
        self.assertEqual(bytes(g.to_bytes()[6:]).hex(), "0102abcd")
        for lo, hi in ((1, 2), (0, 0)):
            x = dataclasses.replace(g, gate_lo=lo, gate_hi=hi)
            self.assertEqual(demo.Gate.decode(x.to_bytes()), x)
        x = dataclasses.replace(g, gate_lo=3, gate_span=None)
        self.assertEqual(demo.Gate.decode(x.to_bytes()), x)
        self.assertEqual(self.kind(dataclasses.replace(g, gate_span=None)),
                         "Missing")

        # Data is 2 bytes when Lo < Hi.
        o = demo.Open(lo=1, hi=2, data_=b"\x12\x34")
        self.assertEqual(demo.Open.decode(o.to_bytes()), o)
        self.assertEqual(self.kind(dataclasses.replace(o, lo=2)), "BadSize")

    def test_references_to_array_elements(self):
        probes = [demo.ProbeType(id_=1, gain0=2, gain1=3),
                  demo.ProbeType(id_=5, gain0=2, gain1=0)]
        p = demo.ProbeOne(sec_hdr_flag=True, probes=probes,
                          probe_data=b"\xab\xcd", probe_note=0x77)
        b = p.to_bytes()
        self.assertEqual(bytes(b[6:]).hex(), "123520abcd77")
        # Probes[0].Id == 1 picks ProbeOne; Probes[1].Gain0 sizes the data.
        self.assertEqual(demo.CCSDSPacketKind.decode(b), p)
        other = [demo.ProbeType(id_=4, gain0=2, gain1=3), probes[1]]
        self.assertEqual(self.kind(dataclasses.replace(p, probes=other)),
                         "Mismatch")
        # The criterion indexes Probes, so its length is checked first.
        self.assertEqual(self.kind(dataclasses.replace(p, probes=[])),
                         "BadSize")
        self.assertEqual(self.kind(dataclasses.replace(p, probe_data=b"\xab")),
                         "BadSize")

    def test_elements_of_arrays_whose_count_varies(self):
        t = demo.Tally(sec_hdr_flag=True, tallies=[2, 7],
                       tally_data=b"\xab\xcd", tally_extra=0x55)
        b = t.to_bytes()
        self.assertEqual(bytes(b[6:]).hex(), "020207abcd55")
        self.assertEqual(demo.Tally.decode(b), t)
        # Tallies[1] == 7 includes the extra, so with one tally the element
        # it reads is missing.
        short = dataclasses.replace(t, tallies=[0], tally_data=b"")
        self.assertEqual(self.kind(short), "BadSize")
        # Tallies[0] sizes the data, so without tallies it is missing too.
        self.assertEqual(self.kind(dataclasses.replace(short, tallies=[])),
                         "BadSize")
        # TallyCount is computed from the length of Tallies, and TallyCount
        # >= 3 includes TallyMore.
        three = demo.Tally(sec_hdr_flag=True, tallies=[0, 7, 1], tally_data=b"",
                           tally_extra=0x55, tally_more=0x66)
        b = three.to_bytes()
        self.assertEqual(bytes(b[6:]).hex(), "030007015566")
        self.assertEqual(demo.Tally.decode(b), three)
        self.assertEqual(self.kind(dataclasses.replace(three, tally_more=None)),
                         "Missing")
        # Decoding fails the same way.
        for body in ("0100", "00"):
            data = bytes.fromhex(f"0972c02a{len(body) // 2 - 1:04x}{body}")
            with self.assertRaises(PacketError) as cm:
                demo.Tally.decode(data)
            self.assertEqual((cm.exception.kind, cm.exception.what),
                             ("BadSize", ("Tallies",)))

    def test_array_subsets(self):
        # Rows 1..2 and columns 1..2 of the 3x4 Matrix; Matrix[1][2] is the
        # second of them.
        m = demo.MatrixMiddle(sec_hdr_flag=True, matrix=[1, 7, 2, 6],
                              matrix_note=0xAB)
        b = m.to_bytes()
        self.assertEqual(bytes(b[6:]).hex(), "1726ab")
        self.assertEqual(demo.MatrixMiddle.decode(b), m)
        self.assertEqual(
            self.kind(dataclasses.replace(m, matrix=[1, 7, 2, 6, 0])),
            "BadSize")

        # Slots 2..Last: encoding sets Last to the last index, which its
        # ValidRange limits to 4, three slots.
        f = demo.Fill(slots=[0xAA, 0xBB])
        self.assertEqual(demo.Fill.decode(f.to_bytes()), f)
        self.assertEqual(self.kind(dataclasses.replace(f, slots=[1, 2, 3, 4])),
                         "BadSize")

    def test_encode_into_existing_buffer(self):
        buf = ManagedBuffer(64)
        housekeeping().encode(buf)
        self.assertEqual(len(buf), demo.Housekeeping.MAX_BYTES)
        self.assertEqual(buf.capacity, 64)


class EncodingTests(unittest.TestCase):
    """The runtime's bit and byte orders, BCD, float formats and character
    sets."""

    SIZES = {"IEEE754": (16, 32, 64, 80, 128), "MILSTD_1750A": (32, 48),
             "DEC": (32, 64), "IBM": (32, 64, 128), "TI": (16, 32, 40)}

    def test_bit_and_byte_orders(self):
        buf = ManagedBuffer(16)
        w = BitWriter(buf)
        # Least significant bit first, little endian, in CCSDS bit
        # numbering: each field's first bit sent is its least significant.
        w.ordered(3, True, "le", 0b101)
        w.ordered(13, True, "le", 0x1ABC)
        w.ordered(12, False, "le", 0xFFD)
        w.be(4, 0xA)
        w.ordered(32, False, (2, 3, 0, 1), 0x0A0B0C0D)
        self.assertEqual(buf.getvalue().hex(), "a7abfdfa0b0a0d0c")
        r = BitReader(buf.getvalue())
        self.assertEqual(r.ordered(3, True, "le", "a"), 0b101)
        self.assertEqual(r.ordered(13, True, "le", "b"), 0x1ABC)
        self.assertEqual(r.ordered(12, False, "le", "c"), 0xFFD)
        self.assertEqual(r.be(4, "d"), 0xA)
        self.assertEqual(r.ordered(32, False, (2, 3, 0, 1), "e"), 0x0A0B0C0D)

    def test_a_fixed_string_without_a_terminator_fills_its_field(self):
        # A fixed size with neither a terminator nor a size tag: the
        # string is all of the field's bytes, zeros too.
        spec = (32, 32, None, 0, "UTF-8")
        self.assertEqual(read_string(BitReader(b"AB\0C"), spec, "f"), "AB\0C")
        buf = ManagedBuffer(8)
        write_string(BitWriter(buf), spec, "AB\0C", "f")
        self.assertEqual(buf.getvalue(), b"AB\0C")
        # A shorter one is followed by zeros, as Yamcs writes it; a longer
        # one doesn't fit.
        buf = ManagedBuffer(8)
        write_string(BitWriter(buf), spec, "AB", "f")
        self.assertEqual(buf.getvalue(), b"AB\0\0")
        with self.assertRaises(PacketError) as cm:
            write_string(BitWriter(ManagedBuffer(8)), spec, "ABCDE", "f")
        self.assertEqual(cm.exception.kind, "TooLong")

    @staticmethod
    def oracle_bit(v: int, n: int, t: int, lsb: bool, order) -> int:
        """The bit at position ``t`` of a field, by the rule XTCE and the
        CCSDS Green Book give, worked out bit by bit apart from the
        runtime's group-at-a-time code.

        Args:
            v:     The value.
            n:     The field's size in bits.
            t:     The position in the field, 0 first.
            lsb:   Whether each group's first bit is its least significant.
            order: ``"be"``, ``"le"`` or a tuple of byte significances.

        Returns:
            The bit, 0 or 1.
        """
        j, i, groups = t // 8, t % 8, (n + 7) // 8
        m = 8 if j + 1 < groups or n % 8 == 0 else n % 8
        if order == "be":
            low = 0 if j + 1 == groups else n - 8 * (j + 1)
        elif order == "le":
            low = 8 * j
        else:
            low = 8 * order[j]
        return (v >> (low + (i if lsb else m - 1 - i))) & 1

    def order_case(self, v: int, n: int, p: int, lsb: bool, order) -> None:
        """Checks one field against ``oracle_bit``: written between ones at
        bit ``p``, then read back.

        Args:
            v:     The value; only its low ``n`` bits count.
            n:     The field's size in bits.
            p:     Where it starts, in bits.
            lsb:   Whether each group's first bit is its least significant.
            order: ``"be"``, ``"le"`` or a tuple of byte significances.
        """
        v &= (1 << n) - 1
        buf = ManagedBuffer(64)
        w = BitWriter(buf)
        w.be(p, (1 << p) - 1)
        w.ordered(n, lsb, order, v)
        w.be(8, 0xFF)
        total = p + n + 8
        want = bytearray((total + 7) // 8)
        for k in range(total):
            bit = (1 if k < p or k >= p + n
                   else self.oracle_bit(v, n, k - p, lsb, order))
            want[k // 8] |= bit << (7 - k % 8)
        what = f"{n} bits at {p}, lsb {lsb}, {order}"
        self.assertEqual(buf.getvalue(), bytes(want), what)
        r = BitReader(buf.getvalue())
        r.seek(0, p, "f")
        self.assertEqual(r.ordered(n, lsb, order, "f"), v, what)

    def test_every_bit_and_byte_order(self):
        """Every bit and byte order XTCE allows, for sizes 1 to 200 at every
        start within two bytes: big endian and most significant bit first
        at any size, and the other orders, and byte order lists, for whole
        bytes or a byte or less."""
        rng = random.Random(3)
        for n in range(1, 201):
            for p in range(16):
                v = rng.getrandbits(n)
                self.order_case(v, n, p, False, "be")
                if n <= 8 or n % 8 == 0:
                    for lsb, order in ((True, "be"), (False, "le"),
                                       (True, "le")):
                        self.order_case(v, n, p, lsb, order)
                if n % 8 == 0 and n > 8:
                    sig = list(range(n // 8))
                    rng.shuffle(sig)
                    for lsb in (False, True):
                        self.order_case(v, n, p, lsb, tuple(sig))
        # The Green Book's example: 24 bits, least significant bit first,
        # bytes most significant first: each byte reversed in the stream.
        buf = ManagedBuffer(4)
        BitWriter(buf).ordered(24, True, (2, 1, 0), 0x010203)
        self.assertEqual(buf.getvalue().hex(), "8040c0")

    def test_bcd(self):
        self.assertEqual(bcd_decode(0x1234, 16, True, "x"), 1234)
        self.assertEqual(bcd_decode(0x0506, 16, False, "x"), 56)
        self.assertEqual(bcd_encode(99, 16, False, "x"), 0x0909)
        for raw, packed in ((0x1A, True), (0x15, False)):
            with self.assertRaises(PacketError) as cm:
                bcd_decode(raw, 8, packed, "x")
            self.assertEqual(cm.exception.kind, "InvalidValue")
        with self.assertRaises(PacketError):
            bcd_encode(100, 16, False, "x")

    def test_integers_of_up_to_128_bits(self):
        # 128 bits is tcs-xtce's limit: a wider encoding raises
        # OverflowError, naming the limit.
        top = (1 << 128) - 1
        self.assertEqual(to_signed(top, 128, "twosComplement"), -1)
        self.assertEqual(bcd_decode(int("9" * 32, 16), 128, True, "x"),
                         int("9" * 32))
        self.assertEqual(from_unsigned(top, 128, "x"), top)
        for bits in (129, 136):
            with self.assertRaises(OverflowError) as cm:
                to_signed(top, bits, "twosComplement")
            self.assertIn("at most 128 bits", str(cm.exception))
            with self.assertRaises(OverflowError):
                bcd_decode(0, bits, True, "x")

    def test_floats_round_trip(self):
        # Every value a format decodes encodes back to itself.
        rng = random.Random(3)
        for fmt, sizes in self.SIZES.items():
            for bits in sizes:
                for _ in range(500):
                    try:
                        x = float_decode(fmt, bits, rng.getrandbits(bits), "f")
                    except PacketError:
                        continue
                    if not math.isfinite(x):
                        continue
                    y = float_decode(fmt, bits, float_encode(fmt, bits, x, "f"),
                                     "f")
                    self.assertEqual(x, y, (fmt, bits))

    def test_ieee_matches_struct(self):
        rng = random.Random(4)
        for code, bits in ((">e", 16), (">f", 32), (">d", 64)):
            for _ in range(2000):
                x = math.ldexp(rng.random() + 0.5, rng.randrange(-160, 140))
                try:
                    want = struct.pack(code, x)
                except OverflowError:
                    want = struct.pack(code, math.inf)
                raw = float_encode("IEEE754", bits, x, "f")
                self.assertEqual(raw.to_bytes(bits // 8, "big"), want, x)

    def test_charsets(self):
        for cs, s, wire in (
                ("ISO-8859-1", "Grüße", "4772fcdf65"),
                ("Windows-1252", "€ž", "809e"),
                # XTCE's UTF-16 and UTF-32 start with a byte order mark.
                ("UTF-16", "Aé", "feff004100e9"),
                ("UTF-16/LE", "Aé", "fffe4100e900"),
                ("UTF-32", "a", "0000feff00000061"),
                ("UTF-32/LE", "a", "fffe000061000000"),
                ("UTF-16LE", "😀", "3dd800de"),
                ("UTF-32BE", "a", "00000061"),
                ("US-ASCII", "ok", "6f6b")):
            self.assertEqual(encode_text(s, cs, "f").hex(), wire)
            self.assertEqual(decode_text(bytes.fromhex(wire), cs, "f"), s)
        # The mark picks the byte order, whichever is written.
        for cs in ("UTF-16", "UTF-16/LE"):
            self.assertEqual(decode_text(bytes.fromhex("fffe4100"), cs, "f"),
                             "A")
            self.assertEqual(decode_text(bytes.fromhex("feff0041"), cs, "f"),
                             "A")
        # Without the mark, XTCE's UTF-16 and UTF-32 aren't valid.
        for cs, wire in (("Windows-1252", "81"), ("UTF-16BE", "d800"),
                         ("US-ASCII", "80"), ("UTF-32BE", "00110000"),
                         ("UTF-16", "0041"), ("UTF-16", ""),
                         ("UTF-32", "00000061")):
            with self.assertRaises(PacketError) as cm:
                decode_text(bytes.fromhex(wire), cs, "f")
            self.assertEqual(cm.exception.kind, "InvalidString")
        with self.assertRaises(PacketError):
            encode_text("€", "ISO-8859-1", "f")

    def test_encodings_packet(self):
        p = demo.Encodings(
            sec_hdr_flag=True, seq_flags=demo.SeqFlagsType.UNSEGMENTED,
            seq_count=1, bit_a=7, bit_b=8191, small=-2048, nibble=0, vax=1,
            packed=9999, digits=99, half_value=65504.0, extended_value=1e300,
            quad_value=-5e-324, mil32_value=0.5, mil48_value=-0.75,
            vax_f_value=-2.0, dec_d_value=1e30, ibm32_value=0.1,
            ibm64_value=-1e70, ti32_value=1e-30, ti40_value=-3.5, latin1="ÿ",
            ansi="Œ", wide="", wide_name="AB", wider="z", line="")
        q = demo.Encodings.decode(p.to_bytes())
        self.assertEqual(q.packed, 9999)
        self.assertEqual(q.small, -2048)
        self.assertEqual(q.extended_value, 1e300)
        self.assertEqual(q.quad_value, -5e-324)
        self.assertEqual(q.ibm64_value, -1e70)
        self.assertEqual(q.ti40_value, -3.5)
        self.assertEqual((q.latin1, q.ansi, q.wide_name), ("ÿ", "Œ", "AB"))
        # Values too large for formats without infinity don't encode.
        with self.assertRaises(PacketError) as cm:
            dataclasses.replace(p, ibm32_value=1e80).to_bytes()
        self.assertEqual(cm.exception.kind, "OutOfRange")
        with self.assertRaises(PacketError) as cm:
            dataclasses.replace(p, latin1="€").to_bytes()
        self.assertEqual(cm.exception.kind, "InvalidString")


class CalibratorTests(unittest.TestCase):
    """MathOperationCalibrator operators and splines of any order."""

    def test_operators(self):
        nan = math.nan
        cases = [("%", -7, 3, 2.0), ("%", 7, -3, -2.0), ("div", -7, 3, -3.0),
                 ("div", 7, -3, -2.0), ("^", 2, 10, 1024.0),
                 ("y^x", 2, 10, 100.0), ("x!", 5, 0, 120.0),
                 ("x!", 2.5, 0, nan), ("atan2", 1, 0, 0.0), ("<<", 1, 4, 16.0),
                 (">>", -16, 2, -4.0), ("&", 6, 3, 2.0), ("|", 6, 3, 7.0),
                 ("xor", 6, 3, 5.0), ("~", 0, 0, -1.0), ("<<", 1, 64, nan),
                 ("!", 0, 0, 1.0), ("&&", 2, 0, 0.0), ("||", 2, 0, 1.0),
                 (">=", 2, 2, 1.0), ("min", nan, 1, nan), ("max", 1, nan, 1.0),
                 ("int", -2.5, 0, -2.0), ("1/x", 0, 0, math.inf),
                 ("/", -1, 0, -math.inf), ("ln", 0, 0, -math.inf),
                 ("ln", -1, 0, nan)]
        for op, a, b, want in cases:
            with self.subTest(op=op, a=a, b=b):
                got = math_op(op, a, b)
                if math.isnan(want):
                    self.assertTrue(math.isnan(got))
                else:
                    self.assertEqual(got, want)
        self.assertEqual(math.copysign(1, math_op("int", -0.5)), -1)

    def test_spline_orders(self):
        pts = [(0.0, 0.0), (1.0, 1.0), (2.0, 4.0), (3.0, 9.0)]
        quad = (2, 2, 2, 2)
        self.assertEqual(spline_orders(1.5, pts, quad, False, "f"), 2.25)
        self.assertEqual(spline_orders(2.5, pts, quad, False, "f"), 6.25)
        self.assertEqual(spline_orders(-1, pts, quad, True, "f"), 1.0)
        mixed = (0, 1, 2, 2)
        self.assertEqual(spline_orders(0.5, pts, mixed, False, "f"), 0.0)
        self.assertEqual(spline_orders(1.5, pts, mixed, False, "f"), 2.5)
        with self.assertRaises(PacketError) as cm:
            spline_orders(4, pts, quad, False, "f")
        self.assertEqual(cm.exception.kind, "Calibration")

    def test_context_calibration_inverts_the_chosen_calibrator(self):
        for mode, flag, raw in ((1, False, 300), (2, True, 500), (9, True, 7)):
            p = demo.Calibrated.decode(
                bytes(demo.Calibrated(sec_hdr_flag=True,
                                      seq_flags=demo.SeqFlagsType.UNSEGMENTED,
                                      seq_count=1, cal_mode=mode, cal_flag=flag,
                                      sensor={1: 151.0, 2: 10.0,
                                              9: -93.0}[mode]).to_bytes()))
            self.assertEqual(p.sensor, {1: 151.0, 2: 10.0, 9: -93.0}[mode])
            raw_now = int.from_bytes(p.to_bytes()[7:10], "big") >> 7 & 0xFFFF
            self.assertEqual(raw_now, raw)


class ChecksumTests(unittest.TestCase):
    """ErrorDetectCorrect algorithms: the CRC catalogue's check values of
    "123456789", and the others' published examples."""

    def test_algorithms(self):
        d = b"123456789"
        n = len(d) * 8
        for spec, want in (
                (("crc", 16, 0x1021, 0xFFFF, 0, False, False), 0x29B1),
                (("crc", 32, 0x04C11DB7, 2**32 - 1, 2**32 - 1, True, True),
                 0xCBF43926), (("crc", 5, 0x05, 0x1F, 0x1F, True, True), 0x19),
                (("unix_sum",), 53615), (("adler32",), 0x091E01DE),
                (("sum", 8), 0xDD)):
            with self.subTest(spec=spec):
                self.assertEqual(checksum(spec, d, 0, n, "f"), want)
        self.assertEqual(checksum(("fletcher", 16), b"abcde", 0, 40, "f"),
                         0xC8F0)
        digits = bytes.fromhex("7992739871")
        self.assertEqual(checksum(("luhn",), digits, 0, 40, "f"), 3)
        self.assertEqual(checksum(("verhoeff",), b"\x02\x36", 4, 16, "f"), 3)
        self.assertEqual(checksum(("damm",), b"\x05\x72", 4, 16, "f"), 4)
        with self.assertRaises(PacketError) as cm:
            checksum(("luhn",), b"\x7a", 0, 8, "f")
        self.assertEqual(cm.exception.kind, "InvalidValue")

    def test_named_readings(self):
        """The readings of the named checksums (incomplete 24 and 25,
        ambiguous 115), from their published check values and
        examples."""
        d = b"123456789"
        rfc1071 = bytes.fromhex("0001f203f4f5f6f7")
        for spec, data, want in ((("sum_ones", 16), rfc1071, 0x220D),
                                 (("unix_sum_sysv",), d, 477),
                                 (("fletcher_a_first", 16), b"abcde", 0xF0C8),
                                 (("fletcher_a_first", 32), b"abcde",
                                  0x29C74FF0),
                                 (("fletcher_le", 32), b"abcde", 0xF04FC729)):
            with self.subTest(spec=spec):
                bits = len(data) * 8
                self.assertEqual(checksum(spec, data, 0, bits, "f"), want)
        # Bits that aren't whole octets are refused.
        with self.assertRaises(PacketError) as cm:
            checksum(("adler32",), d, 0, 20, "f")
        self.assertEqual(cm.exception.kind, "BadSize")

    def test_crc_remainder_byte_swap(self):
        # remainder-reflect:byte-swap's CRC-32 of "123456789", its
        # remainder's bytes swapped before the final XOR, worked out apart
        # from tcs-xtce; a 7-element tuple, as older generated code
        # writes, swaps nothing.
        d = b"123456789"
        m = 2**32 - 1
        swap = ("crc", 32, 0x04C11DB7, m, m, True, False, True)
        self.assertEqual(checksum(swap, d, 0, 72, "f"), 0xD32F9C64)
        self.assertEqual(checksum(swap[:7], d, 0, 72, "f"),
                         checksum(swap[:7] + (False,), d, 0, 72, "f"))
        # A 12-bit remainder has no bytes to swap.
        with self.assertRaises(PacketError) as cm:
            checksum(("crc", 12, 0x80F, 0, 0, False, False, True), d, 0, 72,
                     "f")
        self.assertEqual(cm.exception.kind, "InvalidValue")

    def test_crc_with_little_endian_data(self):
        # Incomplete 23: the word and the tail, named as the readings of
        # data-reflect-word and data-reflect-tail; values worked out apart
        # from tcs-xtce, as rust/tests/little_endian_crc.rs's are.
        base = ("crc", 16, 0x1021, 0xFFFF, 0, False, False, False)
        self.assertEqual(checksum(base + ("crc-width", "reject"), b"1234", 0,
                                  32, "f"), 0x78B5)
        self.assertEqual(checksum(base + ("whole-data", "reject"), b"1234", 0,
                                  32, "f"), 0xBBA8)
        for tail, want in (("pad-front", 0xE712), ("pad-back", 0xB1E4),
                           ("leave", 0x57CD)):
            with self.subTest(tail=tail):
                self.assertEqual(checksum(base + ("crc-width", tail), b"123", 0,
                                          24, "f"), want)
        with self.assertRaises(PacketError) as cm:
            checksum(base + ("crc-width", "reject"), b"123", 0, 24, "f")
        self.assertEqual(cm.exception.kind, "PartWord")
        self.assertEqual(cm.exception.what, ("f", "", 24, 16))
        self.assertEqual(
            str(cm.exception),
            "the CRC in f takes its data in little-endian order, 16 bits at a "
            "time (--resolve-open data-reflect:little-endian), but the data it "
            "covers is 24 bits long, not a whole number of 16-bit words, and "
            "--resolve-open data-reflect-tail:reject refuses the bits left "
            "over (incomplete 23): see that the sizes in the packet are right, "
            "or take the bits left over with --resolve-open "
            "data-reflect-tail:pad-front, --resolve-open "
            "data-reflect-tail:pad-back or --resolve-open "
            "data-reflect-tail:leave")
        with self.assertRaisesRegex(ValueError, "data-reflect-tail"):
            checksum(base + ("crc-width", "pad"), b"123", 0, 24, "f")
        with self.assertRaisesRegex(ValueError, "data-reflect-word"):
            checksum(base + ("bytes", "leave"), b"123", 0, 24, "f")

    def test_parity_and_no_other(self):
        self.assertEqual(checksum(("parity", False), b"\x07", 0, 8, "f"), 1)
        self.assertEqual(checksum(("parity", True), b"\x07", 0, 8, "f"), 0)
        # A kind the generator never writes is refused, not taken for parity.
        with self.assertRaises(ValueError):
            checksum(("md5",), b"\x07", 0, 8, "f")

    def test_checked_packet(self):
        p = demo.Checked(sec_hdr_flag=True,
                         seq_flags=demo.SeqFlagsType.UNSEGMENTED, seq_count=42,
                         packet_length=10, counter=7, block_data=0x1234,
                         spare=0)
        data = p.to_bytes()
        self.assertEqual(data.hex(), "0990c02a000a071234f180be971b9c9edb")
        self.assertEqual(demo.Checked.decode(data), p)
        for i in range(len(data)):
            bad = bytearray(data)
            bad[i] ^= 0x10
            with self.assertRaises(PacketError, msg=i):
                demo.Checked.decode(bytes(bad))

    def test_checksum_fields_with_an_include_condition(self):
        # GatedSum, GatedCheck and GatedCrc are there only when GuardOn is
        # true, and GatedCheck only when GatedData isn't 0 too.
        on = demo.Gated(sec_hdr_flag=True,
                        seq_flags=demo.SeqFlagsType.UNSEGMENTED, seq_count=42,
                        packet_length=8, guard_on=True, block_data=0x1234,
                        gated_data=5, guard_end=0x77)
        cases = [(on, "0aa9c02a000801123447051b77a2d0"),
                 (dataclasses.replace(on, packet_length=3, guard_on=False,
                                      gated_data=None), "0aa9c02a000300123477"),
                 (dataclasses.replace(on, packet_length=7, gated_data=0),
                  "0aa9c02a0007011234470077728e")]
        for p, h in cases:
            self.assertEqual(p.to_bytes().hex(), h)
            self.assertEqual(demo.Gated.decode(bytes.fromhex(h)), p)
        # When it is there, a checksum field that doesn't match fails.
        all_ = bytes.fromhex(cases[0][1])
        for at, field in ((9, "GatedSum"), (11, "GatedCheck"),
                          (14, "GatedCrc")):
            bad = bytearray(all_)
            bad[at] ^= 1
            with self.assertRaises(PacketError) as cm:
                demo.Gated.decode(bytes(bad))
            self.assertEqual((cm.exception.kind, cm.exception.what),
                             ("BadChecksum", (field,)))


class HookTests(unittest.TestCase):
    """The Hooked packet's custom algorithms, which the application
    supplies."""

    DATA = bytes.fromhex("0a1cc02a0003640307dc")

    def setUp(self):
        self.saved = dict(demo.HOOKS)
        demo.HOOKS.clear()

    def tearDown(self):
        demo.HOOKS.clear()
        demo.HOOKS.update(self.saved)

    def test_missing(self):
        for decode in (demo.Hooked.decode, demo.CCSDSPacketKind.decode):
            with self.assertRaises(PacketError) as cm:
                decode(self.DATA)
            self.assertEqual(cm.exception.kind, "NoAlgorithm")

    def test_supplied(self):
        demo.HOOKS.update(is_even=lambda hk_a: hk_a % 2 == 0,
                          twice=lambda d, a, b: 2 * sum(d[a // 8:b // 8]))
        p = demo.Hooked.decode(self.DATA)
        self.assertEqual((p.hk_a, p.hk_c, p.hk_b), (100, 3, 7))
        self.assertEqual(p.to_bytes(), self.DATA)
        # Alarms and algorithms without their functions give nothing.
        self.assertEqual(p.alarms(), [("hk_a", AlarmLevel.NORMAL)])
        self.assertEqual(p.algorithms(), [("hk_min", None), ("hk_max", None)])
        demo.HOOKS.update(bands=lambda a: 5, min_max=lambda **_: None)
        self.assertEqual(p.alarms(), [("hk_a", AlarmLevel.SEVERE)])
        self.assertEqual(p.algorithms(), [("hk_min", None), ("hk_max", None)])
        # A level above 5, severe, is no level: an error, never a level
        # made up in its place.
        demo.HOOKS.update(bands=lambda a: 9)
        with self.assertRaises(PacketError) as cm:
            p.alarms()
        self.assertEqual(cm.exception.kind, "AlarmLevel")
        self.assertEqual(cm.exception.what, ("hk_a", "Bands", 9))
        self.assertEqual(cm.exception.levels, [("hk_a", None)])


class BatchTests(unittest.TestCase):
    """A batch's capacity, which its 32-bit length bounds."""

    def test_the_largest_capacity_and_no_larger(self):
        self.assertEqual(Batch(0).capacity, 0)
        for capacity in (-1, 2 ** 32):
            with self.assertRaises(ValueError, msg=capacity):
                Batch(capacity)

    def test_packets_arrive_in_order(self):
        first, second = housekeeping(), housekeeping(seq_count=43)
        size = len(first.to_bytes())
        batch = Batch(2 * size)
        batch.push(first)
        batch.push(second)
        with self.assertRaises(PacketError) as e:
            batch.push(first)
        self.assertEqual(e.exception.kind, "TooLong")
        self.assertEqual(len(batch), 2 * size)

        sent = io.BytesIO()
        batch.write_to(sent)
        sent.seek(0)
        received = Batch(2 * size)
        received.read_from(sent)
        # As each would decode alone: the temperature is quantized.
        for packet in (first, second):
            alone = demo.Housekeeping.decode(packet.to_bytes())
            self.assertEqual(received.next(demo.Housekeeping), alone)



class StreamStatusTests(unittest.TestCase):
    """A generated stream's synchronizer status."""

    def test_a_generated_stream_gives_its_sync_status(self):
        # Three Downlink frames lock it: the first marker is found in
        # Search, and Verify needs two more (verifyToLockGoodFrames is 2;
        # Q-frames-1). The next one's sync marker, with the byte after it
        # that its 1-bit aperture reaches, gives the third, whose marker
        # locked it, under frames-given:from-locking-frame; the first
        # two, found in Search and Verify, aren't given. Three frames'
        # worth of zeros, with no markers, send it through Check back to
        # Search.
        lock = (
            b"".join(bytes.fromhex("1acffc1d") + bytes([b]) * 12
                     for b in (0x11, 0x22, 0x33)) + bytes.fromhex("1acffc1d00"))
        dl = demo.DownlinkStream()
        start = dl.status()
        self.assertEqual((start.state, start.entered), ("Search", (0, 0, 0, 0)))
        self.assertEqual(len(dl.push(lock)), 1)
        status = dl.status()
        self.assertEqual((status.state, status.entered), ("Lock", (0, 1, 1, 0)))
        dl.push(bytes(48))
        status = dl.status()
        self.assertEqual((status.state, status.entered),
                         ("Search", (1, 1, 1, 1)))
        # Searching three frames' worth of bits in vain inverts the stream
        # (badFramesToAutoInvert is 3).
        self.assertTrue(status.inverted)
        nested = demo.NestedStream(lambda d: d, lambda b: b ^ 1)
        self.assertEqual(nested.feeder.status().state, "Search")

    def test_an_invert_algorithm_that_fails_stops_the_stream(self):
        # Clear's frames, scrambled and inverted from the start, are found
        # once Invert turns the bits back. An exception Invert raises is
        # raised from push, through a stream it feeds too, and an answer
        # of None, or of neither 0 nor 1, is a PacketError naming the
        # stream and the algorithm, never the bit's complement.
        lines = dict(line.split("#")[0].split()
                     for line in (MISSION
                                  / "streams.txt").read_text().splitlines()
                     if line.split("#")[0].strip())
        data = bytes.fromhex(lines["clear"])

        def descramble(b: bytes) -> bytes:
            return bytes(x ^ 0x55 for x in b)

        self.assertTrue(
            demo.ClearStream(descramble, lambda b: b ^ 1).push(data))

        class Refused(Exception):
            pass

        def raises(bit):
            raise Refused(bit)

        with self.assertRaises(Refused):
            demo.ClearStream(descramble, raises).push(data)
        with self.assertRaises(Refused):
            demo.NestedStream(descramble, raises).push(data)
        with self.assertRaises(PacketError) as cm:
            demo.ClearStream(descramble, lambda b: None).push(data)
        self.assertEqual(cm.exception.kind, "InvertFailed")
        self.assertIn("/Demo/Clear", str(cm.exception))
        self.assertIn("InvertAlgorithm Invert", str(cm.exception))
        with self.assertRaises(PacketError) as cm:
            demo.ClearStream(descramble, lambda b: 2).push(data)
        self.assertEqual(cm.exception.kind, "InvertAnswer")
        self.assertIn("answered 2", str(cm.exception))
        with self.assertRaisesRegex(ValueError, "answered -1"):
            demo.ClearStream(descramble, lambda b: -1).push(data)

    def test_a_decoding_algorithm_that_fails_stops_the_stream(self):
        # A DecodingAlgorithm that returns None, saying it can't decode
        # the bytes, is a PacketError naming the stream and the
        # algorithm, from the stream itself and through a stream it
        # feeds, never bytes left out; an exception it raises is raised
        # as it is.
        data = bytes(range(16))
        for push in (demo.ScrambledStream(lambda b: None).push,
                     demo.ClearStream(lambda b: None, lambda b: b ^ 1).push):
            with self.assertRaises(PacketError) as cm:
                push(data)
            self.assertEqual(cm.exception.kind, "DecodeFailed")
            self.assertEqual(cm.exception.what,
                             ("/Demo/Scrambled", "Descramble"))

        class Refused(Exception):
            pass

        def raises(b):
            raise Refused(b)

        with self.assertRaises(Refused):
            demo.ScrambledStream(raises).push(data)
        self.assertEqual(demo.ScrambledStream(lambda b: b).push(data), [data])

def flagged(first: list) -> bytes:
    """Makes the bytes of a flag-delimited stream: a flag of six ones,
    ``first``'s bits, a flag, the frame A5 22, a flag, then ones to the end
    of the byte.

    Args:
        first: The first frame's bits, each 0 or 1, holding no run of five
               ones, so that no bit is stuffed.

    Returns:
        The bytes.
    """
    flag = [0, 1, 1, 1, 1, 1, 1, 0]
    bits = flag + first + flag + bits_of(b"\xa5\x22") + flag
    bits += [1] * (-len(bits) % 8)
    return bytes(int("".join(map(str, bits[i:i + 8])), 2)
                 for i in range(0, len(bits), 8))


def bits_of(data: bytes) -> list:
    """Gives the bits of bytes, most significant first.

    Args:
        data: The bytes.

    Returns:
        Their bits, each 0 or 1.
    """
    return [(b >> k) & 1 for b in data for k in range(7, -1, -1)]


class FrameTooLongTests(unittest.TestCase):
    """A FlagSync's frames longer than its ``max_bits``, under each of
    ``--resolve-open frame-too-long``'s readings (undefined 193)."""

    def test_a_frame_of_the_most_bits_is_given_whole(self) -> None:
        for too_long in ("reject", "truncate"):
            s = FlagSync(6, True, 16, too_long=too_long, stream="/S/V")
            got = s.push(flagged(bits_of(b"\xa5\x11")))
            self.assertEqual(got, [b"\xa5\x11", b"\xa5\x22"], too_long)

    def test_truncate_gives_the_first_bits(self) -> None:
        for extra in ([0], bits_of(b"\xa5\x11\xa5")):
            s = FlagSync(6, True, 16, too_long="truncate", stream="/S/V")
            got = s.push(flagged(bits_of(b"\xa5\x11") + extra))
            self.assertEqual(got, [b"\xa5\x11", b"\xa5\x22"])

    def test_reject_refuses_a_frame_one_bit_too_long(self) -> None:
        s = FlagSync(6, True, 16, too_long="reject", stream="/S/V")
        with self.assertRaises(PacketError) as e:
            s.push(flagged(bits_of(b"\xa5\x11") + [0]))
        self.assertEqual(e.exception.kind, "FrameTooLong")
        self.assertIn("/S/V", str(e.exception))
        self.assertIn("frame-too-long:truncate", str(e.exception))

    def test_an_unknown_reading_is_refused(self) -> None:
        with self.assertRaises(ValueError):
            FlagSync(6, True, 16, too_long="drop")


if __name__ == "__main__":
    unittest.main()
