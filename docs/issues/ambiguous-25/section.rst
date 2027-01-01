.. _ambiguous 25:

Ambiguous 25: What a float type's ``sizeInBits`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FloatParameterType`` or ``FloatArgumentType`` has a ``sizeInBits``
of its own, 32, 64 or 128, and 32 where the document leaves it out,
apart from its encoding's size. The schema calls it a hint about the
size of the engineering value an implementation holds, and asks a
tolerant one to hold every value the type can have: read so, the
encoding, or the calibrator, decides, and the size can be passed over.
The Element Description calls it the size the value is held in, which
should be at least what the encoding needs: read so, the size is real.
The readings differ wherever the size is narrower than what the
type may have to hold. A 32-bit type with a 64-bit float encoding keeps
1e300 under the first, and can't hold it under the second; with a
32-bit integer encoding it keeps every integer under the first, and
under the second only those a 32-bit float holds exactly, up to 2 to
the 24th; a calibrator can give a value beyond any float narrower than
a double. The Element Description's own table gives the default 32 to
an integer encoding of any size.

Read closely, the sources don't disagree: the Element Description's
"should match or exceed" is a recommendation to a document's author, and
it never says that a narrower size rounds or refuses a value, while the
specification and the schema say that the size is a hint and that an
implementation may hold values in larger formats.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 8: a type's
  attributes, ``sizeInBits`` among them, "provide hints on the
  precision required to store the data", and a ground system may hold
  values in larger formats of its own; nothing on a size narrower than
  the encoding.
* XTCE 1.3 schema: ``FloatDataType`` (line 3550), its ``sizeInBits``
  (line 3584), 32 by default, annotated as an "Optional hint" about
  "the engineering/calibrated data type to use internally", and as large
  as every value needs in "A tolerant implementation";
  ``ArgumentFloatDataType`` (line 3524), its ``sizeInBits`` (line 3542),
  the same; ``FloatSizeInBitsType`` (line 4132), 32, 64 or 128.
* XTCE 1.2 specification: 6.1.2.1, p. 8, as in 1.3.
* XTCE 1.2 schema: the same, ``FloatDataType`` (line 3397) and its
  ``sizeInBits`` (line 3431); ``ArgumentFloatDataType`` (line 3371) and
  its ``sizeInBits`` (line 3389); ``FloatSizeInBitsType`` (line 3896).
* XTCE 1.1 specification: not addressed; Figure 7.3, "ParameterTypeSet",
  p. 8, shows the attribute and its default, 32.
* XTCE 1.1 schema: ``FloatDataType`` (line 2035), its ``sizeInBits``
  (line 2053), 32, 64 or 128, 32 by default, without an annotation.
* 660.1-G-2: 4.3.2.4.6.3, "sizeInBits Attribute", p. 4-95: the size is
  the precision of a calibrator's output, and the destination "should
  match or exceed the precision needed by the encoding", so that with a
  32-bit encoding the type's size "should be at least 32 bits"; Table
  4-17, "Settings for Calibrated FloatParameterType", p. 4-119, pairs
  each float encoding with a size at least its precision; Table 4-18,
  "Settings for Calibrated FloatParameterType from Integer", p. 4-120,
  gives the default 32 to an integer encoding of any size.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 25 in the manual
<tcs-xtce.html#reading-ambiguous-25>`__.

Why no option: the specification and the schema make the size a hint, and
the Element Description gives authors a recommendation without saying that
a narrower size changes a value, so tcs-xtce takes the value the encoding and
calibrator give, whatever the size.
