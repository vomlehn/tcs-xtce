"""Conversion of scalar values to their text forms, shared by the packet
runtime and tcs-xtce's XML: the formats are identical in the Rust, C++ and
Python libraries, so that all three write a given value the same way. It
is ``tcsxtce::value`` in Rust, through :mod:`tcsxtce._native`.
"""

from __future__ import annotations

from ._native import f_double

__all__ = ["f_double"]
