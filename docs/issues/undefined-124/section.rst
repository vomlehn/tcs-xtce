.. _undefined 124:

Undefined 124: The characters of a value shown by its ``NumberFormat``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat`` (see `incomplete 11`_) says which digits a value
shows, but not every character of its text:

* the character that separates the fraction from the integer part;
* the character between groups of integer digits that
  ``showThousandsGrouping`` asks for, how many digits a group has, which
  the schema leaves to the locale, and whether the zeros
  ``minimumIntegerDigits`` adds in front are grouped with the rest;
* how NaN and the infinities are written, and whether they take the
  prefixes and suffixes;
* whether the hexadecimal digits from 10 to 15 are upper or lower case;
* whether a value in a ``numberBase`` other than ``Decimal`` shows a
  mark of its base, such as ``0x``, beside its prefix.

Every value with a fraction, with more than three integer digits and
grouping, that isn't finite, or in another base reaches one of them.

Known and not built: grouping in a hexadecimal, octal or binary
``numberBase``, which tcs-xtce refuses as unsupported.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType`` (line 5389), which names no
  separator or other character beyond the prefixes and suffixes; its
  ``showThousandsGrouping`` (line 5438), whose separators "are specific
  to locale"; ``RadixType`` (line 5510), which names the bases alone.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``NumberFormatType`` (line 5034),
  ``showThousandsGrouping`` (line 5083), ``RadixType`` (line 5155).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element (line 2784), its
  attributes without annotation; ``RadixType`` (line 2887).
* 660.1-G-2: 4.3.2.4.4.6, "ToString Element", p. 4-86, which says only
  that it is used to print an integer.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 124 in the manual
<tcs-xtce.html#reading-undefined-124>`__.
