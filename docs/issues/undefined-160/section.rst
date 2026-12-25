.. _undefined 160:

Undefined 160: Which entries a derived container's transform covers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container with a ``BaseContainer`` holds its base containers' entries
first and then its own. When its ``BinaryEncoding`` has a
``FromBinaryTransformAlgorithm`` or ``ToBinaryTransformAlgorithm``,
nothing says which entries the transform covers: only the container's
own, the inherited ones read as they stand on the wire, or the whole
container, inherited entries too. The same question arises for an
abstract container that a ``ContainerRefEntry`` includes and that others
derive from: the derived container whose criteria hold is matched after
the abstract one's entries (660.1-G-2, 5.5, p. 5-15), and nothing says
whether the abstract container's transform covers that one's entries as
well. It holds for a ``CommandContainer`` with a ``BaseContainer``, and
for one that extends its ``BaseMetaCommand``'s container without one, as
for telemetry. The point arises only where the container inherits at
least one entry its bases declare, or has derived containers matched
after it.

`Undefined 81`_ refuses transform algorithms in a command's base
containers, and is the counterpart of this point for the transforms of
bases. Where a base's ``ErrorDetectCorrect`` runs into a derived
container's transformed entries, the readings of this point lead to
existing ones: with the transform covering only the container's own
entries, the base's check runs into transformed data from outside it,
which is `undefined 74`_ where its field is in that data and `undefined
27`_ where it isn't; with the transform covering the whole container, the
check is inside it, which is `undefined 27`_. No new point arises.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.3.1, "BaseContainer", p.
  9, describes how a container extends another, and says nothing of a
  derived container's ``BinaryEncoding``.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472),
  whose annotation names custom processing among its uses and gives no
  span; it is a ``ContainerBinaryDataEncodingType`` (line 3892), with
  ``FromBinaryTransformAlgorithm`` and ``ToBinaryTransformAlgorithm``
  (lines 3907 and 3912), which say that a transform exists and not which
  entries it covers; ``BaseContainerType`` (line 442), nothing on it.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.3.1, p. 9.
* XTCE 1.2 schema: the same, ``ContainerType``'s ``BinaryEncoding`` (line
  435), a ``BinaryDataEncodingType`` (line 3695) with the transform
  algorithms (lines 3707 and 3712); ``BaseContainerType`` (line 405).
* XTCE 1.1 specification and schema: not addressed; ``BinaryEncoding``
  (line 312), a ``BinaryDataEncodingType`` (line 2282) with the transform
  algorithms (lines 2290 and 2295).
* 660.1-G-2: 4.3.4.9.5.2, "Inheritance Rules", p. 4-152, and its Table
  4-19, "Container Inheritance Rules", p. 4-153, which give rules for a
  derived container's size, under a ``SizeInContainer`` element the
  schema lacks, and for its ``EntryList`` (the base's entries first), and
  none for its transform algorithms; 4.4.5.2.3.4, "MetaCommand
  Inheritance", p. 4-164, applies the same rules to a
  ``CommandContainer``; 5.5, p. 5-15, matches the derived containers of
  an included abstract one.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 160 in the manual
<tcs-xtce.html#reading-undefined-160>`__.

Related: `undefined 27`_, what a check of a transformed container covers.

Text to add, for a committee proposal: the inheritance rules should say
whether a derived container's transform algorithms cover only its own
entries or the whole container, and whether an included abstract
container's cover the derived container matched after it. tcs-xtce
refuses such a transform by default; on request it applies one rule,
each container's transform covering its own entries, or, for a container
a ``ContainerRefEntry`` includes, the whole container, until the committee
settles it.
