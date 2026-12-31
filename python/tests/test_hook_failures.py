"""Tests of custom algorithms whose functions report that they can't
answer: each failure is an error naming the algorithm, in generated Python
and in the run-time codec alike, never a silent false, level or checksum,
as rust/tests/hook_failures.rs tests generated Rust. The Makefile
generates the Python of tests/mission/hook-failures.xtce under
validity-effect:no-alarm and, for a value an algorithm reads as withheld,
validity-effect:withhold.

Every function here answers from C, the packet's first byte: Present
can't answer for 0xFA, Valid for 0xFF (and says false for 0xF8), Context
for 0xF9, Level gives no level for 0xFE and level 6, no level, for 0xFD,
and Sum can't compute the checksum when the packet's first byte is 0xFC.
Otherwise Present and Valid hold, Context holds for 1, and Level gives 2,
a warning. WValid, which says whether container R's array W is valid, is
given Valid's function, of R's first byte, K.

The run-time tests also check that a function supplied after a packet is
unpacked is the one called when that packet's alarms, validity and
outputs are asked for.
"""

import unittest
from pathlib import Path

from tcsxtce.packet import AlarmLevel, PacketError
from tcsxtce_parse import dynxtce

from tests.mission import hook_failures as hf
from tests.mission import hook_failures_withhold as withhold

MISSION = Path(__file__).resolve().parents[2] / "tests" / "mission"

# C for which Present can't answer.
NO_PRESENT = 0xFA
# C for which Valid can't answer.
NO_VALID = 0xFF
# C for which Valid says false.
INVALID = 0xF8
# C for which Context can't answer.
NO_CONTEXT = 0xF9
# C for which Level gives no level.
NO_LEVEL = 0xFE
# C for which Level gives 6, which is no level.
LEVEL_SIX = 0xFD
# The first byte for which Sum can't compute the checksum.
NO_SUM = 0xFC

# The readings both layers share; the alarm context has no DefaultAlarm,
# so context-none-active takes tcs-xtce 0's reading (incomplete 42).
BASE = ["custom-alarm-level:hook-level", "algorithm-names:share",
        "trigger-update:every-sample", "context-none-active:normal"]


def present(c: int):
    """Present: whether Q is there.

    Args:
        c: C.

    Returns:
        True, or None for NO_PRESENT.
    """
    return None if c == NO_PRESENT else True


def valid(c: int):
    """Valid: whether V and A are valid; given K, WValid, whether W is.

    Args:
        c: C, or K.

    Returns:
        False for INVALID, None for NO_VALID, and otherwise True.
    """
    if c == NO_VALID:
        return None
    return c != INVALID


def context(c: int):
    """Context: whether A's context alarm applies.

    Args:
        c: C.

    Returns:
        Whether C is 1, or None for NO_CONTEXT.
    """
    return None if c == NO_CONTEXT else c == 1


def level(c: int):
    """Level: L's alarm level.

    Args:
        c: C.

    Returns:
        None for NO_LEVEL, 6 for LEVEL_SIX, and otherwise 2.
    """
    return {NO_LEVEL: None, LEVEL_SIX: 6}.get(c, 2)


def checksum(d: bytes, start: int, end: int):
    """Sum: the low byte of the sum of the bytes covered.

    Args:
        d:     The packet's bytes.
        start: The first bit covered.
        end:   The bit after the last.

    Returns:
        The sum, or None when the packet's first byte is NO_SUM.
    """
    if d[0] == NO_SUM:
        return None
    return sum(d[start // 8:end // 8]) & 0xFF


# The functions of the algorithms but Unset, by the generated identifiers.
FUNCTIONS = {"present": present, "valid": valid, "context": context,
             "level": level, "sum": checksum, "w_valid": valid}


def packet(c: int) -> bytes:
    """Gives a packet's bytes with a right checksum: C, Q 0, V 3, A 9,
    L 0 and U 0.

    Args:
        c: C, which must not stop Present or Sum.

    Returns:
        The bytes.
    """
    hf.HOOKS.update(present=present, sum=checksum)
    return hf.P(c=c, q=0, v=3, a=9, l=0, u=0).to_bytes()


def bytes_with(c: int) -> bytes:
    """Gives a packet's bytes encoded with C 1, then C set to ``c``.

    Args:
        c: C.

    Returns:
        The bytes, whose checksum is then right only for C 1.
    """
    return bytes([c]) + packet(1)[1:]


class GeneratedTests(unittest.TestCase):
    """The generated Python of the mission."""

    def setUp(self):
        for module in (hf, withhold):
            module.HOOKS.clear()
            module.HOOKS.update(FUNCTIONS)

    def failure(self, kind: str, call, *what):
        """Checks that a call raises a PacketError.

        Args:
            kind:  The error's kind.
            call:  Makes the call.
            *what: The names and numbers it must hold.

        Returns:
            The error.
        """
        with self.assertRaises(PacketError) as cm:
            call()
        self.assertEqual(cm.exception.kind, kind)
        self.assertEqual(cm.exception.what, what)
        return cm.exception

    def test_every_value_is_judged_when_each_function_answers(self):
        p = hf.P.decode(packet(1))
        # A warning outside 0 to 5 in Context; L's level 2; U's Unset,
        # whose function isn't set, gives level 0, normal.
        self.assertEqual(p.alarms(),
                         [("a", AlarmLevel.WARNING), ("l", AlarmLevel.WARNING),
                          ("u", AlarmLevel.NORMAL)])
        self.assertEqual(p.validity(), [("v", True), ("a", True)])

    def test_a_criterion_that_fails_stops_decoding_and_encoding(self):
        self.failure("CriterionFailed",
                     lambda: hf.P.decode(bytes_with(NO_PRESENT)), "Present")
        p = hf.P(c=NO_PRESENT, q=0, v=0, a=0, l=0, u=0)
        self.failure("CriterionFailed", p.to_bytes, "Present")

    def test_a_validity_criterion_that_fails_is_an_error(self):
        p = hf.P.decode(packet(NO_VALID))
        self.failure("CriterionFailed", p.validity, "Valid")
        # A's own condition can't be evaluated: it has no level, and the
        # others are still judged.
        e = self.failure("CriterionFailed", p.alarms, "Valid")
        self.assertEqual(e.levels,
                         [("a", None), ("l", AlarmLevel.WARNING),
                          ("u", AlarmLevel.NORMAL)])
        # Without withholding, the algorithm doesn't read the condition.
        self.assertEqual(p.algorithms(), [("d", 4.0)])

    def test_an_alarm_context_criterion_that_fails_is_an_error(self):
        p = hf.P.decode(packet(NO_CONTEXT))
        for judge in (p.alarms, lambda: p.monitor(hf.AlarmMonitor())):
            e = self.failure("CriterionFailed", judge, "Context")
            self.assertEqual(e.levels,
                             [("a", None), ("l", AlarmLevel.WARNING),
                              ("u", AlarmLevel.NORMAL)])

    def test_a_custom_alarm_that_fails_is_an_error(self):
        judged = [("a", AlarmLevel.NORMAL), ("l", None),
                  ("u", AlarmLevel.NORMAL)]
        p = hf.P.decode(packet(NO_LEVEL))
        e = self.failure("AlarmFailed", p.alarms, "l", "Level")
        self.assertEqual(e.levels, judged)
        p = hf.P.decode(packet(LEVEL_SIX))
        e = self.failure("AlarmLevel", p.alarms, "l", "Level", 6)
        self.assertEqual(e.levels, judged)
        # A level that no byte holds is the function's own fault.
        for wide in (-1, 256):
            hf.HOOKS["level"] = lambda c, wide=wide: wide
            with self.assertRaisesRegex(ValueError, f"level {wide}"):
                p.alarms()

    def test_an_exception_a_function_raises_is_raised_as_it_is(self):
        class Refused(Exception):
            pass

        def refuse(**_):
            raise Refused()

        p = hf.P.decode(packet(1))
        for name in ("valid", "context", "level"):
            hf.HOOKS.update(FUNCTIONS)
            hf.HOOKS[name] = refuse
            with self.assertRaises(Refused):
                p.alarms()

    def test_a_custom_checksum_that_fails_is_an_error(self):
        self.failure("ChecksumFailed", lambda: hf.P.decode(bytes_with(NO_SUM)),
                     "S", "Sum")
        p = hf.P(c=NO_SUM, q=0, v=0, a=0, l=0, u=0)
        self.failure("ChecksumFailed", p.to_bytes, "S", "Sum")

    def test_a_withholding_criterion_that_fails_is_an_error(self):
        # Under validity-effect:withhold, Plus reads V as absent when its
        # condition doesn't hold, and can't run when it can't be
        # evaluated.
        def d(c: int):
            return withhold.P.decode(packet(c)).algorithms()

        self.assertEqual(d(1), [("d", 4.0)])
        self.assertEqual(d(INVALID), [("d", None)])
        self.failure("CriterionFailed", lambda: d(NO_VALID), "Valid")
        # A's alarm reads A itself as it is, which its own condition
        # mutes: the alarm gives no level when it doesn't hold or can't
        # be evaluated, and the others are still judged.
        self.assertEqual(withhold.P.decode(packet(1)).alarms()[0],
                         ("a", AlarmLevel.WARNING))
        self.assertEqual(withhold.P.decode(packet(INVALID)).alarms()[0],
                         ("a", None))
        p = withhold.P.decode(packet(NO_VALID))
        e = self.failure("CriterionFailed", p.alarms, "Valid")
        self.assertEqual(e.levels,
                         [("a", None), ("l", AlarmLevel.WARNING),
                          ("u", AlarmLevel.NORMAL)])

    def test_a_withheld_arrays_own_alarm_lists_each_element(self):
        # Under validity-effect:withhold, W's alarm reads W itself as it
        # is, not as withheld: when W's condition doesn't hold, or can't
        # be evaluated, each element is still listed, with no level.
        def r(k: int):
            return withhold.R.decode(withhold.R(k=k, w_=[9, 3]).to_bytes())

        self.assertEqual(r(1).alarms(),
                         [("w_[0]", AlarmLevel.WARNING),
                          ("w_[1]", AlarmLevel.NORMAL)])
        self.assertEqual(r(INVALID).alarms(),
                         [("w_[0]", None), ("w_[1]", None)])
        e = self.failure("CriterionFailed", r(NO_VALID).alarms, "WValid")
        self.assertEqual(e.levels, [("w_[0]", None), ("w_[1]", None)])


def mission(*flags: str) -> dynxtce.Mission:
    """Reads the mission into the run-time codec, with the functions of
    its algorithms but Unset set.

    Args:
        *flags: The readings besides BASE.

    Returns:
        The mission.
    """
    m = dynxtce.Mission([(MISSION / "hook-failures.xtce").read_bytes()],
                        resolve_open=BASE + list(flags))
    m.set_algorithm("Present", present)
    m.set_algorithm("Valid", valid)
    m.set_algorithm("WValid", valid)
    m.set_algorithm("Context", context)
    m.set_algorithm("Level", level)
    m.set_algorithm("Sum", checksum)
    return m


class RunTimeTests(unittest.TestCase):
    """The mission in the run-time codec."""

    def setUp(self):
        hf.HOOKS.clear()
        hf.HOOKS.update(FUNCTIONS)
        self.m = mission("validity-effect:no-alarm")
        self.p = self.m.container(self.m.top, "/Sat/P")

    def unpacked(self, c: int):
        """Unpacks a packet with a right checksum.

        Args:
            c: C.

        Returns:
            The scratch holding it.
        """
        scratch = self.m.scratch()
        self.m.unpack(self.p, packet(c), scratch)
        return scratch

    def store_with(self, c: int):
        """Gives a store holding a packet with C set to ``c``.

        Args:
            c: C.

        Returns:
            The store.
        """
        store = self.m.store()
        store.commit(self.unpacked(1))
        store.set(self.m.parameter(self.m.top, "/Sat/C"), c)
        return store

    def test_every_value_is_judged_when_each_function_answers(self):
        self.assertEqual(self.m.alarms(self.unpacked(1)),
                         [("A", "warning"), ("L", "warning"), ("U", "normal")])

    def test_a_function_set_after_unpacking_is_the_one_called(self):
        # Before, a scratch kept the functions it took when it unpacked.
        scratch = self.unpacked(1)
        self.assertEqual(self.m.validity(scratch), [("V", True), ("A", True)])
        self.m.set_algorithm("Level", lambda c: 3)
        self.m.set_algorithm("Valid", lambda c: False)
        self.assertEqual(self.m.alarms(scratch),
                         [("A", None), ("L", "distress"), ("U", "normal")])
        self.assertEqual(self.m.validity(scratch), [("V", False), ("A", False)])
        m = mission("validity-effect:withhold", "withheld-input:absent")
        scratch = m.scratch()
        m.unpack(m.container(m.top, "/Sat/P"), packet(1), scratch)
        self.assertEqual(m.derived(scratch), [("D", 4.0)])
        m.set_algorithm("Valid", lambda c: False)
        self.assertEqual(m.derived(scratch), [("D", None)])

    def test_a_criterion_that_fails_stops_unpacking_and_packing(self):
        with self.assertRaisesRegex(dynxtce.PacketError, "Present"):
            self.m.unpack(self.p, bytes_with(NO_PRESENT), self.m.scratch())
        with self.assertRaisesRegex(dynxtce.PacketError, "Present"):
            self.m.pack(self.p, self.store_with(NO_PRESENT))

    def test_a_validity_criterion_that_fails_is_an_error(self):
        scratch = self.unpacked(NO_VALID)
        with self.assertRaisesRegex(dynxtce.PacketError, "Valid"):
            self.m.validity(scratch)
        with self.assertRaisesRegex(dynxtce.PacketError, "Valid") as cm:
            self.m.alarms(scratch)
        self.assertEqual(cm.exception.levels,
                         [("A", None), ("L", "warning"), ("U", "normal")])

    def test_an_alarm_context_criterion_that_fails_is_an_error(self):
        scratch = self.unpacked(NO_CONTEXT)
        for judge in (lambda: self.m.alarms(scratch),
                      lambda: self.m.monitor_alarms(scratch, self.m.monitor(),
                                                    0.0)):
            with self.assertRaisesRegex(dynxtce.PacketError, "Context") as cm:
                judge()
            self.assertEqual(cm.exception.levels,
                             [("A", None), ("L", "warning"), ("U", "normal")])

    def test_a_custom_alarm_that_fails_is_an_error(self):
        judged = [("A", "normal"), ("L", None), ("U", "normal")]
        for c, text in ((NO_LEVEL, "Level"), (LEVEL_SIX, "Level gave 6")):
            with self.assertRaisesRegex(dynxtce.PacketError, text) as cm:
                self.m.alarms(self.unpacked(c))
            self.assertEqual(cm.exception.levels, judged)
        for wide in (-1, 256):
            self.m.set_algorithm("Level", lambda c, wide=wide: wide)
            with self.assertRaisesRegex(ValueError, f"level {wide}"):
                self.m.alarms(self.unpacked(1))

    def test_an_exception_a_function_raises_is_raised_as_it_is(self):
        class Refused(Exception):
            pass

        def refuse(**_):
            raise Refused()

        for name in ("Valid", "Context", "Level"):
            m = mission("validity-effect:no-alarm")
            m.set_algorithm(name, refuse)
            s = m.scratch()
            m.unpack(m.container(m.top, "/Sat/P"), packet(1), s)
            with self.assertRaises(Refused):
                m.alarms(s)

    def test_a_custom_checksum_that_fails_is_an_error(self):
        with self.assertRaisesRegex(dynxtce.PacketError, "Sum"):
            self.m.unpack(self.p, bytes_with(NO_SUM), self.m.scratch())
        with self.assertRaisesRegex(dynxtce.PacketError, "Sum"):
            self.m.pack(self.p, self.store_with(NO_SUM))

    def test_a_withholding_criterion_that_fails_is_an_error(self):
        m = mission("validity-effect:withhold", "withheld-input:absent")
        p = m.container(m.top, "/Sat/P")

        def unpacked(c: int):
            scratch = m.scratch()
            m.unpack(p, packet(c), scratch)
            return scratch

        self.assertEqual(m.derived(unpacked(1)), [("D", 4.0)])
        self.assertEqual(m.derived(unpacked(INVALID)), [("D", None)])
        with self.assertRaisesRegex(dynxtce.PacketError, "Valid"):
            m.derived(unpacked(NO_VALID))
        # A's alarm reads A itself as it is, as the generated Python's
        # does.
        self.assertEqual(m.alarms(unpacked(1))[0], ("A", "warning"))
        self.assertEqual(m.alarms(unpacked(INVALID))[0], ("A", None))
        with self.assertRaisesRegex(dynxtce.PacketError, "Valid") as cm:
            m.alarms(unpacked(NO_VALID))
        self.assertEqual(cm.exception.levels[0], ("A", None))


if __name__ == "__main__":
    unittest.main()
