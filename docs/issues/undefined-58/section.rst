.. _undefined 58:

Undefined 58: Which SpaceSystem an inherited Interlock holds back
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``Interlock`` without ``scopeToSpaceSystem`` applies to "the
SpaceSystem that contains this MetaCommand". Where a meta-command
inherits the Interlock of a base meta-command in another SpaceSystem,
"this MetaCommand" may be the base, which gives the Interlock, or the
derived one, whose sending sets it. See also `undefined 54`_, the same
question for a significance.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.7, p. 15: "Interlocks
  are scoped to a SpaceSystem basis."
* XTCE 1.3 schema: ``InterlockType``'s ``scopeToSpaceSystem`` (lines 2232
  and 2234): "By default, it only applies to the SpaceSystem that
  contains this MetaCommand."
* XTCE 1.2 specification: not addressed; 6.1.3.2.7, p. 15.
* XTCE 1.2 schema: the same, lines 2168 and 2170.
* XTCE 1.1 specification: not addressed; 7.1.3.2.6, p. 17.
* XTCE 1.1 schema: the same, lines 1069 and 1071.
* 660.1-G-2: 4.4.5.3.5.2, "scopeToSpaceSystem Attribute", p. 4-173: "If
  none is specified, this SpaceSystem is assumed."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 58 in the manual
<tcs-xtce.html#reading-undefined-58>`__.

Differences between XTCE versions that bear on it: `1112-517
<xtce-version-differences.html#v1112-517>`__.
