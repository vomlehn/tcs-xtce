.. _undefined 83:

Undefined 83: A checksum field split into segments
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An error check names the parameter that holds its value, and the field
may be split into ``ParameterSegmentRefEntry`` segments, each a part of
the value in its own place in the container. A check with
``reference="start"`` covers bits up to its field (`undefined 25`_), but
with segments the field has several places: nothing says which of them
the covered bits run up to, nor whether segments among the covered bits
are covered too, nor when such a value is computed and written. It is
kin to undefined 25, the bits a check covers.

Locations:

* XTCE 1.3 specification: 6.1.2.3, "ContainerSet", p. 9: an entry list
  holds "raw parameters, parameter segments, stream segments, other
  containers, or container segments", with nothing on a check field so
  split.
* XTCE 1.3 schema: ``ParameterSegmentRefEntryType`` (lines 629 and 631):
  "the entire parameter value must be assembled from other parameter
  segments"; the ``parameterRef`` of ``ChecksumType`` (lines 2541 and
  2543): "Reference to the parameter that contains the value of this
  computed checksum", and of ``CRCType`` (line 3970), ``ParityType``
  (line 4216) and ``XORType`` (line 5718), with nothing on a field in
  segments.
* XTCE 1.2 specification: the same, 6.1.2.3, p. 9.
* XTCE 1.2 schema: ``ParameterSegmentRefEntryType`` (lines 592 and 594),
  the same text; ``ChecksumType`` (line 2378), ``CRCType`` (line 3730)
  and ``ParityType`` (line 3961) have no ``parameterRef``.
* XTCE 1.1 specification: the same, 7.1.2.3, "ContainerSet", p. 10.
* XTCE 1.1 schema: ``ParameterSegmentRefEntryType`` (lines 478 and 480),
  the same text; ``ErrorDetectCorrectType`` (line 2496) names no field.
* 660.1-G-2: 4.3.4.8.4, "ParameterSegmentRefEntry", pp. 4-141 and 4-142:
  "The segmented version of ParameterRefEntry is used to define the
  segment's width", with nothing on a check field; 4.3.2.2.5.3,
  "ErrorDetectCorrect Element", p. 4-25: the parity runs "to the last bit
  of the item, not including the parity bit itself".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 83 in the manual
<tcs-xtce.html#reading-undefined-83>`__.
