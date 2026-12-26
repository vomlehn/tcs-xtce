.. _undefined 85:

Undefined 85: An algorithm's input decoded after the algorithm runs
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The ``InputSet`` of an algorithm that works on the bytes of a packet or a
stream may name a parameter: a ``Checksum``'s ``InputAlgorithm``, a
type's or a container's ``FromBinaryTransformAlgorithm`` and
``ToBinaryTransformAlgorithm``, an ``AutoInvert``'s ``InvertAlgorithm``
and a ``CustomStream``'s ``DecodingAlgorithm``. Such an algorithm runs
at a set point: a transform as the bytes it transforms are decoded, and
a stream's algorithms before the packets the stream carries are. A
``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` is such an
input too: the calibrator runs as the value it calibrates is decoded. A
parameter decoded after that point, later in the packet or in a packet
the stream carries, has no value yet when the algorithm runs, and
nothing says what the input is then: an earlier packet's value, none, or
a refusal.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.3, "InputAlgorithm",
  p. 11: "These inputs may be named Parameter Instances or constants",
  nothing on when they are read.
* XTCE 1.3 schema: ``InputAlgorithmType`` (line 2586), its ``InputSet``
  (line 2593): "the list of parameters that should be made available as
  input arguments to the algorithm"; used by ``ChecksumType``'s
  ``InputAlgorithm`` (line 2493), the ``FromBinaryTransformAlgorithm``
  and ``ToBinaryTransformAlgorithm`` of a parameter type's encoding
  (lines 3868 and 3873) and of a container (lines 3907 and 3912), an
  ``AutoInvert``'s ``InvertAlgorithm`` (line 2937), and a
  ``CustomStream``'s ``DecodingAlgorithm`` (line 2950), with nothing on
  an input decoded after the algorithm runs; ``MathOperationCalibratorType``
  (line 2849), its ``ParameterInstanceRefOperand`` (lines 2874 and 2876),
  "the last received/assigned value of any Parameter", with nothing on
  one decoded after the value calibrated.
* XTCE 1.2 specification: the same, 6.1.2.6.3, "InputAlgorithm", p. 11.
* XTCE 1.2 schema: the same, ``InputAlgorithmType`` (line 2451), its
  ``InputSet`` (line 2458); ``InputAlgorithm`` (line 2383), transforms
  (lines 3707 and 3712), ``InvertAlgorithm`` (line 2794),
  ``DecodingAlgorithm`` (line 2807).
* XTCE 1.1 specification: the same, 7.1.2.6.3, "InputAlgorithm", p. 13.
* XTCE 1.1 schema: the same, ``InputAlgorithmType`` (line 1484), its
  ``InputSet`` (line 1491); transforms (lines 2290 and 2295),
  ``DecodingAlgorithm`` (line 1785), ``InvertAlgorithm`` (line 1850).
* 660.1-G-2: not addressed; 3.4.3.5, pp. 3-13 to 3-15, 4.3.2.2.5.8.2,
  p. 4-37, and 4.3.2.4.5.3.3, p. 4-90, describe the inputs, not when
  they are read.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 85 in the manual
<tcs-xtce.html#reading-undefined-85>`__.
