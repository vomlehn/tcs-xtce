.. _undefined 172:

Undefined 172: An argument assigned twice in one list
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``BaseMetaCommand``'s ``ArgumentAssignmentList`` holds one or more
``ArgumentAssignment`` elements, each naming an argument by its
``argumentName`` and giving it a value; a ``BlockMetaCommand``'s
``MetaCommandStep`` gives the values of the meta-command it sends in a
list of the same type. Nothing stops two of them in one list from naming
the same argument, or, in XTCE 1.3, the same element or member of one
(``x[0]``, ``x.m``). The schema says each assignment
narrows the base meta-command by restricting an argument to a value, and
says nothing of a list that restricts one argument twice: whether such a
list is wrong, or one of its values holds, and if so which. The
specification and the Element Description say nothing of it either.

A derived meta-command's assignment to an argument that a base
meta-command assigns too is no part of this issue: the Element
Description's Table 4-20 says the derived one's holds. An argument
assigned whole and by a part in one list is `undefined 173`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentAssignmentListType`` (line 1341), whose
  ``ArgumentAssignment`` has ``maxOccurs="unbounded"`` (line 1346), and
  ``ArgumentAssignmentType`` (line 1353), whose annotations say each
  assignment restricts an argument to a value;
  ``MetaCommandStepType``'s ``ArgumentAssignmentList`` (line 2033).
* XTCE 1.2 specification and schema: the same
  (``ArgumentAssignmentListType``, line 1304;
  ``ArgumentAssignmentType``, line 1316).
* XTCE 1.1 schema: the same, as an anonymous type inside
  ``BaseMetaCommand`` (``ArgumentAssignment``, line 962).
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-164, for assignments at different levels of an inheritance chain;
  nothing of two in one list.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 172 in the manual
<tcs-xtce.html#reading-undefined-172>`__.

The point is open, with ``--resolve-open assignment-repeated``:
``reject`` (the default) refuses such a list; ``last-wins``, tcs-xtce 0's
reading, takes the last value the list gives. Yamcs 5.14.2 reads
such a list without complaint and refuses the command only when it is
built to be sent, with "Cannot overwrite the argument" (see
`Implementation issues <xtce-implementation-issues.html>`__).

Text to add, for a committee proposal: the annotation of
``ArgumentAssignmentListType`` should say that a list assigns each
argument, and each element or member of one, at most once.
