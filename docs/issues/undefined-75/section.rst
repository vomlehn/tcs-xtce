.. _undefined 75:

Undefined 75: A checksum field that isn't a plain unsigned integer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A check's ``parameterRef`` names "the parameter that contains the value"
of the check, and nothing limits that parameter's type, but nothing says
how a check is held in one that isn't an unsigned binary integer: one
whose type calibrates it, is signed or BCD, is an enumeration or a float,
or whose bits are sent least significant first. The check may be its raw
bits, its calibrated value, or neither.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: the ``parameterRef`` of ``ChecksumType`` (lines 2541
  and 2543): "Reference to the parameter that contains the value of this
  computed checksum or hash based on this container", and the same of
  ``CRCType`` (lines 3970 and 3972), ``ParityType`` (lines 4216 and 4218)
  and ``XORType`` (lines 5718 and 5720), with nothing on the parameter's
  type.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ChecksumType`` (line 2378),
  ``CRCType`` (line 3730) and ``ParityType`` (line 3961) have no
  ``parameterRef``, so name no parameter.
* XTCE 1.1 specification and schema: not addressed; the ``Parity`` and
  ``CRC`` of ``ErrorDetectCorrectType`` (schema lines 2501 and 2525) name
  no parameter.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, gives where a check lies and what it covers, not the
  type of what holds it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 75 in the manual
<tcs-xtce.html#reading-undefined-75>`__.
