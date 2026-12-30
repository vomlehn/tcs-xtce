.. _undefined 187:

Undefined 187: A ``CustomStream``'s line code and inversion
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CustomStreamType`` extends ``PCMStreamType``, so a ``CustomStream``
has a ``pcmType`` (``NRZL`` by default) and an ``inverted`` (``false``
by default), as a frame stream does. It also has an
``EncodingAlgorithm`` and a ``DecodingAlgorithm``, external algorithms
for "some level of custom processing (e.g. convolutional, encryption,
compression)", between its ``encodedStreamRef`` and its
``decodedStreamRef``. Nothing says whether the line code and the
inversion describe the encoded stream, decoded from the levels and
inverted before the ``DecodingAlgorithm`` is given it, or the decoded
stream, which the ``DecodingAlgorithm`` gives and which is decoded from
levels after it, nor whether either applies at all where the stream
the ``CustomStream`` feeds has a ``pcmType`` and ``inverted`` of its
own. The defaults pass the bits on as they are, so the point arises
only for another ``pcmType`` or ``inverted="true"``.
Yamcs 5.14.2 reads no ``StreamSet``, so offers no reading of it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  only names the kinds of stream.
* XTCE 1.3 schema: ``CustomStreamType`` (line 2941), its annotation
  (line 2943): "A stream type where some level of custom processing
  (e.g. convolutional, encryption, compression) is performed", its
  ``EncodingAlgorithm`` (line 2949) and ``DecodingAlgorithm`` (line
  2950); ``PCMStreamType`` (line 3032), which it extends, its
  ``pcmType`` (line 3039) and ``inverted`` (line 3040), neither with an
  annotation.
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``CustomStreamType`` (line 2798, its
  annotation line 2800, ``EncodingAlgorithm`` line 2806,
  ``DecodingAlgorithm`` line 2807) and ``PCMStreamType`` (line 2889;
  ``pcmType``, line 2896; ``inverted``, line 2897).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the
  kinds of stream.
* XTCE 1.1 schema: the same, ``CustomStreamType`` (line 1776, its
  ``EncodingAlgorithm`` line 1784 and ``DecodingAlgorithm`` line 1785)
  and ``PCMStreamType`` (line 1796; ``pcmType``, line 1803;
  ``inverted``, line 1815).
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, has no
  ``CustomStream``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 29`_, what a stream's settings mean, among them
what ``inverted`` inverts in a frame stream.

tcs-xtce's reading: `undefined 187 in the manual
<tcs-xtce.html#reading-undefined-187>`__.
