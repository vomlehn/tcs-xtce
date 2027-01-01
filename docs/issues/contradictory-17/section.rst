.. _contradictory 17:

Contradictory 17: Criteria on a derived container's own entries
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text says a ``RestrictionCriteria`` constrains
entries "from the parent Container". The Element Description gives a
derived container whose criterion compares an entry of its own, which the
abstract parent doesn't have, and calls it legal. A criterion may compare
only the base's values, or the derived container's too.

Locations:

* XTCE 1.3 specification: 6.1.3.2.3, "CommandContainer", p. 15: "Just
  like SequenceContainers, the function of RestrictionCriteria is to
  constrain the values of one or more entries from the parent Container";
  6.1.2.3.1, "BaseContainer", p. 9: "used as a constraint to identify a
  SequenceContainer subtype from its BaseContainer".
* XTCE 1.3 schema: ``BaseContainerType``'s ``RestrictionCriteria``
  (lines 447 and 449): "the conditions that must evaluate to true in order
  for this container to be an extension of the parent container", without
  saying whose entries.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.3, p. 15, and 6.1.2.3.1,
  p. 9.
* XTCE 1.2 schema: the same, ``BaseContainerType``'s
  ``RestrictionCriteria`` (lines 410 and 412).
* XTCE 1.1 specification: 7.1.3.2.3, "CommandContainer", p. 16, and
  7.1.2.3.1, "BaseContainer", p. 10, with the same words.
* XTCE 1.1 schema: ``SequenceContainerType``'s ``RestrictionCriteria``
  (lines 332 and 334): "Given that this Container is the Base container
  type, RestrictionCriteria lists conditions that must be true for this
  Container to be 'this' subContainer type".
* 660.1-G-2: 4.3.4.9.3, "RestrictionCriteria Element", p. 4-151: "the
  following construction is legal, and ID is visible to the
  RestrictionCriteria comparisons", for a ``DerivedContainer`` whose own
  ``EntryList`` holds ``ID``. Also 4.3.4.9.5.3, p. 4-154: "they are not
  required by the specification to refer to parameters in the container
  being inherited"; Table 4-19, p. 4-153: "a child's restrictions apply to
  both its EntryList and any inherited entries".
* 660.0-B-2: as XTCE 1.2, pp. 25 and 19.

tcs-xtce's reading: `contradictory 17 in the manual
<tcs-xtce.html#reading-contradictory-17>`__.

Why no option: the specification's sentence can be read as a purpose or
as a limit, the schema says nothing of whose entries the criteria
compare, and the Green Book is clear that they may compare the
container's own.
