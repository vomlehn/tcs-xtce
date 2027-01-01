.. _undefined 69:

Undefined 69: What a ``ParameterSet``'s ``ParameterRef`` includes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ParameterSet`` may hold a ``ParameterRef``, which is "used to
include a Parameter defined in another sub-system in this sub-system",
but nothing says what including it does: whether a name in the
including SpaceSystem then finds the parameter as though it were
declared there, and under which name; whether it is the same parameter
or a copy with values of its own; whether the name may be one a
parameter declared there has; and whether a ``ParameterRef`` may name
another. It may also have no effect on names at all, the parameter
being reachable only by its own path. A document that relies on one
reading may find another parameter of the same name, in an enclosing
SpaceSystem, or none, under another. The Element Description answers
the like question for a ``MetaCommandRef``: the SpaceSystem that holds
one "acts as if" the meta-command were in its ``MetaCommandSet``; it says
nothing of the kind for a ``ParameterRef``, and the answer for one
element is no more than an analogy for the other.

Locations:

* XTCE 1.3 specification: 6.1.2.2, "ParameterSet", p. 9: "The
  sub-element ParameterRef inside of ParameterSet refers to a previously
  defined Parameter definition in another ParameterSet."
* XTCE 1.3 schema: ``ParameterSetType``'s ``ParameterRef`` (lines 5503
  and 5505): "Used to include a Parameter defined in another sub-system
  in this sub-system."
* XTCE 1.2 specification: the same, 6.1.2.2, p. 9.
* XTCE 1.2 schema: the same, lines 5148 and 5150.
* XTCE 1.1 specification: the same, 7.1.2.2, p. 10.
* XTCE 1.1 schema: the same, lines 2864 and 2866.
* 660.1-G-2: 4.3.3.1, "General", p. 4-121: "A ParameterSet may also
  define a ParameterRef, which is used to import a Parameter defined in
  another SpaceSystem into this SpaceSystem ParameterSet."; by analogy
  only, 4.4.5.4.2, "MetaCommandRef Element", p. 4-180: "The SpaceSystem
  containing the MetaCommandRef acts as if the MetaCommand being
  referenced is in the MetaCommandSet."; 5.8.2, p. 5-28, Figure 5-5: a
  ``ParameterRef`` to ``/B/Size`` held in SpaceSystem A, with the warning
  that Size's own type reference must still resolve in B, which takes
  Size as present in A.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 69 in the manual
<tcs-xtce.html#reading-undefined-69>`__.

The Element Description settles that the parameter is found under its
own name where the ``ParameterRef`` is (4.3.3.1, p. 4-121; 5.8.2, p.
5-28), so tcs-xtce follows it (`where the Element Description settles a
point <tcs-xtce.html#where-the-element-description-settles-a-point>`__).
What a name had already there, and a chain of ``ParameterRef`` elements,
do stays open.
