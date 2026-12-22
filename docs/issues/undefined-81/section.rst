.. _undefined 81:

Undefined 81: Checks and transforms in a command's base containers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container that a command includes, repeats or extends may have base
containers whose ``BinaryEncoding`` has an ``ErrorDetectCorrect`` check
or transform algorithms. Nothing says whether such a check or transform
covers the base's own entries only, those of the containers derived from
it too, or, where the container is a command's base, the command's own
entries: the container inheritance rules don't list either among what a
derived container takes from its base.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15: "CommandContainers may also be constructed using inheritance.
  Just like SequenceContainers, ...", nothing on a base's encoding.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472),
  of ``ContainerBinaryDataEncodingType`` (line 3892), its
  ``ErrorDetectCorrect`` (line 3897): "used with this container", and
  its transform algorithms (lines 3907 and 3912); ``BaseContainerType``
  (line 442), nothing on its encoding.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ContainerType``'s ``BinaryEncoding`` (line
  435), of ``BinaryDataEncodingType`` (line 3695); ``BaseContainerType``
  (line 405).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, ``BinaryEncoding`` (line 312), unannotated.
* 660.1-G-2: 4.3.4.9.5.2, "Inheritance Rules", p. 4-152, and its Table
  4-19, "Container Inheritance Rules", p. 4-153, which gives only
  ``BinaryEncoding/SizeInContainer``: "Child's content will override
  parent's content if present; otherwise, child gets parent's content if
  specified"; 4.4.5.2.3.4, "MetaCommand Inheritance", p. 4-164: "The same
  rules apply to MetaCommand/CommandContainer inheritance as described in
  4.3.4.9"; 4.3.4.7, "BinaryEncoding Element", p. 4-137, without an
  order or a scope.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 81 in the manual
<tcs-xtce.html#reading-undefined-81>`__.
