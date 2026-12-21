.. _undefined 20:

Undefined 20: Enumeration ranges that overlap
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``Enumeration``'s ``value`` to ``maxValue`` is an inclusive range of
raw values, but nothing says which label a raw value in two ranges has.
The schema says the list's values "cannot be duplicated", without saying
whether that covers ranges.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ValueEnumerationType``'s ``maxValue`` (lines 5688
  and 5690): "If max value is given, the label maps to a range where value
  is less than or equal to maxValue. The range is inclusive.";
  ``EnumeratedDataType``'s ``EnumerationList`` (lines 3503 and 3505):
  "Unordered list of label/value pairs where values cannot be
  duplicated."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``maxValue`` (lines 5328 and
  5330), ``EnumerationList`` (lines 3350 and 3352).
* XTCE 1.1 specification: not addressed; Annex A, p. 74,
  ``ValueEnumerationType`` has no ``maxValue``.
* XTCE 1.1 schema: not addressed; ``ValueEnumerationType`` (line 2965)
  has only ``value`` and ``label``, no ranges.
* 660.1-G-2: not addressed; 4.3.2.4.3.8, "MaxValue Attribute", p. 4-79:
  "the value and maxValue attributes form a range associated with the
  label".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 20 in the manual
<tcs-xtce.html#reading-undefined-20>`__.
