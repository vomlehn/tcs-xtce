.. _undefined 30:

Undefined 30: Transforms on data that isn't whole bytes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Transform algorithms convert binary data, but nothing says how one takes
data that doesn't fill whole bytes, or doesn't start on a byte boundary;
nor whether one takes the bytes of ``leastSignificantBitFirst`` binary
data as sent or with each byte's bits reversed; nor how many bytes on
the wire a transformed container without a ``SizeInBits`` takes when it
is included or repeated.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``ContainerBinaryDataEncodingType``'s
  ``FromBinaryTransformAlgorithm`` and ``ToBinaryTransformAlgorithm`` (lines
  3907 and 3912) and ``BinaryDataEncodingType``'s (lines 3868 and 3873) say
  only "Used to convert binary data to an application data type".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``BinaryDataEncodingType``'s transform
  algorithms (lines 3707 and 3712), the same annotation.
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 61,
  the same annotation.
* XTCE 1.1 schema: not addressed; ``BinaryDataEncodingType``'s transform
  algorithms (lines 2290 and 2295).
* 660.1-G-2: not addressed; 4.3.2.2.5.8.2, "From/ToBinaryTransformAlgorithm",
  p. 4-37: "custom algorithms used to describe the conversion from a binary
  format to the destination format"; 4.3.4.7, "BinaryEncoding Element",
  p. 4-137: a container's ``BinaryEncoding`` is "used to explicitly set
  the size of the container", without saying it must when there is a
  transform.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 30 in the manual
<tcs-xtce.html#reading-undefined-30>`__.
