.. _contradictory 22:

Contradictory 22: Including an abstract container that others derive from
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says only that an abstract container is not instantiated. The
Element Description says a ``ContainerRefEntry`` to one includes the
derived containers whose criteria match, all of them as a union if more
than one does, and the abstract one itself if none does and it has
content; but its 5.5 says "the abstract container is always included".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType``'s ``abstract`` (lines 659
  and 661): "Abstract container definitions that are not instantiated,
  rather only used as bases to inherit from"; ``ContainerRefEntryType``
  (line 496) says nothing of abstract containers.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``abstract`` (lines 622 and 624),
  ``ContainerRefEntryType`` (line 459).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 26: "Parent sequence containers may be marked as "abstract"".
* XTCE 1.1 schema: ``SequenceContainerType``'s annotation (line 323), as
  the reprint; ``abstract`` (line 351) is unannotated.
* 660.1-G-2: 4.3.4.8.5.2, "Dynamic Container Matching", p. 4-143: "If no
  match occurs, and the original abstract container being referred to has
  content in its EntryList, then that container is treated as any other
  container and is included" and "If multiple derived containers of that
  abstract container match, all will be dynamically included as a union";
  5.5, "Dynamic Container Matching", p. 5-15: "If no child matches occur,
  the abstract container itself is inserted", "A union of two or more
  containers is defined as a block large enough to hold the largest
  EntryList among them ... one container overlays the other" and "The
  order of evaluation of the conditions in each derived child are
  defined by the implementer", and p. 5-16: "As stated in the rules, the
  abstract container is always included"; 6.2.5, "Pattern with Dynamic
  SecondaryHeader Matching", p. 6-3, which relies on it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 22 in the manual
<tcs-xtce.html#reading-contradictory-22>`__.

Differences between XTCE versions that bear on it: `1112-379
<xtce-version-differences.html#v1112-379>`__, `1112-381
<xtce-version-differences.html#v1112-381>`__.
