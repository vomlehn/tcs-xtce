.. _undefined 70:

Undefined 70: A SpaceSystem's alias as a step of a reference path
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A SpaceSystem may have an ``AliasSet``, as other named items may, of
alternate names, each in a ``nameSpace``. A reference path's steps name
SpaceSystems, but nothing says whether a step may be a SpaceSystem's
alias instead of its name, nor, if it may, how its ``nameSpace`` is
written. `contradictory 70`_ is about naming the item at the end of a
reference by an alias; a step of a path is a SpaceSystem's name in the
schemas' annotations, and not addressed.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that "The '/' is used as the SpaceSystem
  separator".
* XTCE 1.3 schema: ``DescriptionType`` (line 4759), the base of a
  SpaceSystem's type, its ``AliasSet`` (line 4769), its annotation (line
  4771): "Used to contain an alias (alternate) name or ID for this
  item"; ``AliasSetType`` (line 4460); ``NameReferenceWithPathType``
  (line 5358), its annotation (line 5360).
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``DescriptionType`` (line 4485), its
  ``AliasSet`` (lines 4495 and 4497); ``AliasSetType`` (line 4191);
  ``NameReferenceType`` (lines 5011 and 5013).
* XTCE 1.1 specification: not addressed; 7.1, p. 5, as in 1.3.
* XTCE 1.1 schema: the same, ``DescriptionType`` (line 2458), its
  ``AliasSet`` (line 2468), without an annotation; ``AliasSetType``
  (line 2320); ``NameReferenceType`` (line 2759).
* 660.1-G-2: 3.4.2.5, "AliasSet Element", p. 3-5, its note, as
  `contradictory 70`_ quotes it: "Aliases are not visible to
  NameReferences", which, if it holds of a path's steps too, makes such
  a step name nothing.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 70 in the manual
<tcs-xtce.html#reading-undefined-70>`__.

Why no option: the Element Description forms a path's items "from the
@name of SpaceSystem" (3.3.1, p. 3-2) and says "Aliases are not visible
to NameReferences" (3.4.2.5, p. 3-5), so such a step names nothing
(`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__).
