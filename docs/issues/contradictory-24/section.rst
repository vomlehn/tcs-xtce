.. _contradictory 24:

Contradictory 24: Whether ``ArgumentAssignmentList`` is required
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The annotation of ``BaseMetaCommandType`` calls its
``ArgumentAssignmentList`` required, but the schema gives the element
``minOccurs="0"``. It is open whether a ``BaseMetaCommand`` with no
argument assignments is valid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseMetaCommandType`` (line 1755), its annotation
  (line 1757): "It's required ArgumentAssignmentList narrows or this
  command from the parent"; its ``ArgumentAssignmentList`` (line 1760)
  has ``minOccurs="0"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BaseMetaCommandType`` (lines 1696 and
  1698), ``ArgumentAssignmentList`` (line 1701).
* XTCE 1.1 specification: not addressed; 7.1.3.2.1, "BaseMetaCommand",
  p. 15: arguments of the base "may be further specified in this
  MetaCommand".
* XTCE 1.1 schema: no contradiction; ``MetaCommandType``'s
  ``BaseMetaCommand`` (line 953) says "Arguments of the base MetaCommand
  are further specified" (line 955), and its ``ArgumentAssignmentList``
  (line 959) has ``minOccurs="0"``.
* 660.1-G-2: not addressed; 4.4.5.2.3.3, "ArgumentAssignmentList
  Element", p. 4-163, describes the list without saying whether it is
  required.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 24 in the manual
<tcs-xtce.html#reading-contradictory-24>`__.

Differences between XTCE versions that bear on it: `1112-461
<xtce-version-differences.html#v1112-461>`__, `1213-089
<xtce-version-differences.html#v1213-089>`__.
