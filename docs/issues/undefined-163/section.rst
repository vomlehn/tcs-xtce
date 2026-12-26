.. _undefined 163:

Undefined 163: An algorithm constant with no name in XTCE 1.2
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm's input set may hold a ``Constant`` with a ``value`` and a
``constantName``, which the annotation calls the name of a variable in
the algorithm. In XTCE 1.2 the ``constantName`` is optional, as it was
in XTCE 1.1, and nothing says how a constant without one reaches the
algorithm. XTCE 1.3 requires it.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ConstantType`` (line 2547), its ``constantName``
  (line 2551), ``use="required"``; used by ``ArgumentInputSetType``
  (lines 1525 and 1540) and ``InputSetType`` (lines 2647 and 2654).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ConstantType`` (line 2420), its annotation (line
  2422): "constantName is a variable name in the algorithm to be
  executed"; ``constantName`` (line 2424), optional; used by
  ``InputSetType`` (lines 2512 and 2515).
* XTCE 1.1 specification: not addressed in its text; Annex A.2, "Schema
  Text", p. 48, reprints the element.
* XTCE 1.1 schema: ``InputAlgorithmType`` (line 1484), its ``Constant``
  (line 1506) with the same annotation, and an optional
  ``constantName`` (line 1511).
* 660.1-G-2: not addressed; 3.4.3.5, "CustomAlgorithm Element",
  p. 3-14, says only that the algorithm has a list of parameters and
  constants.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 163 in the manual
<tcs-xtce.html#reading-undefined-163>`__.

Differences between XTCE versions that bear on it: `1213-006
<xtce-version-differences.html#v1213-006>`__.
