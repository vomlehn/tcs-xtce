.. _incomplete 33:

Incomplete 33: A derived container's or meta-command's base's AncillaryData
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container may derive from another through its ``BaseContainer``, and a
meta-command from another through its ``BaseMetaCommand``. The
specification says what a derived container takes from its base (the
base's entries, which come first, and its restriction criteria) and that
a derived meta-command inherits its base's arguments and significance,
but says nothing of the base's ``AncillaryDataSet``: whether the derived
item has it too, and if so in what order beside its own. The schemas say
only that the BaseContainer and BaseMetaCommand give "inheritance", and
that an ``AncillaryDataSet`` holds data about "the parent element
object". The Element Description settles it: in its tables of
inheritance rules, a derived container's and a derived meta-command's
``AncillaryDataSet`` is the "Child's content prefixed to parent's content
if present", so the item has its own AncillaryData and then its base's,
the base's being its own and then its base's in turn.

Locations:

* XTCE 1.3 specification: 6.1.2.3.1, "BaseContainer", p. 9, and
  6.1.3.2.1, "BaseMetaCommand", p. 13, neither naming AncillaryData.
* XTCE 1.3 schema: ``SequenceContainerType``'s ``BaseContainer`` (line
  653), ``MetaCommandType``'s ``BaseMetaCommand`` (line 2044), each
  "Optional inheritance"; ``DescriptionType``'s ``AncillaryDataSet``
  (line 4774); ``AncillaryDataSetType`` (line 4512).
* XTCE 1.2 specification: as XTCE 1.3, the same sections and pages.
* XTCE 1.2 schema: the same, lines 616, 1980, 4500 and 4243.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BaseContainer`` (lines 329 and 1283),
  ``BaseMetaCommand`` (line 953), ``DescriptionType``'s
  ``AncillaryDataSet`` (line 2469).
* 660.1-G-2: 4.3.4.9.5.2, Table 4-19, "Container Inheritance Rules", p.
  4-152, and 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-164, as quoted.

tcs-xtce's reading: `incomplete 33 in the manual
<tcs-xtce.html#reading-incomplete-33>`__.

Why no option: the specification and the schemas leave the point open,
and the Element Description's Tables 4-19 and 4-20 settle it, so tcs-xtce
follows them (`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). A
proposal that the specification state it is to go to the XTCE committee.
