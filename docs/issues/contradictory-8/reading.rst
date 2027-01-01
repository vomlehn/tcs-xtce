8. .. _reading-contradictory-8:

   **What** ``SizeRangeInCharacters`` **restricts** (`contradictory 8`_).
   tcs-xtce reads it as restricting the character set: each of a value's
   characters must have a Unicode code point from its ``minInclusive``
   to its ``maxInclusive``, whatever the value's length. Decoding and
   encoding refuse a value with a character outside it with
   ``OutOfRange``, as they refuse a value outside its valid range, and
   an ``initialValue`` with one is refused when the document is read. A
   ``minInclusive`` below 0, or above the ``maxInclusive``, is refused
   as invalid. It gives a string no length, so a string parameter with
   no data encoding takes its room as any other does (see Session
   variables under `The current value table (CVT)`_). The public
   documents that use it (the BogusSAT documents, with
   ``minInclusive="1" maxInclusive="256"``) are read the same way: every
   character from U+0001 to U+0100 is allowed.

   Why no option: three normative texts disagree, the element's name
   (a number of characters), its annotation ("The size in bits",
   XTCE 1.3 schema, line 3751) and ``StringDataType``'s annotation, that
   it "restricts the character set" and that a telemetered value not
   meeting it "is invalid" (line 3744). The Element Description sides
   with ``StringDataType``'s annotation: it "is used to clip the
   character set", its example limiting it to ASCII (660.1-G-2,
   4.3.2.4.2.8, p. 4-71), and so tcs-xtce follows it. The
   ``--resolve-open`` issue ``size-range``, with its ``reject`` and
   ``characters`` readings, is gone. The Element Description gives its
   example's bounds in hexadecimal, ``0x00`` and ``0x7F``, which the
   XTCE 1.2 and 1.3 schemas' ``long`` bounds don't allow, so such a
   document is refused when it is validated; decimal bounds, ``0`` and
   ``127``, say the same.
