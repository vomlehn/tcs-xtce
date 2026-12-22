.. _undefined 142:

Undefined 142: A last partial octet of a checksum's bits
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The named checksums take the bits they cover in octets, or in 16-bit
words made of octets. A container's bits need not be a whole number of
octets: 12 bits under ``adler32``, say. Nothing says what is done with
the last, partial octet: whether it is filled out with zero bits, left
out, or an error.

What defines what: RFC 1071 (the Internet checksum) and RFC 1146
(Fletcher's checksum, Appendix II) pad an odd number of octets with a
zero octet to make their last 16-bit word, so a partial word of whole
octets is defined for the readings that follow them, and tcs-xtce pads
it. Every definition tcs-xtce knows of (RFC 1071, RFC 1146, RFC 1950's
Adler-32, Jacksum's sums, the ``sum`` commands) takes whole octets; none
says what is done with a partial one, so tcs-xtce offers no reading and
refuses it: when compiling where the bits covered are known, and in the
runtimes, as ``BadSize``, where they depend on the data.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChecksumType`` (line 2488), which names the
  algorithms (lines 2515 to 2527) without defining them, so without
  their words either.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ChecksumType`` (line 2378), the same.
* XTCE 1.1 specification and schema: no ``Checksum``.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25,
  unfinished for the checksum.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 142 in the manual
<tcs-xtce.html#reading-undefined-142>`__.
