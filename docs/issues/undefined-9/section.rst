.. _undefined 9:

Undefined 9: A value outside any container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE describes how a value is encoded only as an entry of a container,
from the container's start. It has nothing for encoding or decoding one
value on its own: where it starts, or what pads it to whole octets.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the nearest is ``DataEncodingType``
  (lines 3976 and 3978): "Describes how a particular piece of data is sent
  or received from some non-native, off-platform device".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``DataEncodingType`` (line 3752), the
  same annotation.
* XTCE 1.1 specification and schema: not addressed; ``DataEncodingType``
  (line 2147; Annex A, p. 60), the same annotation.
* 660.1-G-2: not addressed.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 9 in the manual
<tcs-xtce.html#reading-undefined-9>`__.

Why no option: how a value is encoded alone is tcs-xtce's API contract, not a
reading of XTCE, which has no notion of encoding a value on its own, so no
document can rely on it.
