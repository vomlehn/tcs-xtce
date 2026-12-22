.. _ambiguous 103:

Ambiguous 103: The fraction digits without ``maximumFractionDigits``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where a ``NumberFormat`` has no ``maximumFractionDigits``, the schema
says there is no upper bound, "such that all requires digits are used to
fully characterize the value". A float held as a binary double has two
sets of digits that do so: its exact value, every digit of its binary
fraction (0.1 is 0.1000000000000000055511151231257827021181583404541015625),
and the fewest decimal digits that read back as the same double (0.1).
Either can be read as "all required digits". A value of a 32-bit float
has fewest digits of its own as well (0.1), apart from those of the
double that holds it (0.10000000149011612).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``maximumFractionDigits``
  (line 5403), its annotation quoted above (line 5405).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (line 5048).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's
  ``maximumFractionDigits`` (line 2788), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 103 in the manual
<tcs-xtce.html#reading-ambiguous-103>`__.
