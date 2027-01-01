6. .. _reading-contradictory-6:

   **Float formats and sizes** (`contradictory 6`_). tcs-xtce lays out
   ``IEEE754_1985`` and ``IEEE754`` alike of 16, 32, 64, 80 (x87's) or 128
   bits, ``MILSTD_1750A`` of 32 or 48, ``DEC`` of 32 (F_floating) or 64
   (D_floating), ``IBM`` of 32, 64 or 128 and ``TI`` of 16, 32 or 40, all
   sizes the Element Description lists for every format (4.3.2.2.5.7.1).
   A format with another of those sizes, such as a 16-bit
   ``MILSTD_1750A``, a 48-bit ``DEC``, a 64-bit ``TI`` or a 40-bit
   ``IEEE754``, is refused as unsupported (``--resolve-open
   float-format-size:reject``, its only resolution), whatever the other
   options: no reasonable reading exists, as none of XTCE's documents
   lays it out. That holds for a 64-bit ``MILSTD_1750A`` too, though the
   Element Description says "Setting the value to 'non-32' is a workaround
   for the MIL-1750A 48 bits" (4.3.2.2.5.7.3, p. 4-36), which could be
   read as a 48-bit value described as a 64-bit field: no document says
   where its 48 bits lie within the 64. Of the sizes it lays out, it
   refuses as invalid those the 1.3 schema's annotations on
   ``FloatEncodingSizeInBitsType`` say are "only valid" for other
   formats: a 16-bit ``IEEE754_1985`` (the default encoding) or ``TI``,
   an 80-bit ``IEEE754`` and a 128-bit ``IBM``. The Element
   Description's ancillary data changes nothing.

   Why no option for those four: the schema has a float's size checked
   against its format, in an ``appinfo`` rule, "Verify the number of
   bits for encoding is valid for the encoding method" (XTCE 1.3 schema,
   ``FloatDataEncodingType``'s ``sizeInBits``, line 4072), which the XTCE
   1.3 specification makes part of what a valid document is (6.3, p.
   16), and its notes on each size name the formats it is valid for
   (lines 4087 to 4117). The Element Description conflicts with it: it
   leaves it to the implementation to decide which pairs are legal
   (660.1-G-2, 4.3.2.2.5.7.1, p. 4-34). tcs-xtce follows the schema: the
   XTCE 1.3 specification makes the schema its normative part (clause 2,
   p. 1, and 6.3, p. 16), and 660.1-G-2 is an Informational Report.
   Earlier versions had a ``--resolve-open`` option for them,
   ``float-size``, whose reading ``any-listed-size`` took them, laid out
   as tcs-xtce lays out their format at that size; it is gone.
