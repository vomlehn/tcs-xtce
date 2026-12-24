.. _undefined 144:

Undefined 144: A ``CheckWindow`` without ``timeToStartChecking``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A verifier's ``CheckWindow`` gives when checking stops,
``timeToStopChecking``, which is required, and when it starts,
``timeToStartChecking``, which is optional and, unlike
``timeWindowIsRelativeTo``, has no default. Nothing says when checking
starts where ``timeToStartChecking`` is left out. The Element
Description lists it as optional, explains an example that gives it,
and gives other examples that leave it out, without saying what they
mean.

A tool may refuse such a window, or start checking at the window's
origin, the time ``timeWindowIsRelativeTo`` names.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CheckWindowType`` (line 2146), its
  ``timeToStartChecking`` (line 2150), with no default.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2082 and 2086.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, ``CheckWindow`` (line 1351) and its
  ``timeToStartChecking`` (line 1353).
* 660.1-G-2: 4.4.5.3.6.9, "CheckWindow Element", p. 4-177, which calls
  it optional and explains an example that gives it; examples that
  leave it out in 4.4.5.3.5.5, p. 4-174, and 4.4.5.3.6.10, p. 4-177.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 144 in the manual
<tcs-xtce.html#reading-undefined-144>`__, ``--resolve-open
check-window-start``.
