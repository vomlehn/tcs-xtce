.. _undefined 178:

Undefined 178: A check of an abstract packet whose field it doesn't hold
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An abstract container may have an ``ErrorDetectCorrect`` check in its
``BinaryEncoding`` whose ``parameterRef`` names a parameter that only the
containers derived from it place, as a packet's trailing checksum is
often placed after each kind of packet's own entries. Read by the
schema, an abstract container is never a packet (`contradictory 61`_),
so its check is only ever made in a derived container's packet, where
its field is. Read by the Green Book's inheritance example, an abstract
container is a packet of its own entries too, and such a packet holds
no field for its check. Nothing says what it does then: whether such a
packet is an error, is read without the check, or is no packet at all.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType``'s ``abstract`` (lines 659
  and 661), "not instantiated"; ``BinaryEncoding`` (line 472), of
  ``ContainerBinaryDataEncodingType``, whose ``ErrorDetectCorrect`` (line
  3897) is "used with this container", with nothing on a check whose
  field the container doesn't hold.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``abstract`` (lines 622 and 624); a container's
  ``BinaryEncoding`` (line 435) has an ``ErrorDetectCorrect`` (line 3757)
  whose checks name no field (`undefined 104`_), so the issue doesn't
  arise.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: as in XTCE 1.2: ``abstract`` (line 351), and checks
  that name no field.
* 660.1-G-2: not addressed; 4.3.4.9.5.3, "Inheritance Example", pp. 4-153
  and 4-154, makes an abstract container a packet, and 4.3.2.2.5.3,
  "ErrorDetectCorrect Element", pp. 4-24 and 4-25, says where a check
  starts and what it covers.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 178 in the manual
<tcs-xtce.html#reading-undefined-178>`__.
