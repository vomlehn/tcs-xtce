.. _incomplete 23:

Incomplete 23: The words of little-endian CRC data
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

One of the two readings of ``reflectData="true"`` (`ambiguous 11`_) takes
it as XTCE 1.3's annotation of the attribute describes it: the CRC's
input data is little-endian. A byte order is the order of the bytes
within a word, so this reading needs the size of the words the data is
cut into, and XTCE never gives one: not the CRC's ``width``, not the size
of the fields the CRC covers, not one word of all the data. Two further
points follow from the word size and are left open too:

* what is done with bits at the end of the data that don't fill a word,
  which happens whenever the data covered isn't a whole number of words
  (such as 3 bytes under 16-bit words), and whenever it isn't a whole
  number of bytes;
* how the CRC's ``direction``, "The direction to perform the CRC
  calculation", goes with the byte order. `Undefined 51`_ is how
  ``direction`` goes with ``reflectData`` read as a reflection of bits;
  under this reading ``reflectData`` reflects no bits, and nothing says
  whether the direction applies to the bytes as they come or as they are
  put in order.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919); ``reflectData`` (line 3945),
  its annotation (line 3947): "Endianness of the input data, true=little,
  false=big."; ``width`` (line 3940), the bits of the shift register,
  "not necessarily the number of bits of the parameter holding the
  value"; ``direction`` (line 3955), its annotation (line 3957), as
  quoted. None gives a size of the words of the input data.
* XTCE 1.2 specification and schema: not addressed; ``reflectData``
  (line 3747) has no annotation, and the type's (lines 3732 to 3738)
  speaks of reversing bit order only.
* XTCE 1.1 specification and schema: not addressed; the 1.1 ``CRC``
  (schema line 2525) has no ``reflectData``.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  p. 4-25, leaves "Other CRC details" to ``AncillaryData``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 23 in the manual
<tcs-xtce.html#reading-incomplete-23>`__.

Under ``--resolve-open data-reflect:little-endian``, three settings give
a choice of readings: ``data-reflect-word`` for the size of the words,
``data-reflect-tail`` for the bits left over, and
``data-reflect-direction`` for a ``direction``.
