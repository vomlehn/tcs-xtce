.. _undefined 120:

Undefined 120: An Interlock when its command fails or its stage is never reached
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``Interlock`` holds back the next command until the command it belongs to has
reached the verification stage ``verificationToWaitFor`` names, ``complete`` by
default. Nothing says what it does when that stage is never reached: the command
fails, or the check window of the verifier of that stage closes without a pass.
The Interlock could be released, since the command has ended; held until the
program suspends it, which the ``suspendable`` attribute allows "under special
circumstances" that nothing names; or held for good. For
``verificationToWaitFor="failed"`` the question comes the other way: whether an
Interlock that waits for a failure is released by any other end.

Locations:

* XTCE 1.3 specification: 6.1.3.2.7, p. 15, says an Interlock blocks successive
  telecommands until the telecommand has reached a certain stage, and nothing of
  a stage never reached.
* XTCE 1.3 schema: ``InterlockType`` (line 2228), its ``verificationToWaitFor``
  (line 2237) and ``suspendable`` (line 2247).
* XTCE 1.2 specification: the same, 6.1.3.2.7.
* XTCE 1.2 schema: the same, ``InterlockType`` (line 2164).
* XTCE 1.1 specification: the same, 7.1.3.2.6.
* XTCE 1.1 schema: the same, the ``Interlock`` element (line 1064) and its
  ``verificationToWaitFor`` (line 1074).
* 660.1-G-2: 4.4.5.3.5, "Interlock Element", p. 4-173, and 4.4.5.3.5.5, its
  ``suspendable`` attribute, which say nothing of a command that fails.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open interlock-on-failure``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-120>`__.
