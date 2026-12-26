.. _ambiguous 114:

Ambiguous 114: What ``badFramesToAutoInvert`` counts
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A fixed frame stream's ``AutoInvert`` inverts the incoming bits when the
sync pattern isn't found. Its annotation speaks of searching "for some
number of bits", while its attribute ``badFramesToAutoInvert`` counts
frames: frames' worth of bits searched without finding the pattern, or
frames found bad, such as failed attempts to verify a pattern found,
which invert the stream after different stretches of data. Nor does
anything say whether losing the lock later undoes the inversion.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AutoInvertType`` (line 2932), its annotation (line
  2934) and ``badFramesToAutoInvert`` (line 2939), default 1024; a
  ``SyncStrategy``'s ``AutoInvert`` (line 3079).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``AutoInvertType`` (line 2789) and
  ``badFramesToAutoInvert`` (line 2796), the same.
* XTCE 1.1 specification: not addressed outside the reprinted schema.
* XTCE 1.1 schema: ``AutoInvert`` (line 1844), the same annotation, and
  ``badFramesToAutoInvert`` (line 1852).
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `ambiguous 10`_, the Check state, and `undefined 29`_, a
stream's other settings.

tcs-xtce's reading: `ambiguous 114 in the manual
<tcs-xtce.html#reading-ambiguous-114>`__.
