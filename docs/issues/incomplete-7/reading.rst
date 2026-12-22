7. .. _reading-incomplete-7:

   **Encoding a container whose** ``RestrictionCriteria`` **fixes
   values** (`incomplete 7`_). Only the run-time codec meets the point.
   The generated code has no field for a value a ``RestrictionCriteria``
   fixes and writes it as a constant, so no such value is ever left
   unset there, and the code is the same under every reading. The
   run-time codec holds such a value in a slot the program may set or
   leave unset. A value set to the one fixed is packed, and one set to
   another is refused with ``Requires``, under every reading, as no
   source says a value given is replaced.

   Where the program leaves such a value unset, tcs-xtce refuses to pack
   it by default (``--resolve-open restriction-encode:reject``), as the
   readings differ only there; the error, ``NotGiven``
   (``XTCE_DYN_ERROR_NOT_GIVEN`` in C), names the value, the criterion
   and the issue. ``restriction-encode:fill-missing`` packs the value
   fixed, as the Element Description says of a command's criteria, that
   the system finds the values that make them true (660.1-G-2, 4.4.5.2.4.8,
   p. 4-168), and as tcs-xtce 0 did; ``restriction-encode:tcsxtce-0``
   and ``all:tcsxtce-0`` give it too. ``restriction-encode:must-give``
   refuses it with ``NotGiven``, as for any other value the program
   leaves unset. A value unpacking left in the store counts as given,
   and is written over with the one fixed, as under every reading. A
   value an ``ArgumentAssignment`` fixes isn't a
   ``RestrictionCriteria``'s, and is filled in under every reading.
   Refusing the document isn't offered: every derived container has such
   a value, so only an encoding that leaves one unset relies on the
   point, which ``reject`` refuses when it comes.
