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

tcs-xtce's reading: `undefined 23 in the manual
<tcs-xtce.html#reading-undefined-23>`__.

Differences between XTCE versions that bear on it: `1112-585
<xtce-version-differences.html#v1112-585>`__.
