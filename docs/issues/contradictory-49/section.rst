.. _contradictory 49:

Contradictory 49: Who maps an enumeration's values to labels
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says, of an enumerated type's ``initialValue``,
"The mapping of values to labels is defined by the implementation." But
the type's ``EnumerationList`` defines that mapping, as the schema and
the Element Description's own next sections say: each ``Enumeration``
gives a ``value`` (or range to ``maxValue``) and its ``label``. See also
`undefined 13`_, on values the list doesn't give.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EnumerationListType`` (line 3519), a sequence of
  ``Enumeration``; ``ValueEnumerationType`` (line 5679), its annotation
  (line 5681): "Describe a value and an associated string label";
  ``value`` (lines 5683 and 5685): "Numeric raw/uncalibrated value to
  associate with a string enumeration label."; ``maxValue`` (lines 5688
  and 5690): "the label maps to a range"; ``label`` (line 5693).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EnumerationListType`` (line 3366) and
  ``ValueEnumerationType`` (line 5319), with ``value``, ``maxValue`` and
  ``label`` (lines 5323, 5328 and 5333).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 58, the
  ``EnumerationList``'s ``Enumeration``; p. 74, ``ValueEnumerationType``:
  "Contains a value and an associated string label".
* XTCE 1.1 schema: ``EnumeratedDataType``'s ``EnumerationList`` (line
  2019); ``ValueEnumerationType`` (line 2965), with ``value`` and
  ``label``.
* 660.1-G-2: 4.3.2.4.3.3, initialValue Attribute, p. 4-77: "The
  intialValue attribute is set to one of the defined labels. The mapping
  of values to labels is defined by the implementation."; 4.3.2.4.3.6,
  EnumerationList/Enumeration Element, p. 4-78: "specifies the
  value/label pairs of the enumeration."; 4.3.2.4.3.7, Value Attribute,
  p. 4-78: "the integer value associated with the label."; 4.3.2.4.3.8,
  MaxValue Attribute, and 4.3.2.4.3.9, Label Attribute, p. 4-79.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 49 in the manual
<tcs-xtce.html#reading-contradictory-49>`__.

Why no option: the ``EnumerationList`` is the only mapping a document can give
(XTCE 1.3 schema, ``ValueEnumerationType``, lines 5679 to 5693; Element
Description, 4.3.2.4.3.6 to 4.3.2.4.3.9, pp. 4-78 and 4-79), and the sentence in
4.3.2.4.3.3 (p. 4-77) names no other.
