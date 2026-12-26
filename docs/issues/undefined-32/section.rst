.. _undefined 32:

Undefined 32: A check in a transformed container that covers bytes after it
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Nothing says where an error check in a transformed container stops when it
covers bytes after it and the container's size varies, as what follows it
is the transform's output. Where its bits start after the container,
nothing says where they start either, as that depends on the size of the
container on the wire, known only once it is transformed.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the ``reference`` attributes of the check
  types (lines 2504, 3965, 4211 and 5713) give "the end of the container"
  as a start, and ``ContainerBinaryDataEncodingType`` (line 3892) holds the
  check (line 3897) and the transforms (lines 3907 and 3912) together.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``BinaryDataEncodingType`` (line 3695).
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  p. 4-25, gives ``reference="end"`` as "the last bit in the stream of the
  item", without saying which stream that is when the item is
  transformed.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 32 in the manual
<tcs-xtce.html#reading-undefined-32>`__.
