.. _contradictory 65:

Contradictory 65: A transmission constraint's ``timeOut``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says of a transmission constraint's ``timeOut`` "Pause during
timeOut, fail when the timeout passes": wait for the constraint to
clear, then fail the command. The Element Description says it "specifies
the relative time the constraint is valid", after which the constraint
lapses. When the time runs out one fails the command and the other lets
it be sent.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``timeOut`` (line 2378), its annotation (line 2380).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2304 and 2306.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1024 and 1026.
* 660.1-G-2: 4.4.5.3.2, "TransmissionConstraintList Element", p. 4-171,
  as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 65 in the manual
<tcs-xtce.html#reading-contradictory-65>`__.

Why no option: tcs-xtce reports a transmission constraint's ``timeOut`` as
written and never acts on it, so none of its output depends on the reading; a
program that acts on it meets the point itself.
