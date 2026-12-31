.. _undefined 188:

Undefined 188: Which frames a fixed frame stream gives
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A fixed frame stream finds its frames by a state machine, which the
schema describes: Search until the first sync marker is found, Verify
until enough good markers follow it, then Lock, "in the 'Lock' state
frames are considered good", and Check after a marker missed in Lock.
That is all it says of which frames the stream gives, to its
``ContainerRef``'s container or to the stream a ``StreamRef`` feeds:
not whether it gives only the frames whose markers are found in Lock,
those and the frame whose marker takes the stream into Lock from Verify
or Check, or every frame whose marker is found, those found outside
Lock marked as not good. The frames found before the stream locks
differ under each, and so, where the stream feeds another, does where
that one finds its own markers. Yamcs 5.14.2 reads no ``StreamSet``,
so offers no reading of it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  only names the kinds of stream.
* XTCE 1.3 schema: ``SyncStrategyType`` (line 3074), its annotation
  (line 3076), which describes the states and calls the frames in Lock
  good; ``FrameStreamType`` (line 2974), whose ``ContainerRef`` (line
  2982) is each frame's container and whose ``StreamRef`` (line 2989)
  names the stream its frames feed.
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``SyncStrategyType`` (line 2931, its
  annotation line 2933).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the
  kinds of stream.
* XTCE 1.1 schema: the same, ``SyncStrategyType`` (line 1839, its
  annotation line 1841).
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, gives no
  frames.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `ambiguous 10`_, how Verify and Check count good markers, and
`incomplete 40`_, a Check that needs no good marker.

tcs-xtce's reading: `undefined 188 in the manual
<tcs-xtce.html#reading-undefined-188>`__.
