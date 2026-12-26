.. _contradictory 43:

Contradictory 43: The stream example's sync pattern
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's stream example gives a ``SyncPattern`` of
``pattern="1ACFFC1D"``, the 32-bit CCSDS attached sync marker, with
``patternLengthInBits="8"``. The schema says to "truncate the pattern
from the left", which leaves the 8 bits ``1D``; the example surely means
the whole 32-bit marker, so either its length or the schema's rule is
not what was meant. The same example's ``frameLengthInBits="8196"`` is
not a whole number of octets (1024.5); 8192 was probably meant. The
schema doesn't require whole octets, so that is a likely slip rather
than an invalid value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SyncPatternType`` (line 3089): ``pattern`` (line
  3093), its annotation (line 3095): "CCSDS ASM for non-turbocoded frames
  = 1acffc1d"; ``patternLengthInBits`` (line 3105), its annotation (line
  3107): "truncate the pattern from the left".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SyncPatternType`` (line 2946), ``pattern``
  (lines 2950 and 2952), ``patternLengthInBits`` (lines 2962 and 2964).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 52, ``SyncPattern``:
  "CCSDS ASM for non-turbocoded frames = 1acffc1d" and "truncate the
  pattern from the left".
* XTCE 1.1 schema: the same, inside ``FixedFrameStreamType``'s
  ``SyncPattern`` (line 1700): ``pattern`` (lines 1705 and 1707),
  ``patternLengthInBits`` (lines 1717 and 1719).
* 660.1-G-2: 4.3.6, StreamSet, p. 4-156:
  ``<xtce:SyncPattern pattern="1ACFFC1D" patternLengthInBits="8"/>``;
  and ``<xtce:FixedFrameStream name="CCSDS" frameLengthInBits="8196"
  pcmType="NRZM">``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 43 in the manual
<tcs-xtce.html#reading-contradictory-43>`__.

For a pattern that holds more than its ``patternLengthInBits``,
``--resolve-open sync-pattern-length`` gives a choice of readings; a
reading that takes the whole pattern is not offered, as it contradicts
the schema.
