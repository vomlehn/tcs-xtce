.. _undefined 141:

Undefined 141: How a check digit's decimal digits are held
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Checksum`` may be named ``luhn``, ``verhoeff`` or ``damm``. Each of
these computes one decimal check digit from a string of decimal digits,
but a container's bits aren't decimal digits, and nothing says how the
digits are found in them: one in every 4 bits, as packed BCD holds
them; one ASCII character in every octet, as text holds them; or the
covered bits as one unsigned integer written out in decimal. Nor does
anything say how the check digit is held: as 4 bits, or as an ASCII
character. ``hashSizeInBits`` says nothing here, as the result is always
one digit.

What defines what: the published descriptions of the three algorithms
(Luhn's, H. P. Luhn, US patent 2,950,048, 1960; Verhoeff's, J. Verhoeff,
*Error Detecting Decimal Codes*, 1969; Damm's, H. M. Damm, doctoral
thesis, Philipps-Universität Marburg, 2004) work on decimal digits, and
the implementations tcs-xtce knows of take them as text, a string of
digit characters. No published standard or reference implementation
that tcs-xtce knows of says how digits are held in binary data, so
tcs-xtce offers no reading and refuses the three names.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChecksumType`` (line 2488), whose ``name`` (line
  2509) lists ``luhn``, ``verhoeff`` and ``damm`` (lines 2525 to 2527)
  among "named common checksum algorithms" without defining any.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same names in ``ChecksumType`` (line 2378), none
  defined.
* XTCE 1.1 specification and schema: no ``Checksum``.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25, whose
  paragraph on the checksum is unfinished ("The Checksum...").
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 141 in the manual
<tcs-xtce.html#reading-undefined-141>`__.
