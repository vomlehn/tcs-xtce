"""Tests of the runtime's elementary functions in Python.

By default they are libm's, as in every language. CORE-MATH's correctly
rounded ones are there only in an extension module built with its
coremath-c feature, and a module generated with ``--resolve-open
calibration-precision:correctly-rounded`` checks for them when imported.
"""

import math
import unittest

from tcsxtce import packet as pk


class CalibrationPrecisionTest(unittest.TestCase):
    """Which library computes the elementary functions."""

    def test_math_op_is_close_to_pythons(self):
        """Checks libm's functions agree with Python's but for the last bit."""
        for x in (0.1, 0.5, 1.7, 3.0):
            self.assertAlmostEqual(pk.math_op("asinh", x), math.asinh(x),
                                   places=14)
            self.assertAlmostEqual(pk.math_op("sin", x), math.sin(x), places=14)

    def test_require_correctly_rounded(self):
        """Checks the check agrees with what the module was built with."""
        if pk.correctly_rounded_op is None:
            with self.assertRaises(ImportError) as e:
                pk.require_correctly_rounded()
            self.assertIn("coremath-c", str(e.exception))
        else:
            pk.require_correctly_rounded()
            self.assertIsNotNone(pk.correctly_rounded_polynomial)


if __name__ == "__main__":
    unittest.main()
