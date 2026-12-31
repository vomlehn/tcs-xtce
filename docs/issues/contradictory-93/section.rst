.. _contradictory 93:

Contradictory 93: ``verificationProgressPercentage`` with ``queued``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says an ``Interlock``'s ``verificationProgressPercentage``
"Only applies when the verificationToWaitFor attribute is 'queued' or
'executing'", so that it allows the percentage with ``queued``. But
the only percentage of a command's progress the schema defines is the
``ExecutionVerifier``'s ``PercentComplete``, "how far along the command
has progressed", which belongs to the execution stage: a command still
in the queue has no progress for a percentage to be measured against.

Locations:

* XTCE 1.3 specification: 6.1.3.2.7, "Interlock", p. 15: an Interlock
  blocks later commands "until this telecommand has reached a certain
  stage", with nothing on a percentage.
* XTCE 1.3 schema: ``InterlockType`` (line 2228), its
  ``verificationToWaitFor`` (line 2237) and
  ``verificationProgressPercentage`` (line 2242), with the annotation
  quoted; ``ExecutionVerifierType`` (line 2204), whose annotation says
  its optional element "indicates how far along the command has
  progressed", and its ``PercentComplete`` (line 2211).
* XTCE 1.2 specification: the same, 6.1.3.2.7, p. 15.
* XTCE 1.2 schema: the same, ``InterlockType`` (line 2164,
  ``verificationToWaitFor`` line 2173, ``verificationProgressPercentage``
  line 2178), ``ExecutionVerifierType`` (line 2140, ``PercentComplete``
  line 2147).
* XTCE 1.1 specification: the same, 7.1.3.2.6, "Interlock", p. 16.
* XTCE 1.1 schema: the same, ``Interlock`` (line 1064,
  ``verificationToWaitFor`` line 1074, ``verificationProgressPercentage``
  line 1075), ``ExecutionVerifier`` (line 1143, ``PercentComplete`` line
  1151).
* 660.1-G-2: 4.4.5.3.5.4, "verificationProgressPercentage Attribute",
  p. 4-174: it "prevents the next command from being sent until this
  percentage of verification has completed", with nothing on which
  verifier gives the percentage.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `contradictory 67`_, the percentage with a stage other than
``queued`` or ``executing``.

tcs-xtce's reading: `contradictory 93 in the manual
<tcs-xtce.html#reading-contradictory-93>`__.
