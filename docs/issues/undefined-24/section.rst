.. _undefined 24:

Undefined 24: Which derived container a packet is
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The containers are an unordered set, and a container's restriction criteria
identify it as a kind of its base, but nothing says which derived container
a packet is when the criteria of several hold. The Element Description
leaves the order of evaluation to the implementer, and, for a
``ContainerRefEntry`` to an abstract container, includes every match as a
union (see `contradictory 22`_).

Locations:

* XTCE 1.3 specification: 6.1.2.3, "ContainerSet", p. 9: "an unordered
  collection of SequenceContainers"; 6.1.2.3.1, "BaseContainer", p. 9:
  RestrictionCriteria "is used as a constraint to identify a
  SequenceContainer subtype from its BaseContainer", without saying what
  follows when several match.
* XTCE 1.3 schema: ``ContainerSetType`` (line 518), its annotation (line
  520): "Unordered Set of Containers"; ``BaseContainerType``'s
  ``RestrictionCriteria`` (lines 447 and 449): "the conditions that must
  evaluate to true in order for this container to be an extension of the
  parent container".
* XTCE 1.2 specification: the same text, 6.1.2.3 and 6.1.2.3.1, p. 9.
* XTCE 1.2 schema: the same annotations, ``ContainerSetType`` (lines 481
  and 483) and ``BaseContainerType``'s ``RestrictionCriteria`` (line 410).
* XTCE 1.1 specification: the same text, 7.1.2.3, "ContainerSet", and
  7.1.2.3.1, "BaseContainer", p. 10; Annex A.2, "Schema Text", p. 28:
  "Unordered Set of Containers".
* XTCE 1.1 schema: ``ContainerSetType`` (lines 442 and 444), the same
  annotation; ``SequenceContainerType``'s ``BaseContainer/RestrictionCriteria``
  (line 332).
* 660.1-G-2: 5.5, "Dynamic Container Matching", p. 5-15: "The order of
  evaluation of the conditions in each derived child are defined by the
  implementer"; 4.3.4.8.5.2, "Dynamic Container Matching", p. 4-143: "If
  multiple derived containers of that abstract container match, all will be
  dynamically included as a union."
* 660.0-B-2: as XTCE 1.2, p. 19.

tcs-xtce's reading: `undefined 24 in the manual
<tcs-xtce.html#reading-undefined-24>`__.
