.. _incomplete 36:

Incomplete 36: Entries that run past a container's ``SizeInBits``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``BinaryEncoding``/``SizeInBits`` gives the container's
size, and its entries give a size of their own, the bits from its start
to the furthest bit they reach. The Element Description says that where
both are given "the two values should match", and says no more. Where
the entries take fewer bits than the size, the rest is padding, as
`ambiguous 9`_'s reading and `undefined 6`_ take it. Where they take
more, nothing says what the packet is: an error, found when the
container is read or only in a packet whose entries do run past the
size; or a container as long as its entries, the size only the least it
takes. The point arises wherever entries vary in size, or the size
comes from a value (a ``DynamicValue``), since the two then match in
some packets and not in others. XTCE 1.2 makes it common: its container
``BinaryEncoding`` requires a ``SizeInBits``, and only through a
``BinaryEncoding`` can a container have an ``ErrorDetectCorrect``
check, so every container with a check states a size, whether or not
its entries always fit.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472);
  ``ContainerBinaryDataEncodingType`` (line 3892), its optional
  ``SizeInBits`` (line 3902), whose annotation says it "is only needed to
  "force" the bit length of the container to be a fixed value"; nothing
  on entries that take more.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (line 435) is
  a ``BinaryDataEncodingType`` (line 3695), whose ``SizeInBits`` (line
  3702) is required and is the "Number of bits this value occupies on
  the stream being encoded/decoded"; its ``ErrorDetectCorrect`` comes
  from ``DataEncodingType`` (line 3757).
* 660.1-G-2: 4.3.4.7, "BinaryEncoding Element", p. 4-137: it is "used to
  explicitly set the size of the container", and its note 3 says the
  size may be easier to derive from the entries' bit lengths; 4.3.4.8.2,
  "EntryList Entry Pattern", p. 4-141, item c): the size the entries
  give and ``SizeInBits`` "should match".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Other implementations: Yamcs 5.14.2 neither refuses nor fails. Its
``SequenceContainerProcessor.extract`` leaves a packet ending at the
furthest bit its entries reach, whatever its size; for a container that
a ``ContainerRefEntry`` includes,
``SequenceEntryProcessor.extractContainerEntry`` puts the next entry
the ``SizeInBits`` of the root of the included container's chain after
its start, wherever its entries ended, so entries that ran past the
size are read and the entries after them read from bits inside them.

tcs-xtce's reading: `incomplete 36 in the manual
<tcs-xtce.html#reading-incomplete-36>`__, ``--resolve-open
size-overrun``, with the resolutions ``reject``, the default,
``runtime-error`` and ``entries-win``.
