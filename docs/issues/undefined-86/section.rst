.. _undefined 86:

Undefined 86: A SpaceSystem named by its own name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A reference to a SpaceSystem, such as a ``spaceSystemAtRisk`` or a
``scopeToSpaceSystem``, may be its name alone, an unqualified reference,
which is looked up as an item of the SpaceSystem it is in, then of each
SpaceSystem "in the SpaceSystem tree above it". A SpaceSystem is an item
of the one it is in, so a SpaceSystem other than the root is found by its
name from inside itself or below it. Nothing says whether the
SpaceSystems searched count themselves as nodes of the tree: if they do,
the root SpaceSystem ``T`` is found as ``T`` from inside itself or below
it; if not, only ``/T`` names it, as no SpaceSystem has it as an item.
Under a reading that searches the local SpaceSystem alone
(`contradictory 29`_), the same question asks whether that SpaceSystem
is found by its own name. It asks it of a relative path's first step
too: inside the root ``T``, whether ``T/P`` names ``/T/P``.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that "The '/' is used as the SpaceSystem
  separator".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358), its
  annotation (line 5360): "The unqualified form refers to an item in the
  SpaceSystem the reference is used in"; ``spaceSystemAtRisk`` (line
  2120) and ``scopeToSpaceSystem`` (line 2232), of that type.
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (lines 5011 and
  5013); ``spaceSystemAtRisk`` (line 2056), ``scopeToSpaceSystem`` (line
  2168).
* XTCE 1.1 specification: not addressed; 7.1, p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (lines 2759 and 2761), "in
  progressively higher SpaceSystems"; ``spaceSystemAtRisk`` (line
  1402), ``scopeToSpaceSystem`` (line 1069).
* 660.1-G-2: 3.3.1, "General", a), p. 3-2: "Unqualified NameReferences
  refer first to an item in the local SpaceSystem. If the name does not
  exist, then all SpaceSystems in the SpaceSystem tree above it will be
  searched to find a match."; 4.4.5.3.3.2, "spaceSystemAtRisk
  Attribute", p. 4-172: "the NameReference of the SpaceSystem within the
  document that will be affected by this command"; 4.4.5.3.5.2,
  "scopeToSpaceSystem Attribute", p. 4-173: "It is given as a
  NameReference."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 86 in the manual
<tcs-xtce.html#reading-undefined-86>`__.

Why no option: an unqualified reference "refers to an item in the
SpaceSystem the reference is used in" (``NameReferenceWithPathType``,
line 5360), no SpaceSystem is an item of itself, and the Element
Description's upward search (3.3.1 a), p. 3-2) looks at the items of
the SpaceSystems above in turn, of which the root is none; so a
SpaceSystem is found by its name only from the one above it.
