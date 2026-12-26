.. _ambiguous 102:

Ambiguous 102: What an ``ArgumentRestrictionList`` of several entries restricts
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A verifier and a transmission constraint may each give an
``ArgumentRestrictionList``: argument values that "manifest" the check, which
applies to every command when the list is left out. Taken as the elements use
it, the check applies only to a command sent with those values. The schema also
defines an ``ArgumentRestrictionListType`` that no element uses, whose
annotation speaks of values that restrict a constraint "from being realized",
the opposite sense. Whichever sense is meant, nothing says whether a list of
several entries needs every entry to match or any one, or what an entry means
that names an argument a base meta-command fixed, or an array or aggregate
argument.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentRestrictionList`` of a verifier (line 1941) and of
  ``TransmissionConstraintType`` (line 2372), each an
  ``ArgumentAssignmentListType``; the unused ``ArgumentRestrictionListType``
  (line 1666).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no such element.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no such element.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema, which has no such element.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open argument-restriction``. See `Not implemented in the manual
<tcs-xtce.html#planned-ambiguous-102>`__.
