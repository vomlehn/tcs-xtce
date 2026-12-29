* - ``initial-in-history``
  - ``reject``
  - A condition that reads an earlier value (a negative ``instance``)
    of a parameter with an ``initialValue`` from the current value
    table is refused as unsupported (`undefined 37`_): XTCE doesn't say
    whether the ``initialValue`` is one of the earlier values.
* -
  - ``counts``
  - The ``initialValue`` is the first value recorded: once one value has
    come, it is the value before the latest, as Yamcs reads it
    (``ProcessorData``, ``LastValueCache``; Yamcs 5.14.2).
* -
  - ``not-counted``
  - Only values recorded after the table is made count: the value
    before the latest has none until two have come. Source: tcs-xtce's
    own.
