.. _undefined 88:

Undefined 88: A checksum field as an algorithm's input
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The ``InputSet`` of a ``Checksum``'s ``InputAlgorithm``, or of a type's
or a container's ``FromBinaryTransformAlgorithm`` and
``ToBinaryTransformAlgorithm``, may name a checksum field of the packet:
the parameter a ``Checksum``, ``CRC``, ``Parity`` or ``XOR`` puts its
check in. Decoding has the field's value, as received, when the
algorithm runs; encoding computes it only once the packet is written,
after the algorithm has run. Nothing says whether the input is the
checksum received or the one about to be computed, nor what it is when
encoding.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.3, "InputAlgorithm",
  p. 11: "These inputs may be named Parameter Instances or constants",
  nothing on a checksum field.
* XTCE 1.3 schema: ``InputAlgorithmType`` (line 2586), its ``InputSet``
  (line 2593): "the list of parameters that should be made available as
  input arguments to the algorithm"; ``ChecksumType``'s
  ``InputAlgorithm`` (lines 2493 and 2495), "Assumed to return the
  computed checksum", and its ``parameterRef`` (lines 2541 and 2543),
  "the parameter that contains the value of this computed checksum ...
  verify (telemetry) or create (telecommand)"; the transforms of a
  parameter type's encoding (lines 3868 and 3873) and of a container
  (lines 3907 and 3912), with nothing on a checksum field as an input.
* XTCE 1.2 specification: the same, 6.1.2.6.3, "InputAlgorithm", p. 11.
* XTCE 1.2 schema: the same, ``InputAlgorithmType`` (line 2451), its
  ``InputSet`` (line 2458); ``ChecksumType`` (line 2378), its
  ``InputAlgorithm`` (lines 2383 and 2385), "Assumed to return the
  computed checksum", without a ``parameterRef``; transforms (lines 3707
  and 3712).
* XTCE 1.1 specification: the same, 7.1.2.6.3, "InputAlgorithm", p. 13.
* XTCE 1.1 schema: the same, ``InputAlgorithmType`` (line 1484), its
  ``InputSet`` (line 1491); transforms (lines 2290 and 2295).
* 660.1-G-2: not addressed; 9.3.2.2, "The Parameters", p. 9-6: "The
  CheckSum is calculated by the system and inserted into the
  EntryList", nothing on it as an input.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 88 in the manual
<tcs-xtce.html#reading-undefined-88>`__.
