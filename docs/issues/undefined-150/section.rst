.. _undefined 150:

Undefined 150: White space at the ends of a Unit's text
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Unit`` gives its unit, such as ``m/s``, as its text. The schemas make
``UnitType`` mixed content, so its text is kept as written, white space
and all, and nothing says whether white space at either end, such as
that left by a line break before the closing tag, is part of the unit.
The specification says only that a ``Unit`` holds the units, and the
Element Description's examples have none.

Locations:

* XTCE 1.3 specification: 6.2.3, "Unit", p. 16, a sentence that doesn't
  address it.
* XTCE 1.3 schema: ``UnitType`` (line 5643), ``mixed="true"``; ``Unit``
  in ``UnitSetType`` (line 3778).
* XTCE 1.2 specification: as XTCE 1.3, 6.2.3, p. 16.
* XTCE 1.2 schema: ``UnitType`` (line 5283); ``Unit`` (line 3617).
* XTCE 1.1 specification: 7.2.3, "Unit", p. 16, the same sentence.
* XTCE 1.1 schema: ``UnitType`` (line 2957); ``Unit`` (line 1929).
* 660.1-G-2: 4.3.2.2.4, "UnitSet", pp. 4-21 and 4-22, whose examples
  have no such white space.

tcs-xtce's reading: `undefined 150 in the manual
<tcs-xtce.html#reading-undefined-150>`__.
