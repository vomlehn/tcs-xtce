.. _ambiguous 16:

Ambiguous 16: Which SpaceSystems an algorithm's name spans
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where algorithms of one name are one algorithm, the same code (see
`ambiguous 15`_), two SpaceSystems may each define an algorithm of that
name in place. If the name is the reference to the code outside the
document, as the schema's note on algorithms allows, the two are one
algorithm wherever they are: the name spans the mission. If the name is
a name within its SpaceSystem, as every other name in a document is, and
as the schema's key on the ``AlgorithmSet``'s names is, they are two
algorithms. Nothing says which.

Locations:

* XTCE 1.3 specification: 6.1.2.6, "AlgorithmSet", p. 11: nothing on
  algorithms defined in place, or on their names.
* XTCE 1.3 schema: ``algorithmNameKey`` (line 60), which keeps the
  ``AlgorithmSet``'s names unique within one SpaceSystem only; the
  annotation on algorithms (line 2471), "the name of the algorithm may be
  ... some other reference to an outside algorithm".
* XTCE 1.2 specification: as XTCE 1.3, p. 11.
* XTCE 1.2 schema: the same key (line 60) and annotation (line 2361).
* XTCE 1.1 specification: 7.1.2.6, "AlgorithmSet", p. 12; the schema's
  annotation, which the specification reproduces, p. 47.
* XTCE 1.1 schema: the same key (line 61) and annotation (line 1444).
* 660.1-G-2: 3.3.2, "Shared NameReference Namespaces", p. 3-2: names are
  unique within their SpaceSystem; Annex B, "Keys", p. B-1:
  ``algorithmNameKey``. Nothing on a name that refers outside the
  document.
* 660.0-B-2: 6.1.2.6, "AlgorithmSet", p. 21: XTCE 1.2's text.

tcs-xtce's reading: `ambiguous 16 in the manual
<tcs-xtce.html#reading-ambiguous-16>`__.
