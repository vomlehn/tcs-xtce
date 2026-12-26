.. _undefined 128:

Undefined 128: What a ``triggerRate`` does to a firing beyond it
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``TriggerSet``'s ``triggerRate`` is a maximum rate, by default once a
second, that keeps triggers from running an algorithm too often. Nothing
says what becomes of a trigger that fires sooner than the rate allows:
it may be dropped, or the algorithm may run once when the interval
ends, with the inputs as they are then. Its unit is less settled than
XTCE 1.3 makes it: XTCE 1.1 limits firing "to a 1/rate basis", which
reads as once in so many seconds.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``TriggerSetType`` (line 2757), its ``triggerRate``
  (lines 2783 and 2785), "a maximum rate that constrains how quickly
  this trigger may evaluate the algorithm", once a second by default, 0
  for no maximum.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2614, 2640 and 2642.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TriggerSetType`` (line 1632), whose annotation
  (line 1634) says triggers may "have a rate that limits their firing
  to a 1/rate basis"; ``triggerRate`` (line 1657), 1 by default.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

What tcs-xtce plans: `undefined 128 in the manual
<tcs-xtce.html#planned-undefined-128>`__.
