.. _undefined 126:

Undefined 126: The prefix and suffix of zero
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat`` gives a prefix and a suffix for negative values and
for positive ones, and says of the positive ones that zero "is
considered to be specific to the implementation/platform": zero may
take them, or not. Nor does anything say whether negative zero, which a
float can hold, or a negative value shown as zero once its fraction is
rounded away, takes the negative ones, as ``-0``, or shows as zero.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``positiveSuffix`` and
  ``positivePrefix`` (lines 5423 and 5433), whose annotations leave zero
  to the implementation; its ``negativeSuffix`` and ``negativePrefix``
  (lines 5418 and 5428), which say nothing of zero.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (lines 5063, 5068, 5073 and 5078).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's prefixes and suffixes
  (lines 2791 to 2794), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 126 in the manual
<tcs-xtce.html#reading-undefined-126>`__.
