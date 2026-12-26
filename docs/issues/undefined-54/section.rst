.. _undefined 54:

Undefined 54: Which SpaceSystem an inherited significance puts at risk
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Significance`` without ``spaceSystemAtRisk`` puts "the current
SpaceSystem" at risk. Where a meta-command inherits the significance of
a base meta-command in another SpaceSystem, which is current is not
said: the SpaceSystem of the base, which defines the significance, or
that of the derived meta-command, whose issuance the risk comes from
("the one at risk by the issuance of this command").

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.5, p. 15, says only
  that significance is inherited.
* XTCE 1.3 schema: ``SignificanceType``'s ``spaceSystemAtRisk`` (lines
  2120 and 2122): "If none is supplied, then the current SpaceSystem is
  assumed to be the one at risk by the issuance of this command".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2056 and 2058.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1402 and 1404.
* 660.1-G-2: 4.4.5.3.3.2, "spaceSystemAtRisk Attribute", p. 4-172: "the
  SpaceSystem within the document that will be affected by this
  command", with no default.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 54 in the manual
<tcs-xtce.html#reading-undefined-54>`__.
