"""Tests of reading XTCE with typed callbacks, tcsxtce_parse.handler, the
Rust binding's handler::Observer through the extension module."""

import doctest
import threading
import unittest
from pathlib import Path

import tcsxtce_parse.handler
from tcsxtce import XtceError
from tcsxtce_parse import Document, ParameterType, SpaceSystemType
from tcsxtce_parse.handler import METHODS, parse, parse_file

DEMO = Path(__file__).resolve().parents[2] / "tests" / "mission" / "demo.xtce"

NS = "http://www.omg.org/spec/XTCE/20250214"


def tree_parameters(space: SpaceSystemType) -> list[str]:
    """Lists the names of the parameters a SpaceSystem holds, its nested
    SpaceSystems' included, from the tree.

    Args:
        space: The SpaceSystem.

    Returns:
        The names, sorted.
    """
    names = []
    for meta in (space.telemetry_meta_data, space.command_meta_data):
        if meta is not None and meta.parameter_set is not None:
            names += [i.value.name for i in meta.parameter_set.items
                      if i.name == "Parameter"]
    for s in space.space_system:
        names += tree_parameters(s)
    return sorted(names)


class Parameters:
    """A handler that collects the parameters it sees."""

    def __init__(self) -> None:
        self.names: list[str] = []

    def parameter_type(self, p: ParameterType) -> None:
        """Collects a parameter.

        Args:
            p: The parameter.
        """
        self.names.append(p.name)


class Order:
    """A handler that records the SpaceSystems and parameters it sees, in
    the order it sees them."""

    def __init__(self) -> None:
        self.seen: list[tuple[str, str]] = []

    def parameter_type(self, p: ParameterType) -> None:
        """Records a parameter.

        Args:
            p: The parameter.
        """
        self.seen.append(("parameter", p.name))

    def space_system_type(self, s: SpaceSystemType) -> None:
        """Records a SpaceSystem.

        Args:
            s: The SpaceSystem.
        """
        self.seen.append(("space", s.name))


class Stop(Exception):
    """What a handler raises to stop a read."""


class HandlerTests(unittest.TestCase):
    def test_methods_name_the_element_types(self):
        self.assertIn("space_system_type", METHODS)
        self.assertIn("parameter_type", METHODS)
        self.assertEqual(len(set(METHODS)), len(METHODS))

    def test_each_element_is_seen_with_the_tree_class(self):
        handler = Parameters()
        root = parse_file(DEMO, handler)
        self.assertIsInstance(root, SpaceSystemType)
        self.assertEqual(root, Document.from_file(DEMO).root)
        self.assertTrue(handler.names)
        self.assertEqual(sorted(handler.names), tree_parameters(root))

    def test_children_before_parents(self):
        handler = Order()
        root = parse(DEMO.read_bytes(), handler)
        self.assertEqual(handler.seen[-1], ("space", root.name))
        self.assertEqual(handler.seen[0][0], "parameter")

    def test_missing_methods_are_ignored(self):
        root = parse(DEMO.read_text(), object())
        self.assertEqual(root, Document.from_file(DEMO).root)

    def test_an_exception_stops_the_read(self):
        class Raises:
            def __init__(self) -> None:
                self.calls = 0

            def parameter_type(self, p: ParameterType) -> None:
                """Raises at the second parameter.

                Args:
                    p: The parameter.

                Raises:
                    Stop: Always, after the first.
                """
                self.calls += 1
                if self.calls == 2:
                    raise Stop(p.name)

        handler = Raises()
        with self.assertRaises(Stop):
            parse_file(DEMO, handler)
        self.assertEqual(handler.calls, 2)

    def test_bad_xtce_raises_xtce_error(self):
        for text in ("<SpaceSystem", f'<Other xmlns="{NS}"/>',
                     f'<SpaceSystem xmlns="{NS}"/>'):
            with self.subTest(text=text), self.assertRaises(XtceError):
                parse(text, Parameters())
        with self.assertRaises(OSError):
            parse_file("/nonexistent/x.xtce", Parameters())

    def test_threads_share_a_handler(self):
        handler = Parameters()
        data = DEMO.read_bytes()
        threads = [threading.Thread(target=parse, args=(data, handler))
                   for _ in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        one = Parameters()
        parse(data, one)
        self.assertEqual(sorted(handler.names), sorted(one.names * 4))


def load_tests(loader: unittest.TestLoader, tests: unittest.TestSuite,
               ignore: object) -> unittest.TestSuite:
    """Adds the module's doctests to its tests.

    Args:
        loader: The loader, unused.
        tests:  The module's tests.
        ignore: The pattern, unused.

    Returns:
        The tests, with the doctests.
    """
    tests.addTests(doctest.DocTestSuite(tcsxtce_parse.handler))
    return tests


if __name__ == "__main__":
    unittest.main()
