.. _ambiguous 22:

Ambiguous 22: A boolean's engineering value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A boolean's raw values are 0 and 1, but its engineering value can be read
two ways. The Element Description, saying how a comparison's value is
written, gives a boolean's as an ``xs:boolean``, true or false. The
schema calls ``oneStringValue`` the enumeration string that represents
the 1 value, and the Element Description says it is the string
associated with 1, which reads as the value being that text, as an
enumeration's value is its label. The type is "a simplified form of the
EnumeratedDataType", in the schema's words. `Ambiguous 8`_ is about how a
boolean value is written in a document; this is about what the value is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BooleanDataType`` (line 3396), its annotation (line
  3398): "This type is a simplified form of the EnumeratedDataType"; its
  ``oneStringValue`` (lines 3408 and 3410) and ``ArgumentBooleanDataType``'s
  (lines 3383 and 3385): "Enumeration string representing the 1 value".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``BooleanDataType`` (line 3243),
  ``oneStringValue`` (lines 3255 and 3257); ``ArgumentBooleanDataType``
  (line 3218), ``oneStringValue`` (lines 3230 and 3232).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``BooleanDataType`` (line 1995), "Contains a boolean
  value", and ``oneStringValue`` (line 2007), without annotation.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", pp. 3-8 and 3-9: "For Boolean,
  xsd:boolean is used"; 4.3.2.4.7.2, "oneStringValue Attribute", p. 4-98:
  it sets "the string associated with value '1'".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 22 in the manual
<tcs-xtce.html#reading-ambiguous-22>`__.
