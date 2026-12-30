.. _undefined 29:

Undefined 29: What a stream's settings mean
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``inverted`` has no annotation, and ``AutoInvertType``'s says only that
"the incoming data" is inverted, so whether the line levels or the decoded
bits are inverted is open, for each of them (they differ for NRZ-M, NRZ-S,
Bi-phase-M and Bi-phase-S, whose bits inverting the levels leaves as they
were, but for NRZ-M's and NRZ-S's first), as is the starting level of an
NRZ-M or NRZ-S stream; whether that level is taken before or after the
levels are inverted is `undefined 184`_. A variable stream's flag is a series of ones or zeros made
illegal elsewhere by bit insertion, with no pattern given, nor which bits
are inserted, nor what a flag of one bit, which ``flagSizeInBits`` allows,
would be. A sync mask is truncated from the left, without saying whether a
1 in it compares a bit. Nor is it said whether a bi-phase stream's
``frameLengthInBits`` counts bits or half bits.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10, only
  names the kinds of stream.
* XTCE 1.3 schema: ``PCMStreamType`` (line 3032), its ``inverted`` (line
  3040), with no annotation; ``AutoInvertType`` (line 2934): "invert the
  incoming data"; ``VariableFrameStreamType`` (lines 3111 and
  3113): "a series of one's or zero's (usually one's)" ... "made to be
  illegal in the PCM stream by zero or one bit insertion"; ``FlagType``'s
  ``flagSizeInBits`` (line 2971), with no annotation, a
  ``PositiveLongType`` that allows 1; ``SyncPatternType``'s
  ``maskLengthInBits`` (lines 3100 and 3102): "truncate the mask from the
  left"; ``FixedFrameStreamType``'s ``frameLengthInBits`` (line 3012), with
  no annotation.
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``PCMStreamType`` (line 2889; ``inverted``,
  line 2897), ``AutoInvertType`` (line 2791), ``VariableFrameStreamType`` (lines 2968 and 2970),
  ``FlagType``'s ``flagSizeInBits`` (line 2828), ``SyncPatternType``'s
  ``maskLengthInBits`` (lines 2957 and 2959) and ``frameLengthInBits``
  (line 2869).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the kinds
  of stream; Annex A.2, "Schema Text", p. 52 ("truncate the mask from the
  left"), p. 53 ("zero or one bit insertion") and p. 54 (``inverted``).
* XTCE 1.1 schema: the same, ``PCMStreamType`` (line 1796; ``inverted``,
  line 1815), ``VariableFrameStreamType`` (lines 1739 and 1741), its
  ``Flag``'s ``flagSizeInBits`` (line 1756), the ``SyncPattern``'s
  ``maskLengthInBits`` (lines 1712 and 1714) and ``frameLengthInBits``
  (line 1735).
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, has an example
  with ``pcmType="NRZM"`` and no starting level.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 186`_, an ``AutoInvert`` in a variable stream, and
`undefined 187`_, a ``CustomStream``'s ``pcmType`` and ``inverted``.

tcs-xtce's reading: `undefined 29 in the manual
<tcs-xtce.html#reading-undefined-29>`__.
