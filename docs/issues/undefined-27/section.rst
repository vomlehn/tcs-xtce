.. _undefined 27:

Undefined 27: Checks on a transformed container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``BinaryEncoding`` may carry both an error check, applied to
"all or part of this container", and transform algorithms that convert its
binary data, but nothing says which side of the transform the check
covers: the bytes before it or after it. The same holds for a check of a
container included in a transformed one, and for each copy of a
repeated transformed container. It arises too where a base container's
check, whose field is in the base, runs into the entries of a derived
container that the derived container's transform algorithms cover on
their own (`undefined 160`_): the check runs over bytes as sent and bytes
transformed, and nothing says which form of the transformed ones it
covers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerBinaryDataEncodingType`` (line 3892): its
  ``ErrorDetectCorrect`` (line 3897) and its ``FromBinaryTransformAlgorithm``
  and ``ToBinaryTransformAlgorithm`` (lines 3907 and 3912, annotations 3909
  and 3914): "Used to convert binary data to an application data type";
  ``ErrorDetectCorrectType`` (line 4820), the annotations of its elements
  (lines 4827, 4832, 4837 and 4842): "applied to all or part of this
  container definition".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 435 and
  437): "May be used to indicate error detection and correction, ... or
  perform some custom processing"; it is a ``BinaryDataEncodingType`` (line
  3695), with ``ErrorDetectCorrect`` from ``DataEncodingType`` (line 3757)
  and the transform algorithms (lines 3707 and 3712).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 25: the container's
  ``BinaryEncoding`` "May be used to indicate error detection and
  correction"; p. 61: the transform algorithms.
* XTCE 1.1 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 312 and
  314), the same annotation; a ``BinaryDataEncodingType`` (line 2282), with
  ``ErrorDetectCorrect`` from ``DataEncodingType`` (line 2152) and the
  transform algorithms (lines 2290 and 2295).
* 660.1-G-2: 4.3.4.7, "BinaryEncoding Element", p. 4-137: it "may be used to
  indicate error detection and correction, change byte order, provide the
  size, or perform some custom processing", without an order; 4.3.2.2.5.3,
  "ErrorDetectCorrect Element", p. 4-24: the checks "may be used during
  the transmission of information on the link", which suggests the bytes
  on the wire without saying so.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 27 in the manual
<tcs-xtce.html#reading-undefined-27>`__.
