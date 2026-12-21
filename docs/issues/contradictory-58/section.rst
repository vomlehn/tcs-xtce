.. _contradictory 58:

Contradictory 58: Where an array's dimensions are sized
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says "For ArrayInstanceReferences, the size of
the dimension of an array parameter is set in the container. The array
parameter should be used in several containers, with each container
having the correct size for the dimensions", and 5.9 that in XTCE 1.2
"the size of each dimension is defined at the 'point of use'", where it
means XTCE 1.1 (a slip, listed in `contradictory 48`_). In XTCE
1.2 and 1.3 the sizes are in the type, whose ``DimensionList`` is
required, and an entry's ``DimensionList`` is "Only used for subsetting
an array. The array's maximum dimension sizes are set in the type",
with dimensions that "must be less than the ones in the type". The
Element Description describes XTCE 1.1, and its own 2.3.2 says XTCE 1.2
changed this.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayParameterType`` (line 883), its annotation
  (line 885) and required ``DimensionList`` (line 890);
  ``ArrayParameterRefEntryType`` (line 404), its annotations (lines 406
  and 412), its ``DimensionList`` (line 414) and annotation (line 416).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ArrayParameterType`` (lines 846 and 853),
  ``ArrayParameterRefEntryType`` (lines 367, 369, 375, 377 and 379).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``ArrayParameterType`` (line 873)
  has only ``numberOfDimensions``, and ``ArrayParameterRefEntryType``
  (line 537) the ``DimensionList`` (line 544).
* 660.1-G-2: 3.3.3.2, "ParameterInstanceReference Syntax Rules", p. 3-3,
  as quoted; 5.9, "Array Parameters", p. 5-29, as quoted; against 2.3.2,
  "Changes from XTCE 1.1 to XTCE 1.2", p. 2-2: "Now the array dimensions
  and their sizes are specified directly in the ArrayParameterType."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 58 in the manual
<tcs-xtce.html#reading-contradictory-58>`__.

Why no option: the XTCE 1.3 schema requires the type's ``DimensionList``
(line 890) and lets an entry's only take a subset of it (lines 414 and 416), and
the Element Description's own 2.3.2 (p. 2-2) lists the change; its description
is XTCE 1.1's, which matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-239
<xtce-version-differences.html#v1112-239>`__, `1112-240
<xtce-version-differences.html#v1112-240>`__, `1112-241
<xtce-version-differences.html#v1112-241>`__, `1112-395
<xtce-version-differences.html#v1112-395>`__, `1112-399
<xtce-version-differences.html#v1112-399>`__, `1112-401
<xtce-version-differences.html#v1112-401>`__, `1112-487
<xtce-version-differences.html#v1112-487>`__, `1112-613
<xtce-version-differences.html#v1112-613>`__.
