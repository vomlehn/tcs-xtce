.. _undefined 84:

Undefined 84: A stream fed from two places
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A stream takes its bytes from the stream its ``StreamRef`` names, or from
a ``CustomStream`` whose ``decodedStreamRef`` names it, and a
``CustomStream`` from the stream its ``encodedStreamRef`` names. Nothing
stops two of these from naming one stream: a ``FixedFrameStream`` or
``VariableFrameStream`` with a ``StreamRef`` that a ``CustomStream`` also
decodes into, two ``CustomStream`` elements decoding into one stream, or a
``CustomStream`` that reads one stream and that another decodes into.
Nothing says how the bytes of the two sources would combine: in turn,
frame by frame, or in some other order.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  describes the kinds of stream, not how they connect.
* XTCE 1.3 schema: ``CustomStreamType`` (line 2941), its
  ``encodedStreamRef`` and ``decodedStreamRef`` (lines 2956 and 2957),
  and the ``StreamRef`` of ``FrameStreamType`` (line 2989), "a reference
  to a connecting stream - say a custom stream", with nothing on a
  stream that two of them name.
* XTCE 1.2 specification: the same, 6.1.2.5, p. 10.
* XTCE 1.2 schema: the same, ``encodedStreamRef`` and
  ``decodedStreamRef`` (lines 2813 and 2814), ``StreamRef`` (line 2846).
* XTCE 1.1 specification: the same, 7.1.2.5, "StreamSet", p. 12.
* XTCE 1.1 schema: the same, ``StreamRef`` (line 1679),
  ``encodedStreamRef`` and ``decodedStreamRef`` (lines 1791 and 1792).
* 660.1-G-2: not addressed; 4.3.6, "STREAMSET", p. 4-156, shows a stream
  with a ``ServiceRef``, nothing on streams that connect.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 84 in the manual
<tcs-xtce.html#reading-undefined-84>`__.
