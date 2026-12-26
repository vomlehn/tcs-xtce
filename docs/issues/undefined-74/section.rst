.. _undefined 74:

Undefined 74: An outside check on a field in a transformed container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An error check's field may be in an included container that has
transform algorithms while the check, of the packet or of another
container, covers bits outside that container. Where those bits run into
the transformed container, nothing says whether the check covers its
bytes on the wire, which hold the field's own value once transformed, or
its bytes before the transform, nor in what order the check and the
transform are computed when encoding.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the check types' ``parameterRef``
  (``ChecksumType``, lines 2541 and 2543; ``CRCType``, lines 3970 and
  3972; ``ParityType``, lines 4216 and 4218; ``XORType``, lines 5718 and
  5720) names "the parameter that contains the value", in any container,
  and ``ContainerBinaryDataEncodingType`` (line 3892) gives a container
  its transforms (lines 3907 and 3912) with no word on checks of other
  containers.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the check types have no
  ``parameterRef``, and ``BinaryDataEncodingType`` (line 3695) has the
  transforms (lines 3707 and 3712).
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  p. 4-25: "The parity calculates from the location (reference,
  bitsFromReference) to the last bit of the item, not including the
  parity bit itself", with nothing on items transformed in between;
  4.3.4.8.5.1, "General" (of "ContainerRefEntry"), p. 4-143: "The
  container being referred to should be treated as a single unit with its
  addresses resolved first."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 74 in the manual
<tcs-xtce.html#reading-undefined-74>`__.
