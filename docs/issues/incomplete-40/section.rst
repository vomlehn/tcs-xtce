.. _incomplete 40:

Incomplete 40: A ``checkToLockGoodFrames`` of 0
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A fixed frame stream that misses a sync marker while it is in Lock goes
to Check, and from Check goes back to Lock "if the next sync marker is
where it's expected within a specified number of frames", or else to
Search. ``checkToLockGoodFrames`` gives that number, and its type is a
non-negative integer, so 0 is valid, but nothing says what Check does
when it needs no good marker to lock again: whether it goes back to
Lock at once, at the time of the miss that took the stream there, so
that the lock is never lost, or on to Search at once, as no marker it
needs can be found. Its default is 1, so the point arises only where 0
is written. Yamcs 5.14.2 reads no ``StreamSet``, so offers no reading
of it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  only names the kinds of stream.
* XTCE 1.3 schema: ``SyncStrategyType`` (line 3074), its annotation
  (line 3076), which describes the states, and its
  ``checkToLockGoodFrames`` (line 3082), a ``NonNegativeLongType``
  with a default of 1 and no annotation.
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``SyncStrategyType`` (line 2931, its
  annotation line 2933, ``checkToLockGoodFrames`` line 2939).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the
  kinds of stream.
* XTCE 1.1 schema: the same, ``SyncStrategyType`` (line 1839, its
  annotation line 1841, ``checkToLockGoodFrames`` line 1857, a
  ``nonNegativeInteger``).
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, gives no
  ``checkToLockGoodFrames``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `ambiguous 10`_, how Verify and Check count good markers.

tcs-xtce's reading: `incomplete 40 in the manual
<tcs-xtce.html#reading-incomplete-40>`__.
