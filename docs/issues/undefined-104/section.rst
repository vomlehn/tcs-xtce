.. _undefined 104:

Undefined 104: An error check that names no field for its value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``ErrorDetectCorrect`` may hold a ``CRC``, ``Checksum``,
``XOR`` or ``Parity``, each saying how a check is computed and over which
of the container's bits. In XTCE 1.3 each names the parameter whose field
holds the check's value with ``parameterRef``, but that attribute is
optional, and the schema explains that it is so because some
implementations make or verify such fields without using their XTCE
definition. In XTCE 1.1 and 1.2 no check has a ``parameterRef`` at all.
Where none is given, nothing says where the check's value lies in the
packet, so it can be neither written when encoding nor compared when
decoding; nor does anything say whether a reader should then refuse the
container, leave the check to other software, or place the value
somewhere of its own choosing.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, mentions error detection only as part of a parameter's data
  encoding.
* XTCE 1.3 schema: a container's ``BinaryEncoding`` (line 472), of
  ``ContainerBinaryDataEncodingType`` (line 3892), has an optional
  ``ErrorDetectCorrect`` (line 3897) of ``ErrorDetectCorrectType`` (line
  4820), a choice of ``Checksum``, ``CRC``, ``XOR`` and ``Parity`` (lines
  4825, 4830, 4835 and 4840). The ``parameterRef`` of ``ChecksumType``
  (lines 2541 and 2543), ``CRCType`` (lines 3970 and 3972),
  ``ParityType`` (lines 4216 and 4218) and ``XORType`` (lines 5718 and
  5720) is optional, each annotation saying why: not every implementation
  uses the XTCE definition to verify or create such a field. Nothing says
  what a check without one means.
* XTCE 1.2 specification: not addressed, as in 1.3.
* XTCE 1.2 schema: a container's ``BinaryEncoding`` (line 435), of
  ``BinaryDataEncodingType`` (line 3695), has the ``ErrorDetectCorrect``
  of ``DataEncodingType`` (line 3757), whose ``ErrorDetectCorrectType``
  (line 4541) offers ``Checksum``, ``CRC`` and ``Parity`` (lines 4546 to
  4548), none with a ``parameterRef``, so no check names a field.
* XTCE 1.1 specification: not addressed; it too mentions error detection
  only as part of a parameter's data encoding.
* XTCE 1.1 schema: a container's ``BinaryEncoding`` (line 312), of
  ``BinaryDataEncodingType`` (line 2282), has the ``ErrorDetectCorrect``
  of ``DataEncodingType`` (line 2152), whose ``ErrorDetectCorrectType``
  (line 2496) has a ``Parity`` and a ``CRC`` (lines 2501 and 2525),
  neither naming a field.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, gives where a check starts and what it covers, and,
  for a parity, a bit position at the end of the item, with nothing on
  where a container's check value is held.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 104 in the manual
<tcs-xtce.html#reading-undefined-104>`__.
