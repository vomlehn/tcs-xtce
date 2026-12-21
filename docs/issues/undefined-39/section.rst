.. _undefined 39:

Undefined 39: Assignments in an included container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A meta-command may include, with a ``ContainerRefEntry``, the
``CommandContainer`` of another whose ``BaseMetaCommand`` assigns some of
its arguments, or whose container's restriction criteria compare one
``==`` with a constant ("assertions", whose values the system works out).
XTCE doesn't say whether the including command's packet is built with
those values, as its own assignments are, or only checked for them; nor,
when the container is included more than once, conditionally or repeated,
which copies they apply to.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.1, "BaseMetaCommand",
  p. 14: "Arguments of the BaseMetaCommand are inherited by this
  MetaCommand"; 6.1.3.2.3, "CommandContainer", p. 15.
* XTCE 1.3 schema: not addressed; ``CommandContainerEntryListType``'s
  ``ContainerRefEntry`` (lines 1819 and 1821): "Specify the content of
  another Container to be a part of this container layout definition";
  ``ArgumentAssignmentListType`` (lines 1341 and 1343): assignments
  "specialize a MetaCommand or BlockMetaCommand when inheriting from another
  MetaCommand".
* XTCE 1.2 specification: not addressed; the same text, 6.1.3.2.1, p. 14.
* XTCE 1.2 schema: not addressed; the same, ``ContainerRefEntry`` (lines
  1760 and 1762) and ``ArgumentAssignmentListType`` (lines 1304 and 1306).
* XTCE 1.1 specification: not addressed; 7.1.3.2.1, "BaseMetaCommand",
  p. 15; Annex A.2, "Schema Text", p. 38 (``ArgumentAssignmentList``) and
  p. 44 (``ContainerRefEntry``).
* XTCE 1.1 schema: not addressed; ``CommandContainerEntryListType``'s
  ``ContainerRefEntry`` (line 1248) and ``BaseMetaCommand``'s
  ``ArgumentAssignmentList`` (line 959).
* 660.1-G-2: 4.4.5.2.4.3, "ContainerRefEntry Element", p. 4-166: "It is
  probably bad form to refer to another MetaCommand/CommandContainer here";
  4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "RestrictionCriteria
  are assertions"; Table 4-20, "MetaCommand Inheritance Rules", p. 4-164:
  "If argument is the same name, it overrides the parent's
  ArgumentAssignment", for inheritance only.
* 660.0-B-2: as XTCE 1.2, p. 24; otherwise through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 39 in the manual
<tcs-xtce.html#reading-undefined-39>`__.
