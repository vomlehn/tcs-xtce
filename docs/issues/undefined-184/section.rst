.. _undefined 184:

Undefined 184: Whether inverting a stream inverts its starting level
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An NRZ-M or NRZ-S stream decodes each bit from a change of level, or
none, since the level before it, so its first bit is decoded against a
level from before the stream starts: a starting level, which XTCE doesn't
give (`undefined 29`_). Where the stream's levels are inverted, by its
``inverted`` or its ``AutoInvert``, nothing says whether that starting
level is a level of the line as it comes, which the inversion inverts
with the others, or the level the decoding starts from once the levels
are inverted, which the inversion leaves as it is. The two give the
stream's first bit differently: inverting every level, the starting level
among them, changes no change of level, so no bit; inverting every level
but the starting level changes the first bit and no other.

The point arises only where an inversion inverts the levels before they
are decoded, which is itself open (`undefined 29`_); where it complements
the decoded bits instead, the starting level is the line's and nothing
inverts it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  only names the kinds of stream.
* XTCE 1.3 schema: ``PCMStreamType`` (line 3032), its ``pcmType`` (line
  3039) and ``inverted`` (line 3040), neither with an annotation;
  ``PCMType`` (line 3044), its ``NRZM`` (line 3047) and ``NRZS`` (line
  3048), with no annotation; ``AutoInvertType`` (line 2932), whose
  annotation (line 2934) says only that "the incoming data" is inverted;
  a ``SyncStrategy``'s ``AutoInvert`` (line 3079).
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``PCMStreamType`` (line 2889; ``pcmType``,
  line 2896; ``inverted``, line 2897), ``PCMType`` (line 2901; ``NRZM``,
  line 2904; ``NRZS``, line 2905), ``AutoInvertType`` (line 2789, its
  annotation line 2791) and ``AutoInvert`` (line 2936).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the
  kinds of stream.
* XTCE 1.1 schema: the same, ``PCMStreamType`` (line 1796), its
  ``pcmType`` (line 1803; ``NRZM``, line 1807; ``NRZS``, line 1808) and
  ``inverted`` (line 1815), and ``AutoInvert`` (line 1844), with the same
  annotation.
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, has an example
  with ``pcmType="NRZM"``, with no starting level and no inversion.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 29`_, what a stream's settings mean, whose
``--resolve-open invert-target`` decides whether an inversion inverts
the levels.

tcs-xtce's reading: `undefined 184 in the manual
<tcs-xtce.html#reading-undefined-184>`__.
