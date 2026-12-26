.. _ambiguous 24:

Ambiguous 24: Which container a packet is when its base isn't abstract
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A sequence container that isn't abstract is one a packet can be, and so
is a container derived from it. Where the derived container's
``RestrictionCriteria`` hold for a packet, the packet fits both: it
holds the base's entries, and the derived container's too. The documents
say an abstract container is never itself a packet, and describe a
concrete one as extending containers that are "probably abstract", but
say nothing of which container a packet is when a base that isn't
abstract and a container derived from it both fit: the derived one, the
base, or both at once.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType`` (line 641), its annotation
  (line 643): "Sequence containers may be marked as "abstract", when
  this occurs an instance of it cannot itself be created"; its
  ``abstract`` (line 659), default ``false``; nothing on a base that
  isn't abstract.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SequenceContainerType`` (line 604), its
  ``abstract`` (line 622).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 25,
  reprints the annotation: "Parent sequence containers may be marked as
  "abstract"".
* XTCE 1.1 schema: ``SequenceContainerType``'s ``abstract`` (line 351),
  without a default.
* 660.1-G-2: 4.3.4.3, "abstract Attribute", p. 4-134; 4.3.4.9.5.2,
  "Inheritance Rules", p. 4-152: "Abstract containers do not create
  concrete instances or new entities themselves"; 5.2.4, "The Concrete
  Container", p. 5-2: concrete containers "extend other containers
  (which are probably abstract)"; none says which container a packet is
  when its base isn't abstract.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 24 in the manual
<tcs-xtce.html#reading-ambiguous-24>`__.
