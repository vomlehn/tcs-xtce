.. _undefined 77:

Undefined 77: Comparing a whole array or aggregate
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A comparison's ``parameterRef`` may name an array or an aggregate, and its
value is a string, but the forms given for that string are those of the
scalar types only; nothing says how an array or an aggregate is written to
compare with, nor what ``<`` and the like mean on one. An ``initialValue``
of an array or an aggregate is written in JSON.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (line 4684), its ``value`` (line
  4697): "integer=xs:integer; float=xs:double; string=xs:string;
  boolean=xs:boolean; binary=xs:hexBinary; enum=xs:string from
  EnumerationList; relative time= xs:duration; absolute time=xs:dateTime",
  nothing for an array or an aggregate; ``ComparisonCheckType``'s ``Value``
  (line 4651), the same; a parameter's ``initialValue`` (line 1106):
  "arrays using JSON syntax ... and aggregates using JSON syntax".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonType``'s ``value`` (line 4423)
  and ``ComparisonCheckType``'s ``Value`` (line 4377).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ComparisonCheckType``'s ``Value`` (line 2391):
  "Value is assumed to be of the same type as the comparison Parameter".
* 660.1-G-2: 3.4.3.2.6, "value Attribute", pp. 3-8 and 3-9: the formats
  of numbers, booleans, enumerations and times, nothing for an array or
  an aggregate.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 77 in the manual
<tcs-xtce.html#reading-undefined-77>`__.
