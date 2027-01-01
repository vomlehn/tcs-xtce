.. _contradictory 89:

Contradictory 89: A one-character name before an index or a member
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 gives every ``parameterRef`` and ``outputParameterRef`` the type
``ExpandedNameReferenceWithPathType``: a parameter's name, perhaps with a
path of SpaceSystems before it, and perhaps with indexes into an array and
members of an aggregate after it, such as ``Power/Cells[2].volts``. The
type's annotation says the name is a ``NameType``, which may be a single
character. Its pattern, read as XML Schema reads every pattern, against the
whole value, allows an index or a member only after a name of two or more
characters: ``ab[1]``, ``ab.c`` and ``S/ab[1]`` match it, but ``a[1]``,
``a.b``, ``S/a[1]`` and ``x/y.z`` don't, though a plain ``a`` does. The
pattern ends in a group that must begin with a name and is the only place
an index or a member may go, so the last name before the first index or
member is split in two, a name and then the group's name, and a name of
one character can't be. ``ExpandedNameReferenceNoPathType``, the schema's
reference to an index or a member without a path, used for arguments,
allows ``a[1]``.

The same pattern allows a name directly after an index, with no ``.``
before it, as in ``ab[1]c``, which neither the annotation, the
specification's "Note on Names" nor the Element Description gives a
meaning; that is `undefined 143`_, a separate issue, as it holds under
every reading of this one.

The attributes of the type, each on the schema types named, and on those
derived from them:

* ``outputParameterRef``: ``TriggeredMathOperationType`` (line 2753).
* ``parameterRef``: ``ArgumentArrayParameterRefEntryType`` (line 306),
  ``ArgumentParameterRefEntryType`` (line 376),
  ``ArgumentParameterSegmentRefEntryType`` (line 386),
  ``ArrayParameterRefEntryType`` (line 420), ``ChecksumType`` (line 2541),
  ``CRCType`` (line 3970), ``OnParameterUpdateTriggerType`` (line 2711),
  ``ParameterRefEntryType`` (line 625), ``ParameterRefType`` (line 1174),
  ``ParameterSegmentRefEntryType`` (line 635), ``ParityType`` (line 4216)
  and ``XORType`` (line 5718). ``ParameterRefType`` is the base of every
  ``ParameterInstanceRef``, ``Comparison``, ``InputParameterInstanceRef``
  and ``OutputParameterRef``, among others.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", "Note on Names", p. 5, reserves ``.`` for selecting a
  member of an aggregate and the square brackets for array indexes,
  whatever the name's length.
* XTCE 1.3 schema: ``ExpandedNameReferenceWithPathType`` (line 5366), its
  annotation (line 5368), "The named must be of schema type NameType", and
  its pattern (line 5371); ``NameType`` (line 5320), whose pattern (line
  5325) allows a name of one character;
  ``ExpandedNameReferenceNoPathType`` (line 5350) and its pattern (line
  5355).
* XTCE 1.2 specification: not addressed; 6.1, "Note on Names", p. 5, as
  in 1.3.
* XTCE 1.2 schema: no contradiction. It has no such type: every
  ``parameterRef`` is a ``NameReferenceType`` (line 5011), whose pattern
  (line 5016) allows no index or member at all, whatever the name's
  length.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``NameReferenceType`` (line 2759) is
  any string.
* 660.1-G-2: 3.3.3.2, "ParameterInstanceReference Syntax Rules", p. 3-3:
  a reference to a member or an array cell is an optional path, the name,
  then the member or the cell, the name being of ``NameType`` (3.3.3.1).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (no contradiction).

Other implementations: libxml2 (2.15.2, the library ``xmllint`` is
built on) takes ``a[1]``, ``a.b`` and ``S/a[1]`` as matching the pattern,
as the annotation reads it, but also ``a[1]x``, which matches neither the
pattern nor any reading of it; so its validation can't be relied on to
judge these references. Python's ``re.fullmatch``, which reads the pattern
as XML Schema does, refuses ``a[1]`` and takes ``ab[1]``.

Why no option: the normative texts conflict, the pattern against the
annotation, the sibling ``ExpandedNameReferenceNoPathType`` and the
specification's Note on Names, and the Element Description (3.3.3.2)
breaks the tie: such a reference is valid, and the pattern's refusal of
it, which comes from its group for indexes and members beginning with a
second name, is excused for exactly this case.

tcs-xtce's reading: `contradictory 89 in the manual
<tcs-xtce.html#reading-contradictory-89>`__.
