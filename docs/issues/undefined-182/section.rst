.. _undefined 182:

Undefined 182: An XTCE 1.2 RepeatEntry that gives no Offset
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An XTCE 1.2 ``RepeatEntry`` may leave out its ``Offset``, the distance
between its copies, and XTCE 1.2 gives the ``Offset`` no default and
no annotation, so nothing says where the copies after the first lie.
XTCE 1.3's schema gives a default of 0, the copies contiguous; that
settles the point for XTCE 1.3 documents only, as a later version's
default doesn't say what an earlier version's document meant. The
Element Description's default of one is that of XTCE 1.1's
``offsetSizeInBits`` (`contradictory 16`_), an attribute XTCE 1.2 doesn't
have.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RepeatType`` (line 5549), its ``Offset`` (line 5559),
  whose annotation gives the default of 0, contiguous;
  ``ArgumentRepeatType`` (line 5566), called identical to it, its
  ``Offset`` (line 5576) without an annotation.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``RepeatType`` (line 5194), its ``Offset`` (line 5204),
  optional, with no default or annotation; ``ArgumentRepeatType`` (line
  5207), its ``Offset`` (line 5217) the same; the ``RepeatEntry`` of a
  telemetry entry and of a command entry (lines 645 and 682).
* 660.1-G-2: 4.3.4.8.10.3.1, "General" (of "RepeatEntry"), p. 4-148, gives
  an ``offsetSizeInBits`` that defaults to one, which XTCE 1.2 doesn't
  have.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 182 in the manual
<tcs-xtce.html#reading-undefined-182>`__.

Differences between XTCE versions that bear on it: `1213-082
<xtce-version-differences.html#v1213-082>`__.
