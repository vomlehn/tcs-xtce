.. _undefined 171:

Undefined 171: A command's condition on an argument no entry places
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An entry of a meta-command's ``CommandContainer`` may have an
``IncludeCondition``, an ``ArgumentMatchCriteria``, whose
``Comparison``, ``ComparisonList`` or ``BooleanExpression`` may compare
an argument by ``ArgumentInstanceRef``. The argument may be one of the
meta-command's, or of a base meta-command's, that no entry of the
command places: its value is given when the command is sent, and is no
part of the packet. The schema lets an ``ArgumentInstanceRef`` name any
argument of the meta-command, and says nothing of what a comparison of
one no entry places gives: the value the command was sent with, which a
sender has and a receiver of the packet doesn't, or nothing, or whether
such a document is wrong. The specification says nothing of it.

An argument whose entry comes after the condition is `contradictory
79`_'s, ``--resolve-open forward-argument-condition``, and no part of
this issue.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentSequenceEntryType`` (line 709), whose
  ``IncludeCondition`` (line 724) is an ``ArgumentMatchCriteriaType``
  (line 1639) and whose annotation says only that the entry is included
  when the condition is true; ``ArgumentComparisonType`` (line 1368) and
  ``ArgumentInstanceRefType`` (line 1547), whose annotation says the
  reference "is always resolved locally to the metacommand".
* XTCE 1.2 specification and schema: the same (``ArgumentSequenceEntryType``,
  line 672; ``IncludeCondition``, line 687; ``ArgumentComparisonType``,
  line 1331).
* XTCE 1.1: no ``ArgumentInstanceRef``; a command's conditions compare
  parameters only.
* 660.1-G-2: 3.5, "Modified CommandMetaData Schema Types", p. 3-21, says
  only that the command side's types were changed in XTCE 1.2 to allow
  argument references; nothing of an argument no entry places.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 171 in the manual
<tcs-xtce.html#reading-undefined-171>`__.

Why no option: the schema settles it: an argument reference "is always
resolved locally to the metacommand" (``ArgumentInstanceRefType``, line
1549), so the condition compares the value the command is built with,
and decoding such a command fails with ``Undecodable``. Yamcs
5.14.2 never reads the ``IncludeCondition`` of an ``ArgumentRefEntry`` or
a ``FixedValueEntry``, so that the entry is always there
(``--match-implementation condition-unplaced-argument:yamcs``). Not
covered by this point, and refused as before: an argument a
``DiscreteLookup`` compares, as in an argument's size, and an argument
given as a custom algorithm's input.

Text to add, for a committee proposal: the annotation of
``ArgumentSequenceEntryType``'s ``IncludeCondition`` should say what a
comparison of an argument no entry places gives: the value the command
is sent with, so that a receiver that doesn't know it can't decode the
command, or that such a comparison is not allowed.
