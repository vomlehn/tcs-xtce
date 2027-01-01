.. _undefined 159:

Undefined 159: What a derived container's own check covers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container with a ``BaseContainer`` holds its base containers' entries
first and then its own. When its ``BinaryEncoding`` has an
``ErrorDetectCorrect`` check and no transform algorithms of its own,
nothing says which bytes the check covers: the whole packet from its
start, inherited entries too; or, for a container a ``ContainerRefEntry``
includes, the whole container from its start; or only the bytes of the
container's own entries. The same holds for a ``CommandContainer`` with a
``BaseContainer``, and for one that extends its ``BaseMetaCommand``'s
container without one. The point arises only where the container inherits
at least one entry its bases declare.

`Undefined 25`_ is where a check's bits stop, which this point leaves
alone; `undefined 81`_ refuses a check in a command's base containers,
which a command extends or includes, and is the counterpart of this point
for the checks of bases. A derived container with transform algorithms of
its own is `undefined 160`_ instead, its checks then being those of the
transformed data (`undefined 27`_).

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.3.1, "BaseContainer", p.
  9, describes how a container extends another, and says nothing of a
  derived container's ``BinaryEncoding``.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472),
  whose annotation lists error detection and correction among its uses
  without saying what it covers in a derived container; it is a
  ``ContainerBinaryDataEncodingType`` (line 3892) with ``ErrorDetectCorrect``
  (line 3897); ``BaseContainerType`` (line 442) and the ``BaseContainer``
  of ``SequenceContainerType`` and ``CommandContainerType`` (lines 653 and
  1881), nothing on it.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.3.1, p. 9.
* XTCE 1.2 schema: the same, ``ContainerType``'s ``BinaryEncoding`` (line
  435), a ``BinaryDataEncodingType`` (line 3695) with ``ErrorDetectCorrect``
  (line 3757); ``BaseContainerType`` (line 405); ``BaseContainer`` (lines
  616 and 1822).
* XTCE 1.1 specification and schema: not addressed; ``BinaryEncoding``
  (line 312), ``BaseContainer`` (lines 329 and 1283).
* 660.1-G-2: 4.3.4.9.5.2, "Inheritance Rules", p. 4-152, and its Table
  4-19, "Container Inheritance Rules", p. 4-153, which give rules for a
  derived container's size, under a ``SizeInContainer`` element the
  schema lacks, and for its ``EntryList`` (the base's entries first, rule
  b), p. 4-152), and none for its error checks; 4.4.5.2.3.4, "MetaCommand
  Inheritance", p. 4-164, applies the same rules to a
  ``CommandContainer``. With the XTCE 1.3 schema's check annotations,
  "applied to all or part of this container definition" (lines 4826 to
  4843), and its ``reference`` annotation, "the beginning or the end of
  the container" (line 3966), rule b) settles the point (see the
  reading).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 159 in the manual
<tcs-xtce.html#reading-undefined-159>`__.

Related: `undefined 81`_, the same question for the checks of a command's
base containers.

Text to add, for a committee proposal: the inheritance rules should say
that a derived container's ``ErrorDetectCorrect`` covers the whole packet,
or the whole included container, from its start, inherited entries
included; and XTCE 1.2's ``reference`` attributes (XTCE 1.2 schema, lines
2390, 3750 and 3967) should say, as XTCE 1.3's do, where the checked
bits are counted from: the container's first bit or its last.
