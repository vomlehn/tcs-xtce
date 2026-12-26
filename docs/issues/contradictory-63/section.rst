.. _contradictory 63:

Contradictory 63: The significance levels, and what they mean
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text, and the Element Description, give a
meta-command's ``consequenceLevel`` as "none, watch, warning, distress,
critical and severe", and the Element Description's example uses
``consequenceLevel="watch"``; the XTCE 1.2 and 1.3 schemas allow only
``normal``, ``vital``, ``critical``, ``forbidden``, ``user1`` and
``user2``, default ``normal``, and refuse the example (so XTCE 1.2 and
1.3 also contradict their own text). The schemas' ``critical`` is a
command that "if executed at the wrong time or in the wrong
configuration, could cause irreversible loss or damage"; the Element
Description offers "One interpretation is that the mission must be in a
'critical' state in order for this command to be sent", a condition on
the mission rather than a property of the command.

Locations:

* XTCE 1.3 specification: 6.1.3.2.5, "DefaultSignificance and
  ContextSignificanceList", p. 15: "Significance levels are: none, watch,
  warning, distress, critical and severe."
* XTCE 1.3 schema: ``SignificanceType`` (lines 2116 and 2118),
  ``consequenceLevel`` (line 2126), ``default="normal"``;
  ``ConsequenceLevelType`` (line 5977), its values (lines 5982 to 6007),
  ``critical`` (lines 5992 and 5994).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.5, p. 15.
* XTCE 1.2 schema: the same, ``SignificanceType`` (lines 2052 and 2054),
  ``consequenceLevel`` (line 2062), ``ConsequenceLevelType`` (line 5559,
  values at lines 5564 to 5589).
* XTCE 1.1 specification: "DefaultSignificance and
  ContextSignificanceList", p. 16, the same list.
* XTCE 1.1 schema: no contradiction on the values; ``SignificanceType``
  (line 1398), ``consequenceLevel`` (lines 1408 and 1410), none to
  severe: "No specific meanings have been assigned to these different
  levels".
* 660.1-G-2: 4.4.5.3.3.4, "consequenceLevel Attribute", p. 4-172, as
  quoted; 9.3.2.6, "Significance", p. 9-7, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 63 in the manual
<tcs-xtce.html#reading-contradictory-63>`__.

Why no option: tcs-xtce reports a ``consequenceLevel`` as written and never acts
on it, so none of its output depends on the reading; a program that acts on it
meets the point itself.

Differences between XTCE versions that bear on it: `1112-512
<xtce-version-differences.html#v1112-512>`__, `1112-513
<xtce-version-differences.html#v1112-513>`__, `1112-514
<xtce-version-differences.html#v1112-514>`__, `1112-515
<xtce-version-differences.html#v1112-515>`__, `1213-149
<xtce-version-differences.html#v1213-149>`__, `1213-150
<xtce-version-differences.html#v1213-150>`__.
