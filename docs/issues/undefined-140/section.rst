.. _undefined 140:

Undefined 140: The order of several checks in one ``ErrorDetectCorrect``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``ErrorDetectCorrect`` may hold any number of checks.
Where one check's bits hold another's field, such as a CRC over the
whole packet and a checksum over its header, the order they are computed
in changes the values: computed in the order the document lists them,
each with the fields of those before it filled in; in the order of
their fields in the packet; or each over the data as it is sent. Nothing
says which, nor what is meant when two checks' bits hold each other's
fields.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ErrorDetectCorrectType`` (line 4820), a choice of
  ``Checksum``, ``CRC``, ``XOR`` and ``Parity`` with no bound on how many
  (lines 4820 to 4846), nothing said of order or overlap; a container's
  ``ErrorDetectCorrect`` (line 3897).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ErrorDetectCorrectType`` (line 4541), the same.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ErrorDetectCorrectType`` (line 2496), the same.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", pp. 4-24 and
  4-25, gives what one check covers, nothing on several.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 25`_, what one check covers.

tcs-xtce's reading: `undefined 140 in the manual
<tcs-xtce.html#reading-undefined-140>`__.
