.. _undefined 78:

Undefined 78: Ordering booleans, strings and binary data
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``<``, ``<=``, ``>`` and ``>=`` may compare any value, but nothing says
how booleans, strings or binary data are ordered: whether false is
before true, whether text is ordered by its characters or its bytes, and
where binary data that is the start of other binary data stands.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonOperatorsType`` (line 4671), all six
  operators for any comparison; ``ComparisonType``'s ``value`` (line 4697):
  "string=xs:string; boolean=xs:boolean; binary=xs:hexBinary", with no
  order given for them.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonOperatorsType`` (line 4397) and
  ``ComparisonType``'s ``value`` (line 4423).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ComparisonOperatorsType`` (line 2408), all six
  operators.
* 660.1-G-2: 3.4.3.2.5, "comparisonOperator Attribute", p. 3-8: "==, <,
  <=, >, >=, and !=", with no word on the types they apply to.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 78 in the manual
<tcs-xtce.html#reading-undefined-78>`__.
