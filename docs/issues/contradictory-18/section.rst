.. _contradictory 18:

Contradictory 18: ``NextContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema puts ``NextContainer`` after the match criteria of a
``RestrictionCriteria``, whose annotation lists "a graph of containers"
among the constraints as if it were another choice; it is the container
"that must follow this container in the stream sequence". The Element
Description puts it inside a ``ComparisonList``, which the schema
doesn't allow, and says the container holding it "is not processed unless
the container specified ... is matched", without saying which comes
first. A ``CommandContainer``'s ``BaseContainer`` may hold one as well.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RestrictionCriteriaType`` (line 845), its annotation
  (line 847): "Constraint conditions may be a comparison, a list of
  comparisons, a boolean expression, or a graph of containers that are
  instantiable"; it extends ``MatchCriteriaType`` (a choice, line 5250)
  with ``NextContainer`` (lines 852 and 854): "Reference to the named
  container that must follow this container in the stream sequence."
  ``CommandContainerType``'s ``BaseContainer`` (line 1881) is the same
  ``BaseContainerType`` (line 442), so a command's
  ``RestrictionCriteria`` may hold a ``NextContainer`` too.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``RestrictionCriteriaType`` (lines 808 and
  810), ``NextContainer`` (lines 815 and 817).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 26, reprints the annotation.
* XTCE 1.1 schema: ``SequenceContainerType``'s ``RestrictionCriteria``
  (lines 332 and 334): "May be a simple Comparison List, a Boolean
  Expression, and/or in a Graph of containers established by the
  NextContainer", the same extension with ``NextContainer`` (line 340),
  unannotated; likewise in ``CommandContainerType`` (lines 1286, 1288 and
  1294).
* 660.1-G-2: 4.3.4.9.4, "NextContainer Element", pp. 4-151 and 4-152:
  "The container that holds this NextContainer element ... is not
  processed unless the container specified in this element's containerRef
  attribute is matched", with an example putting ``NextContainer`` in a
  ``ComparisonList``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 18 in the manual
<tcs-xtce.html#reading-contradictory-18>`__.

Differences between XTCE versions that bear on it: `1112-387
<xtce-version-differences.html#v1112-387>`__, `1112-389
<xtce-version-differences.html#v1112-389>`__.
