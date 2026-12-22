.. _contradictory 1:

Contradictory 1: A character set's own byte order and ``byteOrder``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``UTF-16LE``, ``UTF-16BE``, ``UTF-32LE`` and ``UTF-32BE`` fix a byte order,
and a string's encoding also has a ``byteOrder``, which may give the other;
the Element Description says this "may conflict with the byteOrder
attribute which should elicit at least a warning". In XTCE 1.2 and 1.3
``byteOrder`` has a default, ``mostSignificantByteFirst``, so an encoding
without one has that byte order, and ``UTF-16LE`` or ``UTF-32LE`` without
one conflicts with it too. Likewise "With UTF-16, encoded bits must be
prepended with a Byte Order Mark", and the same of ``UTF-32``, whose mark
gives the order too and may differ from ``byteOrder``. Nothing says which
wins. XTCE 1.1 has no ``byteOrder`` attribute, and its ``encoding`` has
no character set with a byte order of its own, so the conflict can't
arise in it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet", p.
  7, names only "UTF-8 or UTF-16" (see `contradictory 4`_).
* XTCE 1.3 schema: ``StringEncodingType`` (line 4386): ``UTF-16`` (lines
  4395 and 4397): "encoded bits must be prepended with a Byte Order Mark.
  This mark indicates whether the data is encoded in big or little
  endian."; ``UTF-16LE`` (lines 4400 and 4402): "will always be represented
  as little endian"; likewise ``UTF-16BE`` (line 4405), ``UTF-32`` (line
  4410), ``UTF-32LE`` (line 4415) and ``UTF-32BE`` (line 4420);
  ``DataEncodingType``'s ``byteOrder`` (line 3992), with
  ``default="mostSignificantByteFirst"``, so an encoding without one has
  that order.
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``StringEncodingType`` (line 4117), ``UTF-16``
  (lines 4126 and 4128) to ``UTF-32BE`` (lines 4151 and 4153);
  ``byteOrder`` (line 3760), with the same default.
* XTCE 1.1 specification: not addressed; 7.1.2.1, "ParameterTypeSet", p.
  9: "UTF-8 or UTF-16".
* XTCE 1.1 schema: not addressed; ``StringDataEncodingType``'s
  ``encoding`` (line 2271) is ``UTF-8`` or ``UTF-16`` with no mention of
  a mark, and the byte order is the ``ByteOrderList`` element (line 2153),
  whose annotation (line 2155) says "If not included, it is assumed that
  the most significant byte is first, least significant byte last."; it
  has no ``byteOrder`` attribute.
* 660.1-G-2: 4.3.2.2.5.5.2, "encoding Attribute", p. 4-28: "Where the byte
  order is applicable, it may conflict with the byteOrder attribute which
  should elicit at least a warning in any implementation."; 4.3.2.4.2.7.2,
  "Encoding Attribute", p. 4-70: "some have byte order marks or other meta
  data that should be accounted for in the size."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 1 in the manual
<tcs-xtce.html#reading-contradictory-1>`__.

Differences between XTCE versions that bear on it: `1112-200
<xtce-version-differences.html#v1112-200>`__.
