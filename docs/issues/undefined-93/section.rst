.. _undefined 93:

Undefined 93: Who fills in an error check's field when encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An error check in a container's ``BinaryEncoding`` (a ``Checksum``,
``CRC``, ``Parity`` or ``XOR``) may name, with its ``parameterRef``, the
field that holds its value. The XTCE 1.3 schema makes that attribute
optional because not every implementation verifies the field in
telemetry, or creates it in a telecommand, from the XTCE definition. So
when a container is encoded, nothing says whether the encoder computes
the check and writes it into the field, or writes the value it is given,
as for any other field.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: the ``parameterRef`` of ``ChecksumType`` (line 2541),
  ``CRCType`` (line 3970), ``ParityType`` (line 4216) and ``XORType``
  (line 5718), each with the annotation (lines 2543, 3972, 4218 and 5720)
  "This attribute is optional because not all implementations verify
  (telemetry) or create (telecommand) error control fields using the
  XTCE definition."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; its ``ChecksumType`` (line 2378),
  ``CRCType`` (line 3730) and ``ParityType`` (line 3961) have no
  ``parameterRef``, and it has no ``XORType``, so no check names a field.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``ErrorDetectCorrectType`` (line 2496)
  has a ``Parity`` and a ``CRC``, neither with a ``parameterRef``.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, describes the checks and not their fields. Its
  example command of 9.3.2.2, "The Parameters", p. 9-6, has a ``CheckSum``
  parameter that "is calculated by the system and inserted into the
  EntryList", though no error check of its container names it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 93 in the manual
<tcs-xtce.html#reading-undefined-93>`__: the encoder computes the check
and writes it into the field, and refuses a value given for the field
that differs; decoding verifies the check.

Why no option: the schema settles it: the ``parameterRef`` annotations
of ``ChecksumType``, ``CRCType``, ``ParityType`` and ``XORType`` (lines
2543, 3972, 4218 and 5720) say the parameter holds the check computed
over the container. The Element Description's example command, its
checksum "calculated by the system and inserted" (9.3.2.2, p. 9-6),
agrees.
