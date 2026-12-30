.. _undefined 186:

Undefined 186: An ``AutoInvert`` in a ``VariableFrameStream``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Every ``SyncStrategyType`` may hold an ``AutoInvert``, and a
``VariableFrameStream``'s ``SyncStrategy``, a
``VariableFrameSyncStrategyType``, inherits it. ``AutoInvertType``'s
annotation says what it does only in terms of a fixed frame stream:
after searching "for the frame sync marker for some number of bits",
the incoming data may be inverted, "and then look for frame sync", and
its ``badFramesToAutoInvert`` counts frames. A variable stream has no
sync marker, only flags; no frame length to turn a count of frames into
a number of bits; and, though it inherits ``verifyToLockGoodFrames`` and
``checkToLockGoodFrames``, no Verify or Check state whose failures could
be counted, as its frames are found between flags as they come. So what
an ``AutoInvert`` in one does, when it inverts the stream and what it
counts to decide, is undefined. What a fixed stream's count is, is
itself open (`ambiguous 114`_).
Yamcs 5.14.2 reads no ``StreamSet``, so offers no reading of it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  only names the kinds of stream.
* XTCE 1.3 schema: ``AutoInvertType`` (line 2932), its annotation (line
  2934): "After searching for the frame sync marker for some number of
  bits, it may be desirable to invert the incoming data, and then look
  for frame sync", and its ``badFramesToAutoInvert`` (line 2939), with no
  annotation; ``SyncStrategyType`` (line 3074), whose ``AutoInvert``
  (line 3079) every strategy has, and whose annotation (line 3076)
  describes a state machine of Search, Verify, Lock and Check by sync
  markers; ``VariableFrameSyncStrategyType`` (line 3123), which extends
  it with a ``Flag`` and nothing about ``AutoInvert``.
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``AutoInvertType`` (line 2789, its
  annotation line 2791, ``badFramesToAutoInvert`` line 2796),
  ``SyncStrategyType`` (line 2931, its annotation line 2933,
  ``AutoInvert`` line 2936) and ``VariableFrameSyncStrategyType`` (line
  2980).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the
  kinds of stream.
* XTCE 1.1 schema: the same, ``SyncStrategyType`` (line 1839), its
  ``AutoInvert`` (line 1844, with the same annotation, and
  ``badFramesToAutoInvert``, line 1852), which a
  ``VariableFrameStreamType``'s ``SyncStrategy`` (line 1746) extends.
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, has an
  example of a ``FixedFrameStream`` only, with no ``AutoInvert``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 29`_, what a stream's settings mean, whose
``--resolve-open invert-target`` decides what a fixed stream's
``AutoInvert`` inverts; `ambiguous 114`_, what a fixed stream's
``badFramesToAutoInvert`` counts.

tcs-xtce's reading: `undefined 186 in the manual
<tcs-xtce.html#reading-undefined-186>`__.
