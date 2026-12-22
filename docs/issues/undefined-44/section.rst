.. _undefined 44:

Undefined 44: ``minViolations`` and ``minConformance`` with several levels
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``minViolations`` and ``minConformance`` count samples to enter and leave
"the alarm state", but nothing says how they apply to a change from one
alarm level to another, nor to contexts, each with its own alarm.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType``'s ``minViolations`` (lines 5817 and 5819):
  "for the alarm to trigger"; ``minConformance`` (lines 5822 and 5824): "to
  leave the alarm state".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``minViolations`` (lines 5439 and 5441) and
  ``minConformance`` (lines 5444 and 5446).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 75: ``minViolations``
  only.
* XTCE 1.1 schema: ``AlarmType``'s ``minViolations`` (lines 3026 and 3028);
  no ``minConformance``.
* 660.1-G-2: 4.3.2.3.3.1, "minViolations", p. 4-49: "before the Parameter
  is in the alarm state"; 4.3.2.3.3.2, "minConformance", p. 4-49: "the
  number of successive non-violations that remove the alarm state".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 44 in the manual
<tcs-xtce.html#reading-undefined-44>`__.

Differences between XTCE versions that bear on it: `1112-622
<xtce-version-differences.html#v1112-622>`__.
