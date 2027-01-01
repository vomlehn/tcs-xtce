.. _undefined 52:

Undefined 52: A negative binary size
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A binary encoding's ``SizeInBits`` is the "Number of bits this value
occupies on the stream", and its ``FixedValue`` may be any ``long``, so
the schema allows a negative size, which no number of bits can be. XTCE
gives it no meaning. Yamcs 5.14.2 encodes data of size ``-1`` as all
the bytes of the value, and decodes it as whatever a
``FromBinaryTransformAlgorithm`` that decodes it takes, or, without
one, as no bytes (see `Extensions to XTCE in other implementations
<xtce-extensions.html>`__).

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, ParameterTypeSet, p. 7:
  "BinaryDataEncoding: specifies the bit order, the size in bits, and two
  algorithms to convert to and from the endcode value".
* XTCE 1.3 schema: ``BinaryDataEncodingType`` (line 3856), its
  ``SizeInBits`` (line 3863), ``type="xtce:IntegerValueType"``, its
  annotation (line 3865): "Number of bits this value occupies on the
  stream being encoded/decoded."; the same in
  ``ArgumentBinaryDataEncodingType`` (lines 3830 and 3837);
  ``IntegerValueType`` (line 4923), whose ``FixedValue`` (line 4928) is
  ``long``.
* XTCE 1.2 specification: not addressed; 6.1.2.1, ParameterTypeSet, p. 7,
  the same words.
* XTCE 1.2 schema: the same: ``BinaryDataEncodingType`` (line 3695), its
  ``SizeInBits`` (line 3702) and annotation (line 3704);
  ``ArgumentBinaryDataEncodingType`` (lines 3669 and 3676);
  ``IntegerValueType`` (line 4627), ``FixedValue`` (line 4632) ``long``.
* XTCE 1.1 specification: not addressed; 7.1.2.1, ParameterTypeSet, p. 9,
  the same words.
* XTCE 1.1 schema: ``BinaryDataEncodingType`` (line 2282), its
  ``SizeInBits`` (line 2289) of ``IntegerValueType`` (line 2605), whose
  ``FixedValue`` (line 2610) is ``FixedIntegerValueType`` (line 2546), a
  union including ``integer``.
* 660.1-G-2: not addressed; 4.3.2.2.5.8, BinaryDataEncoding Element,
  pp. 4-36 and 4-37, says nothing of its size.
* 660.0-B-2: not addressed; 6.1.2.1, ParameterTypeSet, p. 17, the same
  words as XTCE 1.2's; and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 52 in the manual
<tcs-xtce.html#reading-undefined-52>`__.
