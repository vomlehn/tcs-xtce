.. _undefined 174:

Undefined 174: Parts of an argument assigned across an inheritance chain
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3 an ``ArgumentAssignment`` may assign an element or member of
an argument (``x[0]``, ``x.m``). A meta-command's base may assign some
parts of an argument and the meta-command others, or the same ones, or
the argument whole. The Element Description's Table 4-20 says of a
derived meta-command's ``ArgumentAssignment``: "If argument is the same
name, it overrides the parent's ArgumentAssignment." It doesn't say
whether an element or member of an argument is the argument's name, nor
what a derived assignment to a part does to the base's assignments to
the argument's other parts: whether they still hold, each part coming
from the nearest meta-command that assigns it, or whether any derived
assignment to the argument discards all of the base's. The specification and the schema say nothing of it.

A part assigned at both levels takes the derived meta-command's value
under every reading but refusal, as Table 4-20 says of an argument.
Assignments within one list are `undefined 172`_ and `undefined 173`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseMetaCommandType``'s ``ArgumentAssignmentList``
  (line 1760) and ``ArgumentAssignmentType``'s ``argumentName`` (line
  1357), an ``ExpandedNameReferenceNoPathType`` (line 5350).
* XTCE 1.2 and 1.1 schemas: an ``argumentName`` is a
  ``NameReferenceType``, which names a whole argument; the issue doesn't
  arise.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-164: ``BaseMetaCommand/ArgumentAssignment``, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema; the issue doesn't
  arise.

tcs-xtce's reading: `undefined 174 in the manual
<tcs-xtce.html#reading-undefined-174>`__.

The point is open, with ``--resolve-open assignment-parts-inherited``:
``reject`` (the default) refuses such a chain; ``merge-parts`` takes each
part from the nearest meta-command that assigns it;
``derived-replaces-argument`` takes the derived meta-command's
assignments to the argument alone, discarding the base's.

Text to add, for a committee proposal: Table 4-20 should say whether a
derived meta-command's assignment to an element or member of an argument
overrides only that part, or every assignment of the base's to the
argument.
