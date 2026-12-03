"""Managed byte buffers.

A :class:`ManagedBuffer` allocates its storage up front and keeps it between
uses: clearing only resets the logical length, and writes go into the
existing allocation.  Buffers are owned by the objects that use them (a
:class:`~tcsxtce.packet.Codec`, or tcs-xtce's ``Document``), so the memory
lives as long as that object and is released with it.  The storage is the
``tcsxtce`` crate's ``Buffer``, through :mod:`tcsxtce._native`.
"""

from __future__ import annotations

from . import _native

DEFAULT_CAPACITY = _native.DEFAULT_CAPACITY


class ManagedBuffer:
    """A preallocated, reusable byte buffer.

    Attributes:
        _data: The storage, the crate's buffer, which ``BitWriter`` writes
               into.
    """

    __slots__ = ("_data",)

    def __init__(self, capacity: int = DEFAULT_CAPACITY) -> None:
        """Makes an empty buffer.

        Args:
            capacity: The bytes to allocate.
        """
        self._data = _native.Buffer(capacity)

    def __len__(self) -> int:
        """The bytes the buffer holds."""
        return len(self._data)

    @property
    def capacity(self) -> int:
        """Bytes currently allocated (always at least ``len(self)``)."""
        return self._data.capacity

    def clear(self) -> None:
        """Discard the contents but keep the allocation."""
        self._data.clear()

    def reserve(self, additional: int) -> None:
        """Ensures room for at least ``additional`` more bytes.

        Args:
            additional: How many bytes past the current length must fit.
        """
        self._data.reserve(additional)

    def resize(self, n: int) -> None:
        """Sets the length to ``n`` bytes, zero filling any new bytes.

        Args:
            n: The new length in bytes.
        """
        self._data.resize(n)

    def write(self, data) -> None:
        """Appends bytes-like ``data``.

        Args:
            data: The bytes to append.
        """
        self._data.write(data)

    def load(self, data) -> None:
        """Replace the contents with ``data``, reusing the allocation."""
        self._data.load(data)

    def load_from(self, stream, chunk: int = 64 * 1024) -> int:
        """Replaces the contents with everything read from a binary stream.

        Args:
            stream: A binary stream; its ``read`` is used if it has one,
                    else its ``readinto``.
            chunk:  Kept for callers of earlier versions: the buffer grows
                    as the crate's does.

        Returns:
            The number of bytes read, the buffer's new length.
        """
        return self._data.load_from(stream, chunk)

    def view(self) -> memoryview:
        """A view of the contents, of a copy of them that later changes to
        the buffer don't change."""
        return self._data.view()

    def getvalue(self) -> bytes:
        """A copy of the contents."""
        return self._data.getvalue()
