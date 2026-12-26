.. _incomplete 16:

Incomplete 16: The size of a two's complement without an integer encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Under a reading of `incomplete 11`_ that shows a negative value in
another base as its two's complement, a type held in an integer encoding
without a calibrator takes it at the encoding's size. Nothing gives the
size for a type whose value is calibrated, a float type, or a number
held as text: the type's own ``sizeInBits``, the encoding's, or none.

Locations: those of `incomplete 11`_; the integer and float types'
``sizeInBits`` (XTCE 1.3 schema, ``IntegerDataType`` and
``FloatDataType``).

tcs-xtce's reading: `incomplete 16 in the manual
<tcs-xtce.html#reading-incomplete-16>`__.
