.. _contradictory 73:

Contradictory 73: A fixed string with neither a terminator nor a size tag
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A string whose ``SizeInBits`` has only ``Fixed``, with no
``TerminationChar`` and no ``LeadingSize``, is the whole of its field to
the Element Description: "If no other elements are set, then this is the
specific size of the string." The schema's annotation on the optional
``TerminationChar`` says its value, null (``00``), "is the default", and
the element is declared with ``default="00"``, which reads as such a
string ending at its first zero byte within the field. (An XML Schema
default applies only to an element that is present and empty, so the
declaration alone doesn't settle it; the annotation does say it is the
default.)

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, says only "the size in bits or variable size determined by either
  a termination character, or a leading size parameter".
* XTCE 1.3 schema: ``SizeInBitsType`` (line 4222): ``TerminationChar``
  (line 4238), ``default="00" minOccurs="0"``, with the annotation "For C
  and most strings, this is null (00), which is the default."
* XTCE 1.2 specification: not addressed, as XTCE 1.3, p. 7.
* XTCE 1.2 schema: ``SizeInBitsType`` (line 3969): ``TerminationChar``
  (line 3985), the same.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``SizeInBits`` (line 2249) is a
  choice of ``Fixed``, ``TerminationChar`` (line 2253, with no default)
  and ``LeadingSize``, so a ``Fixed`` string has no terminator.
* 660.1-G-2: 4.3.2.2.5.5.4, "SizeInBits/Fixed/FixedValue Element", p.
  4-28: "If no other elements are set, then this is the specific size of
  the string."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 73 in the manual
<tcs-xtce.html#reading-contradictory-73>`__.

Differences between XTCE versions that bear on it: `1112-206
<xtce-version-differences.html#v1112-206>`__, `1213-053
<xtce-version-differences.html#v1213-053>`__.
