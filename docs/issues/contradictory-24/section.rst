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
* 660.1-G-2: 4.4.5.2.3.3, "ArgumentAssignmentList Element", p. 4-163,
  describes the list without saying whether it is required; Table 4-20,
  p. 4-164, gives a child's assignments "if present" and otherwise the
  parent's content; and two examples derive a meta-command with no list:
  4.4.5.2.4.1, p. 4-165 (``BaseCmd``), and 5.6.3.2, p. 5-23
  (``CCSDSCommand``).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Why no option: the schema's ``minOccurs="0"`` is a validity rule of
XTCE's normative part (XTCE 1.3, clause 2, p. 1, and 6.3, p. 16), and
no ``appinfo`` requires the list; the annotation's "required" is
documentation, which gives meaning but makes no document invalid. The
Element Description agrees with the schema.

tcs-xtce's reading: `contradictory 24 in the manual
<tcs-xtce.html#reading-contradictory-24>`__.

Differences between XTCE versions that bear on it: `1213-089
<xtce-version-differences.html#v1213-089>`__.
