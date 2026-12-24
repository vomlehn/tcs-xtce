.. _undefined 91:

Undefined 91: A relative path not found from its own SpaceSystem
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A relative path, a reference with a ``/`` that doesn't start with one,
such as ``Bus/Voltage``, is a path of SpaceSystem names from the
SpaceSystem the reference is in. Where it names nothing from there,
nothing normative says whether it is looked for from each enclosing
SpaceSystem in turn, as the Element Description and the XTCE 1.1 schema
have an unqualified name looked for (`contradictory 29`_). The schemas
say only that the path's characters have a meaning similar to a file
system's, and that every reference must name something. The Element
Description says "a qualified NameReference refers to an item
specifically pointed to by the path", which reads as the path from the
reference's own SpaceSystem alone; but it is an informative report, and
says too that its rules "differ in some aspects to file paths". Yamcs
looks for such a path from each enclosing SpaceSystem in turn, nearest
first, up to the top of the tree. The readings differ only on a path
that names nothing from its own SpaceSystem and something from one that
encloses it. A path that starts with ``.`` or ``..`` is not in question:
its first step names the SpaceSystem the reference is in or the one
above it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that the '/' "is used as the SpaceSystem
  separator (Unix and HTTP style)".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358) and
  ``ExpandedNameReferenceWithPathType`` (line 5366), their annotations
  (lines 5360 and 5368): "The path portion is similar to the directory
  path used in file system names and the path characters have similar
  meaning (e.g., SimpleSat/Bus/EPDS/BatteryOne/Voltage). There are three
  overall forms for name references:  absolute path, relative path and
  just the name." and "All name references must resolve to a named item
  (i.e. no dangling name references)."; nothing on where a relative path
  is looked for from.
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (line 5011), its
  annotation (line 5013), with "It is illegal for a name reference to
  point to no item" for the last.
* XTCE 1.1 specification: not addressed; 7.1, "The Root Object - The
  SpaceSystem", p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (line 2759), its annotation
  (line 2761): "The use of an unqualified name will search for an item in
  the current SpaceSystem first, then if none is found, in progressively
  higher SpaceSystems."; nothing on a relative path.
* 660.1-G-2: 3.3.1, "General", p. 3-2: "The rules governing
  NameReferences are as follows and differ in some aspects to file
  paths", and "If a NameReference consists of the name of the item and a
  path, it is a qualified NameReference; a qualified NameReference refers
  to an item specifically pointed to by the path. The path is formed
  using SpaceSystem names and some optional reserved special characters.
  The path form may be relative or absolute."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Text to add, for a committee proposal: the schema's annotation of
``NameReferenceWithPathType`` and ``ExpandedNameReferenceWithPathType``
should say whether a relative path that names nothing from the
SpaceSystem the reference is in is looked for from each enclosing
SpaceSystem in turn, as an unqualified name is, or names only what it
points to from there, as the Element Description's 3.3.1 b reads.
tcs-xtce looks for it from each enclosing SpaceSystem by default, as
Yamcs does, by the user's decision, until the committee settles it.

tcs-xtce's reading: `undefined 91 in the manual
<tcs-xtce.html#reading-undefined-91>`__.
