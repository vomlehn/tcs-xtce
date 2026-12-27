.. _undefined 179:

Undefined 179: An array's or an aggregate's whole value in an ``argumentValue``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``ArgumentAssignment`` names an argument by its ``argumentName`` and
gives it a value in its ``argumentValue``. The argument may be an array
or an aggregate. The schema's annotation of ``argumentValue`` gives the
form of a value of each scalar type (``xs:integer``, ``xs:double``,
``xs:boolean`` and so on) and of no other. The form of an array's or an
aggregate's whole value, JSON, is given only for an ``initialValue``
(`undefined 53`_). Nothing says whether an ``argumentValue`` may give
such a value, or, if it may, in what form, nor whether a member left
out takes its ``initialValue`` as it would in an ``initialValue``'s
JSON, though an assignment fixes the argument's whole value. XTCE 1.3
lets an assignment name an element or member instead (``x[0]``,
``x.m``), each a scalar, which assigns the same value without the
question.

An argument assigned whole and by a part in one list is `undefined
173`_, and parts of one assigned across an inheritance chain `undefined
174`_; a reading of either that lays parts over a whole value needs a
reading of this point too.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentAssignmentType``'s ``argumentValue`` (line
  1362), whose annotation gives the form of a value of each scalar type
  only; ``ArgumentType``'s ``initialValue`` (lines 1689 and 1691), which
  gives arrays and aggregates "using JSON syntax".
* XTCE 1.2 schema: ``ArgumentAssignmentType``'s ``argumentValue``
  (line 1325), the same scalar forms; an array or an aggregate has no
  JSON ``initialValue`` either.
* XTCE 1.1 schema: the ``argumentValue`` of an ``ArgumentAssignment``
  inside ``BaseMetaCommand`` (line 965), with no form given, though
  array and aggregate argument types are there (lines 942 and 943).
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 179 in the manual
<tcs-xtce.html#reading-undefined-179>`__.

The point is open, with ``--resolve-open assignment-whole-value``:
``reject`` (the default) refuses such an assignment; ``json`` reads it as
JSON, as an ``initialValue`` is read, with every element and member
given. Yamcs 5.14.2 reads it as JSON too, but a member left out takes the
member's ``initialValue``, or its type's (``AggregateDataType``'s
``convertType`` and ``fromJson``, lines 139-188).

Text to add, for a committee proposal: the annotation of
``ArgumentAssignmentType``'s ``argumentValue`` should give the form of an
array's and an aggregate's whole value, as ``initialValue``'s does, and
say that it gives every element and member.
