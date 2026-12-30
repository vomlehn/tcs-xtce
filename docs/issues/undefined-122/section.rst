.. _undefined 122:

Undefined 122: The origin of a check window when no verifier has passed
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A verifier's ``CheckWindow`` counts its ``timeToStartChecking`` and
``timeToStopChecking`` from the time ``timeWindowIsRelativeTo`` names, and its
default is ``timeLastVerifierPassed``. That time doesn't exist for the first
verifier of a command, for a verifier whose stage before has no verifier, or
whose stage before is left out by an ``ArgumentRestrictionList``, and it is not
one time when several verifiers have passed, or have passed out of the order of
the stages. Nothing says what the origin is then.

A tool may refuse such a window, or count from the release of the command when
none has passed, and from the latest pass of any stage when several have.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CheckWindowType`` (line 2146), its
  ``timeWindowIsRelativeTo`` (line 2152), with the default
  ``timeLastVerifierPassed``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, line 2088.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, line 1355.
* 660.1-G-2: 4.4.5.3.6.9, "CheckWindow Element", p. 4-177, which names
  ``timeLastVerifierPassed`` and doesn't say what it is before a pass.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open window-origin``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-122>`__.
