"""Tests of doc_headers.py's Rust checks, for issues it once let pass."""

import importlib.util
import unittest
from pathlib import Path

_SPEC = importlib.util.spec_from_file_location(
    "doc_headers", Path(__file__).with_name("doc_headers.py"))
doc_headers = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(doc_headers)

# A function whose header another's was run into: an item was put
# between `first`'s header and `first` itself.
RUN_TOGETHER = '''
/// Gives the first.
///
/// # Arguments
///
/// * `a` - A number.
///
/// # Returns
///
/// The first.
/// Gives the second.
///
/// # Arguments
///
/// * `b` - A number.
///
/// # Returns
///
/// The second.
fn second(b: u32) -> u32 {
    let c = b + 1;
    let d = c * 2;
    let e = d - 3;
    e
}
'''

# A function with an attribute over several lines, after another
# function: the earlier one's header isn't this one's.
SPREAD_ATTRIBUTE = '''
impl A {
    /// Gives the first.
    ///
    /// # Returns
    ///
    /// The first.
    fn first(&self) -> u32 {
        let c = 1;
        let d = c * 2;
        let e = d - 3;
        e
    }
}

#[pymethods]
impl B {
    /// Makes one.
    ///
    /// # Arguments
    ///
    /// * `b` - A number.
    /// * `c` - Another, if any.
    ///
    /// # Returns
    ///
    /// The new one.
    #[new]
    #[pyo3(signature = (b,
                        c = None))]
    fn new(b: u32, c: Option<u32>) -> Self {
        let d = b + 1;
        let e = d * 2;
        let f = e - 3;
        B { f, c }
    }
}
'''

# A function with an attribute over more than eight lines, as a Python
# constructor's keyword arguments take: its header is still found.
LONG_ATTRIBUTE = """
#[pymethods]
impl B {
    /// Makes one.
    ///
    /// # Arguments
    ///
    /// * `b` - A number.
    ///
    /// # Returns
    ///
    /// The new one.
    #[new]
    #[pyo3(signature = (
        b = 1,
        c = 2,
        d = 3,
        e = 4,
        f = 5,
        g = 6,
        h = 7,
        i = 8,
        j = 9,
    ))]
    fn new(b: u32) -> Self {
        let d = b + 1;
        let e = d * 2;
        let f = e - 3;
        B { f }
    }
}
"""


def found(text: str) -> list[str]:
    """Checks Rust text as doc_headers.py does.

    Args:
        text: The Rust code.

    Returns:
        What it found wrong, one line each.
    """
    probs = doc_headers.Problems(Path("t.rs"))
    doc_headers.check_rust(probs, text)
    return [str(f) for f in probs.found]


class RustHeaderTest(unittest.TestCase):
    """The Rust header checks."""

    def test_headers_run_together_are_found(self) -> None:
        """A heading twice in one header is reported."""
        got = found(RUN_TOGETHER)
        self.assertTrue(any("# Arguments appears twice" in g for g in got), got)

    def test_a_spread_attribute_ends_the_header(self) -> None:
        """An attribute over several lines doesn't take in earlier code."""
        self.assertEqual(found(SPREAD_ATTRIBUTE), [])

    def test_a_long_attribute_keeps_the_header(self) -> None:
        """An attribute over more than eight lines hides no header."""
        self.assertEqual(found(LONG_ATTRIBUTE), [])


if __name__ == "__main__":
    unittest.main()
