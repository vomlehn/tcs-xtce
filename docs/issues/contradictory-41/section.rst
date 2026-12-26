.. _contradictory 41:

Contradictory 41: Escapes in a string ``initialValue``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says a string type's ``initialValue`` "uses \\u
for Unicode escapes", and names no other escape; the schema says it "may
include C language style (\\n, \\t, \\", \\\\, etc.) escape sequences",
and names no ``\u``. C has had ``\u`` since C99, so the two meet only if
"C language style" means C99 or later and the Element Description's
``\u`` is C's (exactly four hexadecimal digits); neither says so. See
`undefined 23`_, on what "etc." covers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType``'s ``initialValue`` (line 3755),
  its annotation (line 3757): "Initial values for string types, may
  include C language style (\\n, \\t, \\", \\\\, etc.) escape sequences.";
  the same in ``ArgumentStringDataType`` (lines 3724 and 3726).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``StringDataType`` (lines 3598
  and 3600) and ``ArgumentStringDataType`` (lines 3571 and 3573).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 60: the same
  annotation, for ``StringDataType``; and p. 39, in a parameter's
  ``initialValue`` annotation: "Initial values for string types, may
  include C language style (\\n, \\t, \\", \\\\, etc.) escape sequences."
* XTCE 1.1 schema: the same annotation, ``StringDataType``'s
  ``initialValue`` (lines 2126 and 2128).
* 660.1-G-2: 4.3.2.4.2.3, initialValue Attribute, p. 4-69: "The
  initialValue attribute uses \\u for Unicode escapes characters."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 41 in the manual
<tcs-xtce.html#reading-contradictory-41>`__.
