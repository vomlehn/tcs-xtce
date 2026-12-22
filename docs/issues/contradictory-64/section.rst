.. _contradictory 64:

Contradictory 64: Which way a transmission constraint works
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification and the schema say a transmission constraint "may
block the transmission of the command if the constraint condition is
true". The Element Description says it "checks that a command may be
sent", and its example, a ``Comparison`` of ``MissionPhase`` with
``OperatingOrbit``, comes with "the command cannot be sent until
operating orbit is achieved": a true condition allows sending. Under the
specification the example blocks the command once operating orbit is
reached.

Locations:

* XTCE 1.3 specification: 6.1.3.2.4, "TransmissionConstraintList",
  p. 15, as quoted.
* XTCE 1.3 schema: ``TransmissionConstraintType`` (line 2365), its
  annotation (line 2367), the same words.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.4, p. 15.
* XTCE 1.2 schema: the same, lines 2298 and 2300.
* XTCE 1.1 specification: 7.1.3.2.4, p. 16, the same.
* XTCE 1.1 schema: ``TransmissionConstraint`` (line 1017), its
  annotation (line 1019).
* 660.1-G-2: 4.4.5.3.2, "TransmissionConstraintList Element", p. 4-171,
  as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `contradictory 64 in the manual
<tcs-xtce.html#reading-contradictory-64>`__.

Planned, and not yet implemented, is ``--resolve-open
constraint-sense``, with the resolutions ``reject`` (a meta-command
that has a ``TransmissionConstraint`` is refused), ``block-when-true``
(the command is held while the condition is true, as the specification
and the schema say) and ``send-when-true`` (it is held until the
condition is true, as the Element Description says, and as Yamcs does).
tcs-xtce never acts on a constraint; the name would let it report which
reading an application should apply. See `Not implemented in the manual
<tcs-xtce.html#not-implemented>`__.

Differences between XTCE versions that bear on it: `1112-535
<xtce-version-differences.html#v1112-535>`__.
