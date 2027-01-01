.. _contradictory 70:

Contradictory 70: Aliases in references
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The contradiction is in XTCE 1.3 only. The XTCE 1.3 specification
reserves ``:`` "for implementations to use to separate names from
aliases using alias namespaces", so a reference may name an item
through an alias there. The XTCE 1.3 schema says the opposite: its
``AliasType`` annotation says an alias is "not reference-able (it
cannot be used in a name reference substituting for the name of the
item of interest)". The Element Description agrees with the schema:
"Aliases are not visible to NameReferences."

XTCE 1.2 has no contradiction. Its specification reserved ``:`` "for
future use as a selector for data from other SpaceSystems", not for
aliases, and its schema has the same ``AliasType`` annotation as 1.3's,
so the specification, the schema and the Element Description all keep
aliases out of references. XTCE 1.1's specification reserved ``:`` as
1.2's did, and its schema doesn't address the point.

Locations:

* XTCE 1.3 specification: 6.1, "The Root Object - The SpaceSystem",
  "Note on Names", p. 5, as quoted.
* XTCE 1.3 schema: ``AliasType`` (line 4473), its annotation (line
  4475), as quoted.
* XTCE 1.2 specification: no contradiction; 6.1, "Note on Names", p. 5,
  as quoted.
* XTCE 1.2 schema: no contradiction; ``AliasType`` (line 4204), its
  annotation (line 4206), as 1.3's.
* XTCE 1.1 specification: no contradiction; 7.1, "Note - on Names",
  p. 5, as XTCE 1.2.
* XTCE 1.1 schema: not addressed; ``Alias`` (line 2325), its annotation
  (line 2327), which says nothing about references.
* 660.1-G-2: 3.4.2.5, "AliasSet Element", p. 3-5, its note, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 15 (no contradiction).

tcs-xtce's reading: `contradictory 70 in the manual
<tcs-xtce.html#reading-contradictory-70>`__.

Why no option: the schema settles it: no reference pattern allows ``:``
(``NameReferenceWithPathType``, line 5363;
``ExpandedNameReferenceWithPathType``, line 5371), and the ``AliasType``
annotation (line 4475) says an alias is not to be used in a name
reference. The specification's reserving ``:`` (6.1, p. 5) speaks of
implementations, not of document content.
