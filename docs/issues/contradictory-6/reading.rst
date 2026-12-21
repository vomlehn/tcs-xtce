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
   where its 48 bits lie within the 64. Of the sizes
   it lays out, by default (``--resolve-open float-size:reject``) it
   refuses those the 1.3 schema's annotations on
   ``FloatEncodingSizeInBitsType`` say are "only valid" for other
   formats: a 16-bit ``IEEE754_1985`` (the default encoding) or ``TI``,
   an 80-bit ``IEEE754`` and a 128-bit ``IBM``; ``float-size:any-listed-size``
   takes them as the Element Description lists them. The Element
   Description's ancillary data changes nothing.
