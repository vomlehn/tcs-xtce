.. _ambiguous 105:

Ambiguous 105: An ``OnContainerUpdateTrigger`` on a base container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``OnContainerUpdateTrigger`` runs its algorithm when its container
is updated or received. Where that container is one others derive from,
abstract or not, a packet of a derived container is that container too,
by inheritance, or it isn't the one named. An abstract container is
never received itself, so read the second way a trigger on one never
fires. The Element Description answers the same question for a
Service's containers, where an abstract container stands for all those
derived from it and any other for itself alone; it says nothing of
triggers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``OnContainerUpdateTriggerType`` (lines 2677 and
  2679), a trigger for when the container "is updated (processed)",
  and its ``containerRef`` (lines 2684 and 2686), "the Container whose
  update/receipt triggers this algorithm".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2534 and 2536.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TriggerSetType``'s ``OnContainerUpdateTrigger``
  (line 1645), without an annotation.
* 660.1-G-2: 4.5.1, "General" (of the ServiceSet), p. 4-182: a
  Service's reference to an abstract container includes every container
  derived from it, and one to another container that container only.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 105 in the manual
<tcs-xtce.html#reading-ambiguous-105>`__.
