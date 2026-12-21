.. _ambiguous 10:

Ambiguous 10: The Check state
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The sync strategy's state machine: "Should a sync marker be missed in the
'Lock' state, the state machine will transition into the 'Check' state,
if the next sync marker is where it's expected within a specified number
of frames, then the state machine will transition back to the 'Lock'
state". That reads as one good marker within ``checkToLockGoodFrames``
frames; the attribute's name reads as that many good frames. Nor is it
said whether the marker found in Search counts towards
``verifyToLockGoodFrames``, or what a miss in Verify does.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SyncStrategyType`` (line 3074), its annotation (line
  3076): "Then it goes into the 'Verify' state until a specified number of
  successive good sync markers are found" and "if the next sync marker is
  where it's expected within a specified number of frames";
  ``verifyToLockGoodFrames`` (line 3081) and ``checkToLockGoodFrames``
  (line 3082), unannotated.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SyncStrategyType`` (lines 2931 and 2933),
  ``verifyToLockGoodFrames`` (line 2938), ``checkToLockGoodFrames`` (line
  2939).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 54 and
  55, reprints the 1.1 schema's annotation and attributes.
* XTCE 1.1 schema: the same, ``SyncStrategyType`` (lines 1839 and 1841),
  ``verifyToLockGoodFrames`` (line 1856), ``checkToLockGoodFrames`` (line
  1857).
* 660.1-G-2: not addressed; 4.3.6, "STREAMSET", p. 4-156, has only an
  example ``SyncStrategy``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 10 in the manual
<tcs-xtce.html#reading-ambiguous-10>`__.
