.. _undefined 193:

Undefined 193: A variable frame stream's frame too long for its containers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A variable frame stream finds its frames between flags, and gives each
to its ``ContainerRef``'s container, or to the containers of its
``ServiceRef``, or to the stream a ``StreamRef`` feeds. It gives no
size of its own, so that the most a frame can hold is the size of the
largest container it holds. Nothing says what is done with a frame
between flags longer than that, as where a flag between two frames is
corrupted and the two are joined: whether the input is refused, the
frame left out, or its first bits, as many as that container has,
decoded. Yamcs 5.14.2 reads no ``StreamSet``, so offers no reading of
it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  only names the kinds of stream.
* XTCE 1.3 schema: ``VariableFrameStreamType`` (line 3111), whose
  annotation (line 3113) says only that its frames vary in length and
  are found by the flag; ``FrameStreamType`` (line 2974), whose
  ``ContainerRef`` (line 2982) is each frame's container and whose
  ``StreamRef`` (line 2989) names the stream its frames feed.
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``VariableFrameStreamType`` (line 2968,
  its annotation line 2970) and ``FrameStreamType`` (line 2831, its
  ``ContainerRef`` line 2839).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the
  kinds of stream.
* XTCE 1.1 schema: the same, ``VariableFrameStreamType`` (line 1739,
  its annotation line 1741) and ``FrameStreamType`` (line 1664, its
  ``ContainerRef`` line 1672).
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, gives no
  frames.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 29`_, what a stream's flag is and how bits are
inserted to keep it out of the frames, and `undefined 188`_, which
frames a fixed frame stream gives.

tcs-xtce's reading: `undefined 193 in the manual
<tcs-xtce.html#reading-undefined-193>`__.
