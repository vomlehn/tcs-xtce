.. _contradictory 87:

Contradictory 87: How far an Interlock reaches
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``Interlock`` holds back commands until its own command has reached a
verification stage. The schema's annotation says it applies "only to the next
command"; the specification says it blocks "successive telecommands" until the
stage is reached; and the Green Book's example blocks every command until it is
released. The readings differ for a second command sent while the first is still
held back: whether it waits, and whether the one after it does.

Locations:

* XTCE 1.3 specification: 6.1.3.2.7, p. 15, "successive telecommands".
* XTCE 1.3 schema: ``InterlockType`` (line 2228), whose annotation says
  "Interlocks apply only to the next command" and also that it blocks
  "successive commands".
* XTCE 1.2 specification: the same, 6.1.3.2.7.
* XTCE 1.2 schema: the same, line 2164.
* XTCE 1.1 specification: the same, 7.1.3.2.6.
* XTCE 1.1 schema: the same, the ``Interlock`` element (line 1064), whose
  annotation says it applies "to the next command".
* 660.1-G-2: 4.4.5.3.5, "Interlock Element", p. 4-173, whose example blocks
  every command until the stage is reached.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open interlock-extent``. See `Not implemented in the manual
<tcs-xtce.html#planned-contradictory-87>`__.
