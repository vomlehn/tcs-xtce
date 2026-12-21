.. _ambiguous 15:

Ambiguous 15: Algorithms of one name defined in place
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm may be defined where it is used: a ``CustomAlgorithm`` in a
criterion, a ``CustomAlarm``'s ``InputAlgorithm``, a transform's or a
checksum's algorithm. The schema keeps the names of an ``AlgorithmSet``'s
algorithms unique in a SpaceSystem, but not those of algorithms defined in
place, so two of them, in one SpaceSystem, may have one name. Whether they
are then one algorithm, whose code is supplied once, or two that happen to
share a name, nothing says; nor whether one defined in place may share a
name with one of the ``AlgorithmSet``'s. The schema's note on algorithms
says that "the name of the algorithm may be a java class, a function in a
shared library, an external program or some other reference to an outside
algorithm": where the name is that reference, algorithms of one name are
one algorithm, the same code; but the note doesn't say that a name always
is one.

Locations:

* XTCE 1.3 specification: 6.1.2.6, "AlgorithmSet", p. 11: "An
  AlgorithmSet is an unordered collection of Algorithms"; nothing on
  algorithms defined in place, or on their names.
* XTCE 1.3 schema: ``algorithmNameKey`` (line 60), whose selector (line
  64) is ``AlgorithmSet/*`` alone; ``CustomAlgorithm`` in criteria (lines
  1913, 5270) and in an argument's criteria (line 1659), and
  ``CustomAlarmType``'s ``InputAlgorithm`` (line 4727), outside it; the
  annotation on algorithms (line 2471), "the name of the algorithm may be
  ... some other reference to an outside algorithm".
* XTCE 1.2 specification: 6.1.2.6, "AlgorithmSet", p. 11: the same.
* XTCE 1.2 schema: the same key (line 60), selector (line 64), and
  annotation (line 2361).
* XTCE 1.1 specification: 7.1.2.6, "AlgorithmSet", p. 12: the same; the
  schema's annotation on algorithms, which the specification reproduces,
  p. 47.
* XTCE 1.1 schema: the same key (line 61), selector (line 65), and
  annotation (line 1444).
* 660.1-G-2: 3.3.2, "Shared NameReference Namespaces", p. 3-2: the
  namespaces the schema's keys share, among which algorithms aren't;
  Annex B, "Keys", p. B-1: ``algorithmNameKey``, selecting
  ``AlgorithmSet/*`` alone. Nothing on algorithms defined in place.
* 660.0-B-2: 6.1.2.6, "AlgorithmSet", p. 21: XTCE 1.2's text.

tcs-xtce's reading: `ambiguous 15 in the manual
<tcs-xtce.html#reading-ambiguous-15>`__.
