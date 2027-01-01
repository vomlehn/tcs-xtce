.. _undefined 31:

Undefined 31: Checksums repeated, compared or assigned
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A checksum field's value is computed from the container, but nothing says
what a repeated one covers (one in a ``RepeatEntry``, or in a repeated
container), nor what a restriction criterion or an argument assignment
means on a value that the packet computes.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the ``parameterRef`` of ``ChecksumType``
  (lines 2541 and 2543), ``CRCType`` (lines 3970 and 3972), ``ParityType``
  (lines 4216 and 4218) and ``XORType`` (lines 5718 and 5720): "Reference
  to the parameter that contains the value of ... based on this container",
  with nothing on repeats, criteria or assignments; with the Element
  Description's 4.3.4.8.5.1 below, "based on this container" settles a
  check in a repeated container (see the reading).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the check types have no ``parameterRef``.
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: not addressed; 9.3.2.2, "The Parameters", p. 9-6: "The
  CheckSum is calculated by the system and inserted into the EntryList";
  5.3.4, "IncludeCondition", p. 5-8, includes a ``CheckSum`` parameter only
  when a flag is set; 4.3.4.8.10.3.1, "General" (of "RepeatEntry"),
  p. 4-148: repeats are "samples of the same memory location over time",
  which a computed check is not; 4.3.4.8.5.1, "General" (of
  "ContainerRefEntry"), p. 4-143: a ``RepeatEntry`` on a
  ``ContainerRefEntry`` is "treated against the entire container being
  inserted", without saying whether its check is then of each copy or of
  all of them; 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25: a
  parity bit's range runs "to the last bit of the item", without saying
  what the item is for a copy.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 31 in the manual
<tcs-xtce.html#reading-undefined-31>`__.
