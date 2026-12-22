.. _contradictory 67:

Contradictory 67: ``verificationProgressPercentage`` at other stages
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a verifier's ``verificationProgressPercentage`` "Only
applies when the verificationToWaitFor attribute is 'queued' or
'executing'". The Element Description sets no such limit ("prevents the
next command from being sent until this percentage of verification has
completed"), and its example pairs it with
``verificationToWaitFor="complete"``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``verificationProgressPercentage`` (line 2242), its
  annotation (line 2244).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2178 and 2180.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1075 and 1077.
* 660.1-G-2: 4.4.5.3.5.4, p. 4-174, as quoted, with
  ``verificationToWaitFor="complete" verificationProgressPercentage=
  "100.0"``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 67 in the manual
<tcs-xtce.html#reading-contradictory-67>`__.

Differences between XTCE versions that bear on it: `1112-519
<xtce-version-differences.html#v1112-519>`__.
