.. _contradictory 90:

Contradictory 90: The order of a base meta-command's transmission constraints
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where a derived meta-command and one or more of its base meta-commands each
give a ``TransmissionConstraintList``, the schemas say the derived command's
constraints are "Appended to the TramsmissionConstraint List of the base
command", and that "Constraints are checked in order", so the base's come
first. The Element Description's Table 4-20 says the derived command's
content is "prefixed to parent's content", so its own come first. The
specification says nothing of how they combine. The two orders differ
wherever more than one meta-command along the chain gives constraints. This
point was part of `undefined 57`_, whose other parts the Element Description
settles.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.4, p. 15, describes the
  list without inheritance.
* XTCE 1.3 schema: ``TransmissionConstraintListType``'s annotation (line
  2394), as quoted; ``MetaCommandType``'s ``TransmissionConstraintList``
  (line 2064).
* XTCE 1.2 specification: not addressed; the same section, p. 15.
* XTCE 1.2 schema: the same annotation (line 2320); the element at line
  2000.
* XTCE 1.1 specification: not addressed; 7.1.3.2.4, p. 17.
* XTCE 1.1 schema: the same annotation, of ``MetaCommandType``'s
  ``TransmissionConstraintList`` (line 1013).
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-164: ``TransmissionConstraintList``, "Child's content prefixed to
  parent's content if present".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 90 in the manual
<tcs-xtce.html#reading-contradictory-90>`__.

Why no option: the schema says the derived command's constraints are
appended, and the specification says nothing against it; only the
informative Element Description puts them first.
