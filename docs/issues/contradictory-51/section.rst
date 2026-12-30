.. _contradictory 51:

Contradictory 51: Which types may have a ``baseType``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says "The String, Enumerated, Binary, Integer,
Float, and Boolean ParameterTypes have a @baseType", and that types "may
only inherit from other ParameterTypes that have a baseType attribute",
which leaves out the time types. The XTCE 1.2 and 1.3 schemas give the
absolute and relative time types a ``baseType`` too: "Extend another
absolute or relative time type." Under the Element Description a time
type can't be derived; under the schema it can.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseTimeDataType`` (line 3317), its ``baseType``
  (line 3335) and annotation (line 3337); ``ArgumentBaseTimeDataType``
  (lines 3291 and 3309).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``BaseTimeDataType`` (line 3164), its ``baseType``
  (lines 3182 and 3184); ``ArgumentBaseTimeDataType`` (lines 3138 and
  3156).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``BaseTimeDataType`` (line 1949) has
  no ``baseType``, as the Element Description's list has it.
* 660.1-G-2: 4.3.2.2.3.1, "General" (of the ``baseType`` attribute),
  p. 4-17, as quoted, and its rules a) and b).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 51 in the manual
<tcs-xtce.html#reading-contradictory-51>`__.

Why no option: the XTCE 1.2 and 1.3 schemas give the time types a ``baseType``
on purpose, with an annotation saying what it is for (XTCE 1.3 schema,
``BaseTimeDataType``, line 3337), so tcs-xtce accepts one in an XTCE 1.3
document; XTCE 1.1's rule matters only for XTCE 1.1 documents, which
tcs-xtce doesn't read.
