5. .. _reading-undefined-5:

   **Binary values that aren't whole bytes** (`undefined 5`_). By
   default tcs-xtce refuses binary data of a fixed size that isn't whole
   bytes as unsupported (``--resolve-open binary-partial:reject``), a
   string held as such data included. ``binary-partial:right-aligned``
   holds such a value right-aligned, as a number is: the first byte has
   zeros above the bits that don't make a whole byte, so a 12-bit value
   whose bits are ``ABC`` is ``0A BC``; ``binary-partial:tcsxtce-0`` and
   ``all:tcsxtce-0`` give it too. It is tcs-xtce's own reading, chosen to
   agree with the schema's rule for a binary ``initialValue``, whose
   "Extra bits are truncated from the MSB (leftmost)" (XTCE 1.3 schema,
   ``BinaryDataType``, lines 3363 and 3365), and an ``initialValue`` is
   cut to the field's bits so. Least significant bit first, binary data
   of more than a byte must be whole bytes (`undefined 3`_); transformed
   binary data must be whole bytes (`undefined 30`_). Under
   ``right-aligned`` a string held as binary data must still be whole
   bytes, as its text would start with part of a byte: that is a
   limitation of tcs-xtce's own (see `Limitations`_), refused as
   unsupported.

   The schema settles only what a binary ``initialValue`` means: a
   ``hexBinary`` literal of whole bytes whose extra bits are dropped from
   its left, so that it is read right-aligned, as tcs-xtce reads it.
   Nothing says so of the ``hexBinary`` literals of comparisons and
   assignments (XTCE 1.3 schema, lines 1364, 4651 and 4697), nor how a
   decoded value is held in bytes, so the point stays open; as every
   such value is held in bytes, ``reject`` can't be narrowed to fewer
   of them.
