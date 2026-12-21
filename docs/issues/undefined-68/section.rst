.. _undefined 68:

Undefined 68: What ``lastEntryForThisArrayInstance`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A command container's ``ArrayArgumentRefEntry`` and
``ArrayParameterRefEntry`` may say ``lastEntryForThisArrayInstance``,
a boolean whose default is false, but nothing says what it does. Its
name suggests that an array's elements may be spread over several
entries, this one the last, but nothing says how the entries before it
divide the array, whether it changes how the entry is encoded, or what
follows from it being false.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentArrayArgumentRefEntryType``'s
  ``lastEntryForThisArrayInstance`` (line 286) and
  ``ArgumentArrayParameterRefEntryType``'s (line 307), each
  ``type="boolean" default="false"``, with no annotation.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 249 and 270.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: on ``ArrayParameterRefEntryType`` (line 572), which
  both containers' and commands' array entries use, with no annotation.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 68 in the manual
<tcs-xtce.html#reading-undefined-68>`__.

Differences between XTCE versions that bear on it: `1112-397
<xtce-version-differences.html#v1112-397>`__.
