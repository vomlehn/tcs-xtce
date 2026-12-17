"""Tests of the digest, tcsxtce_parse.digest, the Rust digest through the
extension module; the xtce-digest command is Rust, and
rust/tests/xtce_digest.rs tests it."""

import doctest
import hashlib
import tempfile
import unittest
from pathlib import Path

import tcsxtce_parse.digest
from tcsxtce import XtceError
from tcsxtce_parse.digest import (
    DIGEST_SIZE, UNORDERED, checked_digest, digest, digest_bytes, digest_file,
    digest_file_bytes, digest_files, digest_files_bytes, digest_set,
    digest_set_bytes, digest_string, encoding)

NS = "http://www.omg.org/spec/XTCE/20250214"

TYPES = ('<IntegerParameterType name="U8" signed="false"><IntegerDataEncoding '
         'sizeInBits="8"/></IntegerParameterType>',
         '<IntegerParameterType name="U16" signed="false"><IntegerDataEncoding '
         'sizeInBits="16"/></IntegerParameterType>')
PARAMS = ('<Parameter name="A" parameterTypeRef="U8"/>',
          '<Parameter name="B" parameterTypeRef="U16"/>')
ENTRIES = ('<ParameterRefEntry parameterRef="A"/>',
           '<ParameterRefEntry parameterRef="B"/>')


def doc(types=TYPES, params=PARAMS, entries=ENTRIES,
        root=f'xmlns="{NS}" name="Sat"', prefix="") -> str:
    """Builds a small XTCE document: SpaceSystem Sat with container C.

    Args:
        types:   The parameter types' XML, one string each.
        params:  The parameters' XML, one string each.
        entries: C's entries' XML, one string each.
        root:    The attributes of the root SpaceSystem element.
        prefix:  The namespace prefix to put on every element, or "" for
                 none.

    Returns:
        The document.
    """
    p = f"{prefix}:" if prefix else ""

    def tag(s: str) -> str:
        return s.replace("<", f"<{p}").replace(f"<{p}/", f"</{p}")

    body = (f"<TelemetryMetaData><ParameterTypeSet>{''.join(types)}"
            f"</ParameterTypeSet><ParameterSet>{''.join(params)}</ParameterSet>"
            "<ContainerSet><SequenceContainer "
            f'name="C"><EntryList>{"".join(entries)}</EntryList>'
            '</SequenceContainer></ContainerSet></TelemetryMetaData>')
    return f"<{p}SpaceSystem {root}>{tag(body)}</{p}SpaceSystem>"


def digest_of(text: str) -> str:
    """Gives the digest of a document given as text, from its UTF-8 bytes.

    Args:
        text: The document.

    Returns:
        The digest, in lowercase hex.
    """
    return digest(text.encode())


class DigestTests(unittest.TestCase):
    def test_same_meaning_same_digest(self):
        base = digest_of(doc())
        same = [
            # Attributes in another order.
            doc(root=f'name="Sat" xmlns="{NS}"',
                params=('<Parameter parameterTypeRef="U8" name="A"/>',
                        PARAMS[1])),
            # Comments, processing instructions and whitespace between elements.
            '<?xml version="1.0"?>\n<!-- a comment -->\n'
            + doc().replace("><", ">\n  <!-- c -->\n  <"),
            # Another namespace prefix.
            doc(root=f'xmlns:x="{NS}" name="Sat"', prefix="x"),
            # Unordered collections in another order.
            doc(types=TYPES[::-1], params=PARAMS[::-1])]
        for text in same:
            self.assertEqual(digest_of(text), base, text)

    def test_different_meaning_different_digest(self):
        base = digest_of(doc())
        different = [
            # Entries are encoded in order.
            doc(entries=ENTRIES[::-1]),
            # Attribute values and names.
            doc(params=('<Parameter name="A" parameterTypeRef="U16"/>',
                        PARAMS[1])),
            doc(root=f'xmlns="{NS}" name="Sat2"'),
            # Elements added or removed.
            doc(entries=ENTRIES[:1])]
        for text in different:
            self.assertNotEqual(digest_of(text), base, text)

    def test_text_content(self):
        def described(text: str) -> str:
            return doc(params=('<Parameter name="A" parameterTypeRef="U8">'
                               f'<LongDescription>{text}</LongDescription>'
                               '</Parameter>', PARAMS[1]))

        base = digest_of(described("hot"))
        self.assertEqual(digest_of(described("\n   hot  ")), base)
        self.assertNotEqual(digest_of(described("cold")), base)


class LibraryTests(unittest.TestCase):
    def test_string_and_file_give_the_digest(self):
        text = doc()
        self.assertEqual(digest_string(text), digest_of(text))
        self.assertEqual(digest_string(text.encode()), digest_of(text))
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "sat.xtce"
            p.write_text(text)
            self.assertEqual(digest_file(p), digest_of(text))
            self.assertEqual(digest_file(str(p)), digest_of(text))

    def test_only_valid_xtce_is_digested(self):
        for text in ("<SpaceSystem", "<other/>"):
            with self.subTest(text=text), self.assertRaises(XtceError):
                digest_string(text)
        with self.assertRaises(OSError):
            digest_file("/nonexistent/x.xtce")


class SetTests(unittest.TestCase):
    """The digest of a mission split across several documents."""

    def test_definition(self):
        a, b = doc(), doc(root=f'xmlns="{NS}" name="Other"')
        codes = sorted([encoding(a.encode()), encoding(b.encode())])
        self.assertEqual(digest_set([a, b]),
                         hashlib.sha256(b"".join(codes)).hexdigest())

    def test_one_document_has_its_own_digest(self):
        self.assertEqual(digest_set([doc()]), digest_of(doc()))

    def test_order_does_not_matter(self):
        a, b = doc(), doc(root=f'xmlns="{NS}" name="Other"')
        self.assertEqual(digest_set([a, b]), digest_set([b.encode(), a]))
        self.assertNotEqual(digest_set([a, b]), digest_set([a]))
        with tempfile.TemporaryDirectory() as d:
            pa, pb = Path(d) / "a.xtce", Path(d) / "b.xtce"
            pa.write_text(a)
            pb.write_text(b)
            self.assertEqual(digest_files([pb, str(pa)]), digest_set([a, b]))

    def test_every_document_must_be_read(self):
        with self.assertRaises(XtceError):
            digest_set([doc(), "<other/>"])
        with self.assertRaises(OSError):
            digest_files(["/nonexistent/x.xtce"])


class BridgeTests(unittest.TestCase):
    """What the Python bridge to the Rust digest takes and gives."""

    def test_bytes_and_hex_agree(self):
        text = doc()
        self.assertEqual(digest_bytes(text).hex(), digest(text))
        self.assertEqual(len(digest_bytes(text)), DIGEST_SIZE)
        self.assertEqual(DIGEST_SIZE, 32)
        self.assertEqual(digest_bytes(text),
                         hashlib.sha256(encoding(text)).digest())
        self.assertEqual(digest_set_bytes([text]).hex(), digest_set([text]))
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "sat.xtce"
            p.write_text(text)
            self.assertEqual(digest_file_bytes(p).hex(), digest(text))
            self.assertEqual(digest_files_bytes([p]).hex(), digest(text))

    def test_documents_may_be_any_bytes_like(self):
        text = doc()
        for data in (text, text.encode(), bytearray(text.encode()),
                     memoryview(text.encode())):
            with self.subTest(kind=type(data).__name__):
                self.assertEqual(digest(data), digest_of(text))
                self.assertEqual(digest_set([data]), digest_of(text))
        with self.assertRaises(TypeError):
            digest(12)

    def test_any_iterable_of_documents_or_paths(self):
        a, b = doc(), doc(root=f'xmlns="{NS}" name="Other"')
        self.assertEqual(digest_set(d for d in (a, b)), digest_set([a, b]))
        with tempfile.TemporaryDirectory() as d:
            pa, pb = Path(d) / "a.xtce", Path(d) / "b.xtce"
            pa.write_text(a)
            pb.write_text(b)
            self.assertEqual(digest_files(p for p in (pa, pb)),
                             digest_set([a, b]))

    def test_utf16_bytes_and_declared_str_agree(self):
        text = doc()
        want = digest_of(text)
        decl = '<?xml version="1.0" encoding="{}"?>'
        for data in ((decl.format("UTF-16") + text).encode("utf-16"),
                     (decl.format("UTF-16BE") + text).encode("utf-16-be"),
                     decl.format("UTF-16") + text,
                     decl.format("UTF-16LE") + text):
            with self.subTest(data=data[:12]):
                self.assertEqual(digest(data), want)
                self.assertEqual(digest_set([data]), want)
        with self.assertRaisesRegex(XtceError, "ISO-8859-1"):
            digest(decl.format("ISO-8859-1") + text)
        with self.assertRaisesRegex(XtceError, 'encoding="UTF-8"'):
            digest((decl.format("UTF-8") + text).encode("utf-16"))

    def test_checked_digest_checks_the_document(self):
        self.assertEqual(checked_digest(doc()), digest_of(doc()))
        # Well-formed, so it has a digest, but no SpaceSystem may hold
        # this element.
        bad = f'<SpaceSystem xmlns="{NS}" name="S"><Nonsense/></SpaceSystem>'
        self.assertTrue(digest(bad))
        with self.assertRaises(XtceError):
            checked_digest(bad)

    def test_unordered_is_the_rust_list(self):
        self.assertIsInstance(UNORDERED, frozenset)
        self.assertIn("ParameterSet", UNORDERED)
        self.assertNotIn("EntryList", UNORDERED)

    def test_errors_carry_their_line(self):
        with self.assertRaises(XtceError) as e:
            digest(f'<SpaceSystem xmlns="{NS}" name="S">\n<a></b>')
        self.assertEqual(e.exception.line, 2)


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
    tests.addTests(doctest.DocTestSuite(tcsxtce_parse.digest))
    return tests


if __name__ == "__main__":
    unittest.main()
