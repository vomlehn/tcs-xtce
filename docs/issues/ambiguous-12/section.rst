.. _ambiguous 12:

Ambiguous 12: Which names share a namespace
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The two ``ParameterSet``\ s are "built independently but from a single
namespace", and the schema's ``containerNameKey`` makes names unique
across the ``ContainerSet`` and the ``CommandContainerSet``, but neither
specification nor schema says whether a ``MetaCommand``'s own
``CommandContainer`` name is in that namespace, so a reference to a
container name may find either. The Element Description settles it: it
lists "TelemetryMetaData/ContainerSet, CommandMetaData/CommandContainerSet,
and MetaCommand/CommandContainer" as sharing one namespace per
SpaceSystem. The schema doesn't contradict that, as its key checks only
some of the names the namespace holds and nowhere allows two of one name;
but its annotation of ``MetaCommandType`` calls a meta-command's
``CommandContainer`` private, "not visible to other containers", which
bears on what a reference may name (`contradictory 23`_), not on which
names may be the same. Followed as the Element Description gives it, the
issue is resolved.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15: "Each MetaCommand may have one CommandContainer", nothing on its
  name.
* XTCE 1.3 schema: ``SpaceSystem``'s ``containerNameKey`` (line 81), its
  selector (line 85) joins ``xtce:TelemetryMetaData/xtce:ContainerSet/*``
  and ``xtce:CommandMetaData/xtce:CommandContainerSet/*``;
  ``ParameterSetType`` (line 5492), its annotation (line 5494): "so that
  each may be built independently but from a single namespace";
  ``MetaCommandType`` (line 2037), its annotation (line 2039): "A
  MetaCommand's CommandContainer is private except as referred to in
  BaseMetaCommand".
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.3, p. 15.
* XTCE 1.2 schema: the same, ``containerNameKey`` (lines 81 and 85),
  ``ParameterSetType`` (lines 5137 and 5139), ``MetaCommandType`` (lines
  1973 and 1975).
* XTCE 1.1 specification: A.2, "Schema Text", p. 21, reprints the 1.1
  schema's ``containerNameKey``; p. 71: "each may be built independently",
  nothing on a namespace.
* XTCE 1.1 schema: ``containerNameKey`` (line 82), its selector (line 86):
  ``xtce:TelemetryMetaData/ContainerSet/*`` and
  ``xtce:CommandMetaData/ContainerSet/*``; ``ParameterSetType`` (lines 2838
  and 2840): "each may be built independently".
* 660.1-G-2: 3.3.1, "GENERAL", p. 3-2: "Per SpaceSystem, many
  NameReferences share a common namespace that is enforced by the 'keys'";
  3.3.2, "SHARED NameReference NAMESPACES", p. 3-2: "The following share
  namespaces", including "TelemetryMetaData/ContainerSet,
  CommandMetaData/CommandContainerSet, and MetaCommand/CommandContainer."
* 660.0-B-2: as XTCE 1.2, p. 25, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 12 in the manual
<tcs-xtce.html#reading-ambiguous-12>`__.

Why no option: the specification and the schemas leave the point open, and the
Element Description settles it (3.3.2, p. 3-2), so tcs-xtce follows it
(`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__).
