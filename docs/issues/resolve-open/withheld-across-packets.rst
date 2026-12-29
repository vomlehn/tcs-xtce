* - ``withheld-across-packets``
  - ``reject``
  - Under ``validity-effect:withhold`` or ``withhold-calibration``, a
    condition that reads, from the current value table, a parameter
    with a ``ValidityCondition`` is refused as unsupported (`undefined
    119`_): a value whose condition doesn't hold is absent to its
    readers "as though the packet didn't hold it", and XTCE doesn't say
    what a reader in another packet finds then.
* -
  - ``no-value``
  - A value its ``ValidityCondition`` found invalid reads as no value
    yet, which the condition's ``no-value-yet-`` point decides
    (`undefined 129`_). Source: tcs-xtce's own.
* -
  - ``last-valid``
  - The reader gets the latest value that was valid, which the table
    keeps beside the latest. Source: tcs-xtce's own. Not implemented
    yet: giving it is an error until two questions of its own are
    settled, whether a value recorded unjudged, as a setter's is,
    counts as valid, and what an earlier instance reads.
