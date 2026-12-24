.. _undefined 23:

Undefined 23: Escapes in a string value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A string's ``initialValue`` "may include C language style (\\n, \\t,
\\", \\\\, etc.) escape sequences", and "etc." leaves open which. The
Element Description instead speaks of "\\u" escapes.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType``'s ``initialValue`` (lines 3755 and
  3757): "Initial values for string types, may include C language style
  (\\n, \\t, \\", \\\\, etc.) escape sequences" (the same in
  ``ArgumentStringDataType``, lines 3724 and 3726, and in ``MemberType``'s
  ``initialValue``, lines 3678 and 3680).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``StringDataType``'s
  ``initialValue`` (lines 3598 and 3600), ``ArgumentStringDataType``'s
  (lines 3571 and 3573), ``MemberType``'s (lines 3525 and 3527).
* XTCE 1.1 specification: Annex A, p. 60, ``StringDataType``'s
  ``initialValue``, the same words; also p. 39 (an ``Argument``'s
  ``initialValue``) and p. 72 (a ``Parameter``'s).
* XTCE 1.1 schema: ``StringDataType``'s ``initialValue`` (lines 2126 and
  2128), the same annotation; also ``MetaCommandType``'s ``Argument``
  ``initialValue`` (lines 994 and 996) and ``ParameterSetType``'s
  ``Parameter`` ``initialValue`` (lines 2854 and 2856).
* 660.1-G-2: 4.3.2.4.2.3, "initialValue Attribute", p. 4-69: "The
  initialValue attribute uses \\u for Unicode escapes characters."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

That ``\u`` is one of the escapes, the specification and schemas leaving it
open, the Element Description settles (4.3.2.4.2.3, p. 4-69), so tcs-xtce reads
it with no option (`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). Neither gives
its form; tcs-xtce reads it as C reads a universal character name (ISO/IEC
9899:2024, 6.4.3), the schema calling the escapes "C language style". Which
other escapes "etc." covers is still open.

tcs-xtce's reading: `undefined 23 in the manual
<tcs-xtce.html#reading-undefined-23>`__.

Differences between XTCE versions that bear on it: `1112-585
<xtce-version-differences.html#v1112-585>`__.
