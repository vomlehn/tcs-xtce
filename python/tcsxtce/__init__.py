"""The runtime for the packet codecs that tcs-xtce generates from a mission's
OMG XTCE document: flight software, run aboard the vehicle and on the ground
alike.

Generated code packs and unpacks its packets through :mod:`tcsxtce.packet`,
in the managed, preallocated buffers of :class:`ManagedBuffer`, as Rust's
does with the ``tcsxtce`` crate and C's and C++'s with ``tcsxtce.h``.

This package is only what generated code runs on. The packet runtime is
the ``tcsxtce`` crate's, through the extension module
:mod:`tcsxtce._native`, so that Python packs and unpacks packets as Rust,
C and C++ do. Reading and writing XTCE documents, and the digest two
programs that exchange packets compare to check that they were built from
the same XTCE, are the ``tcsxtce-parse`` crate's: see
:mod:`tcsxtce_parse`.
"""

from ._buffer import DEFAULT_CAPACITY, ManagedBuffer
from ._error import XtceError

__all__ = ["DEFAULT_CAPACITY", "ManagedBuffer", "XtceError"]
