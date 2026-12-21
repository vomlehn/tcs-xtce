.. _undefined 92:

Undefined 92: A packet longer than its container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's size is the sum of its entries' sizes, or its
``BinaryEncoding``'s ``SizeInBits``. Nothing says what a decoder does
with the octets of a packet that go on after the container ends: whether
the packet is in error, or the octets are left for whatever comes next.
Any container may meet such a packet, as a packet's length is known only
when it arrives.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 472 and 474), which may "provide the size (when it can't be
  derived)", says nothing of data after the container.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 435 and 437), the same annotation.
* XTCE 1.1 specification: not addressed; Annex A, p. 25, the same
  annotation.
* XTCE 1.1 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 312 and 314), the same annotation.
* 660.1-G-2: not addressed; 4.3.4.8.1, "General", p. 4-138, gives a
  container's size as the sum of its entries' ("calculated by summing the
  lengths of the DataEncodings"), and nothing of a packet that is longer.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open trailing-data``, with the resolutions ``runtime-error``
(decoding fails where the packet is longer than the container) and
``ignore-trailing`` (the octets after the container are ignored). It
has no ``reject``, as any document can meet a longer packet. Once it is
built, ``runtime-error`` will be the default, and ``ignore-trailing``
selectable, replacing what tcs-xtce does now, which is to ignore those
octets (see `Known limitations in
the manual <tcs-xtce.html#known-limitations>`__). See `Not implemented
in the manual <tcs-xtce.html#planned-undefined-92>`__.
