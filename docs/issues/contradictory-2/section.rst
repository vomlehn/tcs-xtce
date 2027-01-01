.. _contradictory 2:

Contradictory 2: A container's ``BinaryEncoding``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.1 and 1.2 a container's ``BinaryEncoding`` is a
``BinaryDataEncodingType``, with a bit order and a byte order. The Element
Description says "It has the same content as BinaryDataEncoding" and "The
Container/BinaryEncoding/@bitOrder and BinaryEncoding/ByteOrderList should
be ignored." XTCE 1.3 gives it a ``ContainerBinaryDataEncodingType``
without either, as the Element Description has it, but its annotation
still says it may "change byte order".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472), its
  annotation (line 474): "May be used to indicate error detection and
  correction, change byte order"; ``ContainerBinaryDataEncodingType`` (line
  3892) has ``ErrorDetectCorrect``, ``SizeInBits`` and the transform
  algorithms only, no ``bitOrder`` or ``byteOrder``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 435 and
  437), the same annotation, is a ``BinaryDataEncodingType`` (line 3695),
  which extends ``DataEncodingType``, with ``bitOrder`` (line 3759) and
  ``byteOrder`` (line 3760).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 25,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 312 and
  314), the same annotation, is a ``BinaryDataEncodingType`` (line 2282),
  with ``DataEncodingType``'s ``ByteOrderList`` (line 2153) and
  ``bitOrder`` (line 2159).
* 660.1-G-2: 4.3.4.7, "BinaryEncoding Element", p. 4-137: "It has the same
  content as BinaryDataEncoding."; its NOTE 1: "The
  Container/BinaryEncoding/@bitOrder and BinaryEncoding/ByteOrderList
  should be ignored."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 2 in the manual
<tcs-xtce.html#reading-contradictory-2>`__.

Why only a refusal: the 1.2 schema's annotation gives the orders an effect,
which the Element Description's note, not being normative, can't take away;
but no text says how that effect combines with each entry's own order.

Differences between XTCE versions that bear on it: `1213-073
<xtce-version-differences.html#v1213-073>`__, `1213-074
<xtce-version-differences.html#v1213-074>`__.
