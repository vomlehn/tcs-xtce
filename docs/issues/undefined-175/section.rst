.. _undefined 175:

Undefined 175: An element assigned in an array whose size is known when sent
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3 an ``ArgumentAssignment`` may assign an element of an array
argument (``v[1]``). An array argument's size may be fixed, or given by
a ``DynamicValue``, such as another argument's value, and so known only
when the command is sent. An assignment to an element of such an array
names an element the array may not have: an array of one element has no
``v[1]``. Nothing says what sending the command then does: whether the
assignment makes the array at least long enough, or the command can't be
sent, or whether such an assignment is wrong. The specification and the
Element Description say nothing of assignments to parts at all.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentAssignmentType``'s ``argumentName`` (line
  1357), an ``ExpandedNameReferenceNoPathType`` (line 5350), which may
  name an element by its index; ``ArrayArgumentType``'s
  ``DimensionList``, whose ``EndingIndex`` may be a ``DynamicValue``.
* XTCE 1.2 and 1.1 schemas: an ``argumentName`` is a
  ``NameReferenceType``, which names a whole argument; the issue doesn't
  arise.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema; the issue doesn't
  arise.

tcs-xtce's reading: `undefined 175 in the manual
<tcs-xtce.html#reading-undefined-175>`__.

The point is open, with ``--resolve-open assignment-variable-element``:
``reject`` (the default) refuses such an assignment;
``refuse-if-short`` accepts it and refuses to send a command whose array
is too short to hold the element.

Text to add, for a committee proposal: the annotation of
``ArgumentAssignmentType``'s ``argumentName`` should say that an element
it names of an array whose size is known only when the command is sent
must be there when the command is sent.
