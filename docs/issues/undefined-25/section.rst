.. _undefined 25:

Undefined 25: What an error check covers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The bits an error check covers may start at the beginning or the end of the
container, offset by ``bitsFromReference``, but nothing says where they
stop, nor whether the field that holds the check value is left out. The
Element Description says, only for a parameter's encoding, that a parity
runs from its start to the last bit of the item, leaving out the parity bit,
and that a CRC is "similar".

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet", p. 7,
  only lists "error detection (CRC or Parity checks)" among the encodings.
* XTCE 1.3 schema: the ``reference`` attribute of ``ChecksumType`` (lines
  2504 and 2506), ``CRCType`` (lines 3965 and 3967), ``ParityType`` (lines
  4211 and 4213) and ``XORType`` (lines 5713 and 5715): "The bits involved
  in the calculation may start at the beginning or the end of the
  container"; their ``bitsFromReference`` (lines 2499, 3960, 4206 and 5708)
  "skip some bits against the reference position". ``ErrorDetectCorrectType``
  (line 4820), which the manual names, has no such text.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ChecksumType`` (lines 2389-2390),
  ``CRCType`` (lines 3749-3750) and ``ParityType`` (lines 3966-3967) have
  ``bitsFromReference`` and ``reference`` without annotation; there is no
  ``XORType``.
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 65:
  ``ErrorDetectCorrectType`` "provides for simple, but common error checking
  and detection", its ``Parity`` "Bit position starts with 'zero'".
* XTCE 1.1 schema: not addressed; ``ErrorDetectCorrectType`` (line 2496)
  gives ``Parity`` and ``CRC`` a ``bitsFromReference`` and ``reference``
  (lines 2514-2515 and 2533-2534) without annotation.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25: "The
  parity calculates from the location (reference, bitsFromReference) to the
  last bit of the item, not including the parity bit itself"; for the CRC,
  "BitsFromReference and reference are similar to Parity"; the checksum's
  paragraph is unfinished ("The Checksum...").
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 25 in the manual
<tcs-xtce.html#reading-undefined-25>`__.

Differences between XTCE versions that bear on it: `1213-022
<xtce-version-differences.html#v1213-022>`__.
