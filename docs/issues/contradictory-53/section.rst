.. _contradictory 53:

Contradictory 53: ``changeThreshold`` called a flag
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description calls an encoding's ``changeThreshold`` "A flag
to a real processing system on whether to collect or store this value if
it does not change enough." The schema makes it a number, "the minimum
change in value that is significant ... If the value is unspecified or
zero, any change is significant", a ``NonNegativeLongType`` on an
integer encoding and a ``double`` on a float one; a flag's value such as
``true`` is invalid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``changeThreshold``
  (line 4167); ``FloatDataEncodingType``'s (line 4075).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 3931 and 3839.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no ``changeThreshold``.
* 660.1-G-2: 4.3.2.2.5.6.4, "changeThreshold", p. 4-33, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 53 in the manual
<tcs-xtce.html#reading-contradictory-53>`__.

Why no option: tcs-xtce computes nothing from ``changeThreshold``, so none of
its output depends on the reading; the schema's types (XTCE 1.3 schema,
lines 4075 and 4167) decide only what a document may hold.

Differences between XTCE versions that bear on it: `1112-192
<xtce-version-differences.html#v1112-192>`__.
