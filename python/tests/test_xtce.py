"""Tests for the Python XTCE library (standard-library unittest only)."""

from __future__ import annotations

import doctest
import glob
import io
import os
import unittest

import tcsxtce_parse
from tcsxtce_parse import Document, ManagedBuffer, SpaceSystemType, XtceError

SAMPLES = sorted(glob.glob(os.path.join(os.path.dirname(__file__), "..", "..",
                                        "tests", "samples", "*.xtce")))


class RoundTrip(unittest.TestCase):
    def test_samples_exist(self):
        self.assertTrue(SAMPLES, "no samples; run `make samples`")

    def test_samples_round_trip(self):
        for path in SAMPLES:
            with self.subTest(path=os.path.basename(path)):
                doc = Document.from_file(path)
                first = doc.to_bytes()
                again = Document.from_bytes(first)
                self.assertEqual(again.root, doc.root)
                self.assertEqual(again.to_bytes(), first)

    def test_build_and_serialize(self):
        ss = SpaceSystemType(name="Built",
                             short_description='a "quoted" <desc>')
        doc = Document(ss)
        back = Document.from_bytes(doc.to_bytes())
        self.assertEqual(back.root, ss)

    def test_choice_constructors(self):
        names = [name for name in dir(tcsxtce_parse) if name.endswith("Choice")]
        self.assertTrue(names)
        for name in names:
            cls = getattr(tcsxtce_parse, name)
            self.assertIn(cls().name, cls.NAMES)


class Buffers(unittest.TestCase):
    def test_output_buffer_is_reused(self):
        doc = Document.from_file(SAMPLES[0])
        with doc.serialize() as view:
            n = len(view)
        cap = doc.output.capacity
        storage = doc.output._data
        for _ in range(3):
            with doc.serialize() as view:
                self.assertEqual(len(view), n)
            self.assertEqual(doc.output.capacity, cap)
            self.assertIs(doc.output._data, storage)

    def test_input_buffer_is_reused(self):
        with open(SAMPLES[0], "rb") as f:
            data = f.read()
        doc = Document.from_bytes(data)
        cap = doc.input.capacity
        doc.load(data)
        doc.read_from(io.BytesIO(data))
        self.assertEqual(doc.input.capacity, cap)

    def test_managed_buffer(self):
        b = ManagedBuffer(4)
        b.write(b"abc")
        b.write(b"defgh")
        self.assertEqual(b.getvalue(), b"abcdefgh")
        b.clear()
        self.assertEqual(len(b), 0)
        self.assertGreaterEqual(b.capacity, 8)

    def test_load_from_stream_without_readinto(self):
        class Reader:
            """A stream with read() but no readinto(), returning more bytes
            than the buffer has room for."""

            def __init__(self, data):
                self.stream = io.BytesIO(data)

            def read(self, n=-1):
                return self.stream.read(n)

        data = bytes(range(256)) * 40
        for stream in (Reader(data), io.BytesIO(data)):
            buf = ManagedBuffer(16)
            self.assertEqual(buf.load_from(stream), len(data))
            self.assertEqual(buf.getvalue(), data)

    def test_close_releases(self):
        with Document() as doc:
            doc.to_bytes()
        self.assertEqual(doc.output.capacity, 0)


class Errors(unittest.TestCase):
    def test_unknown_element_has_line(self):
        with self.assertRaises(XtceError) as cm:
            Document.from_bytes(b"<SpaceSystem name='a'>\n<Bogus/>"
                                b"</SpaceSystem>")
        self.assertEqual(cm.exception.line, 2)
        self.assertIn("Bogus", cm.exception.message)

    def test_reference_with_white_space(self):
        """A name reference holding white space is refused, at its line."""
        with self.assertRaises(XtceError) as cm:
            Document.from_bytes(
                b"<SpaceSystem xmlns='http://www.omg.org/spec/XTCE/20250214'"
                b" name='S'>\n<TelemetryMetaData><ParameterSet>\n"
                b"<Parameter name='P' parameterTypeRef='A B'/>\n"
                b"</ParameterSet></TelemetryMetaData></SpaceSystem>")
        self.assertEqual(cm.exception.line, 3)
        self.assertIn("attribute parameterTypeRef on <Parameter>: the "
                      "reference 'A B' holds white space", cm.exception.message)

    def test_missing_attribute(self):
        with self.assertRaisesRegex(XtceError, "name"):
            Document.from_bytes(b"<SpaceSystem/>")

    def test_wrong_root(self):
        with self.assertRaisesRegex(XtceError, "root"):
            Document.from_bytes(b"<Other name='a'/>")

    def test_malformed(self):
        with self.assertRaises(XtceError):
            Document.from_bytes(b"<SpaceSystem name='a'>")

    def test_xtce_1_2_names_the_tools_that_read_it(self):
        with self.assertRaises(XtceError) as cm:
            Document.from_bytes(b"<SpaceSystem xmlns="
                                b"'http://www.omg.org/spec/XTCE/20180204'"
                                b" name='a'/>")
        self.assertIn("XTCE 1.2's namespace", cm.exception.message)
        self.assertIn("tcs-xtce command", cm.exception.message)
        self.assertIn("tcs-xtcee convert FILE --to 1.3", cm.exception.message)

    def test_xtce_1_1_is_not_read(self):
        with self.assertRaises(XtceError) as cm:
            Document.from_bytes(b"<SpaceSystem xmlns="
                                b"'http://www.omg.org/space/xtce'"
                                b" name='a'/>")
        self.assertIn("XTCE 1.1's namespace", cm.exception.message)
        self.assertIn("tcs-xtce reads XTCE 1.2 and 1.3 only",
                      cm.exception.message)

    def test_utf16_mismatch_has_line(self):
        text = "<?xml version='1.0' encoding='UTF-8'?><SpaceSystem name='a'/>"
        with self.assertRaisesRegex(XtceError, "UTF-16") as cm:
            Document.from_bytes(text.encode("utf-16"))
        self.assertEqual(cm.exception.line, 1)
        self.assertIn('encoding="UTF-8"', cm.exception.message)


class Encodings(unittest.TestCase):
    def test_utf16_reads_as_utf8(self):
        text = ("<SpaceSystem name='\u00e9'><LongDescription>\U0001d11e"
                "</LongDescription></SpaceSystem>")
        want = Document.from_bytes(text.encode()).root
        bare = "<?xml version='1.0' encoding='UTF-16LE'?>" + text
        for data in (text.encode("utf-16"), bare.encode("utf-16-le")):
            with self.subTest(data=data[:8]):
                self.assertEqual(Document.from_bytes(data).root, want)


def load_tests(loader, tests, ignore):
    tests.addTests(doctest.DocTestSuite(tcsxtce_parse))
    return tests


if __name__ == "__main__":
    unittest.main()
