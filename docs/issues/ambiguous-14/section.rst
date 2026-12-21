.. _ambiguous 14:

Ambiguous 14: What ``disabled`` cuts short
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An alarm's ``disabled``: "When true, this leaves the alarm definition empty
for the parameter and also short circuits the remaining context matches
and the default so no alarm is active on the parameter". A disabled
context alarm may disable the parameter's alarm whether or not its match
holds, or only when it is the one chosen.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), its ``disabled`` (line
  5827), annotation (line 5829): "short circuits the remaining context
  matches and the default".
* XTCE 1.2 and 1.1 specifications: not addressed.
* XTCE 1.2 schema: not addressed; ``AlarmType`` (line 5419) has no
  ``disabled``.
* XTCE 1.1 schema: not addressed; ``AlarmType`` (line 3010) has no
  ``disabled``.
* 660.1-G-2: not addressed.
* 660.0-B-2: not addressed (the XTCE 1.2 schema has no ``disabled``).

tcs-xtce's reading: `ambiguous 14 in the manual
<tcs-xtce.html#reading-ambiguous-14>`__.

Differences between XTCE versions that bear on it: `1213-142
<xtce-version-differences.html#v1213-142>`__.
