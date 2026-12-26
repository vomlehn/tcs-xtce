.. _undefined 143:

Undefined 143: What a name directly after an index means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The pattern of ``ExpandedNameReferenceWithPathType``, the type of every
``parameterRef`` and ``outputParameterRef`` in XTCE 1.3 (the attributes
`contradictory 89`_ lists), ends in a group that may repeat, and each
repetition begins with a name. The pattern therefore allows a name
directly after an index, with no ``.`` before it: ``ab[1]c``,
``ab.c[1]d``, ``S/ab[1]c`` and ``ab[1][2]c`` all match it. Nothing in
XTCE says what such a reference refers to. The type's annotation says
only that the name is a ``NameType``, "Note on Names" reserves ``.`` for
selecting a member of an aggregate and the square brackets for array
indexes, and the Green Book's syntax rules put a member or a cell after
the name and nothing else after a cell.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", "Note on Names", p. 5.
* XTCE 1.3 schema: ``ExpandedNameReferenceWithPathType`` (line 5366), its
  annotation (line 5368) and its pattern (line 5371).
* XTCE 1.2 specification: not addressed; 6.1, "Note on Names", p. 5.
* XTCE 1.2 schema: no such reference; every ``parameterRef`` is a
  ``NameReferenceType`` (line 5011), whose pattern (line 5016) allows no
  index or member at all.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no such reference; ``NameReferenceType`` (line 2759) is
  any string.
* 660.1-G-2: not addressed; 3.3.3.2, "ParameterInstanceReference Syntax
  Rules", p. 3-3, gives a path, the name, then a member or a cell.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Other implementations: Python's ``re.fullmatch``, which reads the pattern
as XML Schema does, takes ``ab[1]c``; the check in tcs-xtce doesn't rest on
a schema validator.

tcs-xtce's reading: `undefined 143 in the manual
<tcs-xtce.html#reading-undefined-143>`__.

Why no option: no reading of the pattern is reasonable. Nothing in XTCE
says what a name after an index would name: the annotation, "Note on
Names" and the Green Book's syntax rules each give a member only after a
``.`` and a cell only in brackets. A reading would be invented, not read,
and the one plausible intent, a member of the indexed element, is what
``ab[1].c`` already says.
