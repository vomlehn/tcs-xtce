.. _contradictory 10:

Contradictory 10: An enumeration's value written as a number
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a comparison's or assignment's value for an enumerated
type is a string "from EnumerationList", a label, and the Element
Description says so too and assigns a label in one example; but in
another it assigns the number ``1`` to an enumerated argument. A value
that is a number may be the enumeration's value or a label that happens
to be a number.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType``'s ``value`` attribute (lines 4695
  and 4697), ``ArgumentAssignmentType``'s ``argumentValue`` (lines 1362
  and 1364) and ``ParameterToSetType``'s ``NewValue`` (lines 2266 and
  2268): "enum=xs:string from EnumerationList"; ``ComparisonCheckType``'s
  ``Value`` (lines 4649 and 4651): "enum data type using label name".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``ComparisonType``'s ``value``
  (lines 4421 and 4423), ``ArgumentAssignmentType``'s ``argumentValue``
  (lines 1325 and 1327), ``ParameterToSetType``'s ``NewValue`` (lines
  2202 and 2204) and ``ComparisonCheckType``'s ``Value`` (lines 4375 and
  4377).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``ArgumentAssignment``'s
  ``argumentValue`` (line 965) and ``ComparisonType``'s ``value`` (line
  2404) have no annotation, and ``ComparisonCheckType``'s ``Value``
  (line 2391) says only "Value is assumed to be of the same type as the
  comparison Parameter".
* 660.1-G-2: 3.4.3.2.6, "value Attribute", p. 3-9: "for enumerations one
  of the valid labels for the ParameterType is specified"; 4.4.5.2.3.3,
  "ArgumentAssignmentList Element", p. 4-163: ``argumentValue="ON"``; but
  5.6.2, "MetaCommand/CommandContainer Inheritance", p. 5-21:
  ``argumentValue="1"`` (and p. 5-21 again, ``argumentValue="0"``) for the
  argument of type ``ONorOFFEnum``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Why no option: the schema, XTCE's normative part (XTCE 1.3, clause 2,
p. 1, and 6.3, p. 16), gives a label in every place, as the Element
Description's text does; only an example of the Element Description
conflicts with it.

tcs-xtce's reading: `contradictory 10 in the manual
<tcs-xtce.html#reading-contradictory-10>`__.
