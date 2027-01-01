.. _incomplete 41:

Incomplete 41: A matched container's own size in a union of containers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where a ``ContainerRefEntry`` includes an abstract container and more
than one of the containers derived from it match, the Element
Description includes them all "as a union" (4.3.4.8.5.2 c)), one laid
over the other from the same start, and defines the union as "a block
large enough to hold the largest EntryList among them" (5.5). That
gives the union's size through the derived containers' entries alone. A
derived container may also give its own size, through its
``BinaryEncoding``/``SizeInBits``, which the schema calls the number of
bits the container occupies on the stream, and which the Element
Description says affects a container's size (5.4.3). Where such a size
is larger than the container's entries, nothing says whether the union
takes it: the block is large enough to hold the largest ``EntryList``
whether or not it also holds that size. The point decides where the
union ends, and so where the entries after it are read. Whether XTCE's
documents agree on including the union at all is `contradictory 22`_.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.3, "ContainerSet", and
  6.1.2.3.1, "BaseContainer" (pp. 8-9), describe containers and their
  inheritance without abstract containers, unions or a container's
  size.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 472 to
  474), which may "provide the size (when it can't be derived)";
  ``ContainerBinaryDataEncodingType``'s ``SizeInBits`` (lines 3902 to
  3904), the "Number of bits this container occupies on the stream",
  used to "force" the container's bit length; nothing on unions.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 435 to
  437), with the same annotation, a ``BinaryDataEncodingType`` whose
  ``SizeInBits`` (lines 3702 to 3704) is the "Number of bits this value
  occupies on the stream"; nothing on unions.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 312 to
  314), with the same annotation, a ``BinaryDataEncodingType`` whose
  ``SizeInBits`` (line 2289) is unannotated; nothing on unions.
* 660.1-G-2: 4.3.4.8.5.2, "Dynamic Container Matching", item c), p.
  4-143: where several derived containers match, "all will be
  dynamically included as a union"; 5.5, "Dynamic Container Matching",
  p. 5-15: the union is "a block large enough to hold the largest
  EntryList among them", "one container overlays the other", with no
  word of a matched container's own ``SizeInBits``; 5.4.3, pp. 5-14 and
  5-15: "Container size is affected by inheritance and
  BinaryEncoding/SizeInBits".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Other implementations: Yamcs 5.14.2 includes every derived container
that matches, each read from the same bit, and goes on from the
furthest bit any of them reached
(``SequenceContainerProcessor.extract``); a derived container's own
``SizeInBits`` plays no part in where it goes on, so the union ends
where the furthest entries do. For a container that a
``ContainerRefEntry`` includes,
``SequenceEntryProcessor.extractContainerEntry`` moves on by the
``SizeInBits`` of the root of the included container's chain, where
that has one, under any reading of this point.

Settled where a matched container's size always holds its entries: the
schema's ``SizeInBits`` is the bits a container occupies (XTCE 1.3
schema, line 3904), and the schema is XTCE's normative part (XTCE 1.3,
clause 2, p. 1, and 6.3, p. 16), over the Element Description's sizing
of the union by its largest ``EntryList`` (5.5, p. 5-15). Open where the
entries may run past the size.

tcs-xtce's reading: `incomplete 41 in the manual
<tcs-xtce.html#reading-incomplete-41>`__, ``--resolve-open
union-size``, for a size its container's entries may run past, with the
resolutions ``reject``, the default, and ``declared-size``.
