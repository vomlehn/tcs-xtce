.. _incomplete 39:

Incomplete 39: A container's rate whose ``minimumValue`` is above its ``maximumValue``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``DefaultRateInStream``, and each ``RateInStream`` of its
``RateInStreamSet``, gives the least and the most often the container is
expected to appear, as ``minimumValue`` and ``maximumValue``. The schema
doesn't require the minimum to be no larger than the maximum, and the
Element Description's own example gives ``minimumValue="1.5"`` with
``maximumValue="0.5"`` (`contradictory 48`_ lists it among its slips).
Nothing says what such a pair means: every rate would be both too low and
too high, so the bounds can't both be what was meant, and which of them
is wrong can't be told.

Locations:

* XTCE 1.3 specification: 6.1.2.3, "ContainerSet", p. 9, with nothing on
  a container's rates.
* XTCE 1.3 schema: ``ContainerType`` (line 459), its
  ``DefaultRateInStream`` (line 470) and ``RateInStreamSet`` (line 471);
  ``RateInStreamType`` (line 794), its ``minimumValue`` (line 803), "The
  minimum rate for the specified basis for which this container should
  appear in the stream", and ``maximumValue`` (line 808), "The maximum
  rate", with no constraint between them;
  ``RateInStreamWithStreamNameType`` (line 814), which extends it.
* XTCE 1.2 specification: the same, 6.1.2.3.
* XTCE 1.2 schema: the same, ``ContainerType`` (line 422,
  ``DefaultRateInStream`` line 433, ``RateInStreamSet`` line 434),
  ``RateInStreamType`` (line 757, ``minimumValue`` line 766,
  ``maximumValue`` line 771), ``RateInStreamWithStreamNameType`` (line
  777).
* XTCE 1.1 specification: the same, 7.1.2.3, "ContainerSet", p. 10.
* XTCE 1.1 schema: the same, ``ContainerType`` (line 285,
  ``DefaultRateInStream`` line 296, ``RateInStreamSet`` line 297),
  ``RateInStreamType`` (line 576, ``minimumValue`` line 588,
  ``maximumValue`` line 589).
* 660.1-G-2: 4.3.4.5, "DefaultRateInStream Element", p. 4-135: "an
  expected receive data rate for the container", whose example has
  ``minimumValue="1.5"`` and ``maximumValue="0.5"``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `contradictory 48`_, the Element Description's slips;
`undefined 138`_, what a ``perContainerUpdate`` rate counts against.

tcs-xtce's reading: `incomplete 39 in the manual
<tcs-xtce.html#reading-incomplete-39>`__.
