.. _contradictory 29:

Contradictory 29: Where an unqualified name is looked for
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The XTCE 1.2 and 1.3 schemas say an unqualified name refers to an item in
the ``SpaceSystem`` the reference is used in. The Element Description, and
the XTCE 1.1 schema, say it is looked for there first and then in each
``SpaceSystem`` above. Whether a relative path is looked for from each
``SpaceSystem`` above too is `undefined 91`_.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that "The '/' is used as the SpaceSystem
  separator".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358) and
  ``ExpandedNameReferenceWithPathType`` (line 5366), their annotations
  (lines 5360 and 5368): "The unqualified form refers to an item in the
  SpaceSystem the reference is used in" (said twice in each).
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (lines 5011 and 5013).
* XTCE 1.1 specification: not addressed; 7.1, "The Root Object - The
  SpaceSystem", p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (line 2759), its annotation (line
  2761), as the Element Description has it: "The use of an unqualified
  name will search for an item in the current SpaceSystem first, then if
  none is found, in progressively higher SpaceSystems."
* 660.1-G-2: 3.3.1, "General", p. 3-2: "Unqualified NameReferences refer
  first to an item in the local SpaceSystem. If the name does not exist,
  then all SpaceSystems in the SpaceSystem tree above it will be
  searched".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 29 in the manual
<tcs-xtce.html#reading-contradictory-29>`__.
