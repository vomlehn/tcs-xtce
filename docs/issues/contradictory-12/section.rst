.. _contradictory 12:

Contradictory 12: Whether a time type needs an encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema's annotation says a time type must have a data encoding even
when not telemetered, but its ``Encoding`` element is optional, and the
Element Description's example ``MissionTimeType`` has none. The Element
Description also says only integer and binary encodings are defined for
times, where the schema allows binary, float, integer and string.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseTimeDataType`` (line 3317), its annotation (line
  3319): "A data encoding must be set" and "if the time data type is not
  telemetered, it still must have a data encoding set"; its ``Encoding``
  element (line 3324) has ``minOccurs="0"``; ``EncodingType`` (line 3998)
  allows ``BinaryDataEncoding``, ``FloatDataEncoding``,
  ``IntegerDataEncoding`` and ``StringDataEncoding``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BaseTimeDataType`` (lines 3164 and 3166),
  ``Encoding`` (line 3171) and ``EncodingType`` (line 3762).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``BaseTimeDataType`` (line 1949)
  has no such annotation, and its ``Encoding`` (line 1957), in a
  ``sequence minOccurs="0"``, allows the same four encodings.
* 660.1-G-2: 4.3.2.4.8.4, "DataEncoding Elements" (of
  ``RelativeTimeParameterType``), p. 4-102: "IntegerDataEncoding is used.
  BinaryDataEncoding may be necessary for some cases. The other encodings
  are not defined."; 9.2.1.3, "The ParameterTypes", p. 9-3, and Annex A, p.
  A-1: ``AbsoluteTimeParameterType name="MissionTimeType"`` with a
  ``ReferenceTime`` and no ``Encoding``. Also 4.3.2.2.5.9, p. 4-37: "All the
  DataEncodings are optional".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 12 in the manual
<tcs-xtce.html#reading-contradictory-12>`__.

Why such a type is valid: the annotation is documentation, the element is
optional and no appinfo rule requires it, and only the schema and its
appinfo rules make a document invalid (XTCE 1.3, 6.3, p. 16).
