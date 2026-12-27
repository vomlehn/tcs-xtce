.. _undefined 173:

Undefined 173: An argument assigned whole and by a part in one list
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3 an ``ArgumentAssignment``'s ``argumentName`` is an
``ExpandedNameReferenceNoPathType``, which may name an element or member
of an argument (``x[0]``, ``x.m``) as well as the argument itself. One
``ArgumentAssignmentList`` may then assign an argument whole and assign
an element or member of it too. Nothing says which value the part has:
the whole value's piece, or the part's own value, or whether such a list
is wrong. The specification and the Element Description say nothing of
assignments to parts at all.

The same part, or the same argument, assigned twice is `undefined
172`_; parts assigned in different meta-commands of an inheritance chain
are `undefined 174`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentAssignmentType``'s ``argumentName`` (line
  1357), an ``ExpandedNameReferenceNoPathType`` (line 5350), whose
  annotation says array and aggregate parts may be named "within the
  ArgumentAssignment element"; its ``argumentValue`` (line 1362), whose
  annotation gives the form of a value of each scalar type only.
* XTCE 1.2 and 1.1 schemas: an ``argumentName`` is a
  ``NameReferenceType``, which names a whole argument; the issue doesn't
  arise.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema; the issue doesn't
  arise.

tcs-xtce's reading: `undefined 173 in the manual
<tcs-xtce.html#reading-undefined-173>`__.

The point is open, with ``--resolve-open assignment-whole-and-part``:
``reject`` (the default) refuses such a list; ``part-overrides`` takes
the whole value, each part assigned replacing its piece of it. Yamcs
5.14.2 matches assignments to arguments by whole names only, and so takes
the whole value and leaves the parts out
(``--match-implementation assignment-whole-and-part:yamcs``).

Text to add, for a committee proposal: the annotation of
``ArgumentAssignmentListType`` should say whether a list may assign an
argument both whole and by its parts and, if it may, that each part's
own assignment holds for that part.
