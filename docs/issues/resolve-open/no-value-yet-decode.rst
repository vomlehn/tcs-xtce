* - ``no-value-yet-decode``
  - ``reject``
  - A condition read as a packet is decoded or encoded -- an entry's
    ``IncludeCondition``, a ``RestrictionCriteria``, a context
    calibrator's ``ContextMatch`` or a ``DiscreteLookup``'s criteria --
    that reads from the current value table a parameter with no
    ``initialValue``, which may have no value yet, is refused as
    unsupported (`undefined 129`_).
* -
  - ``false``
  - While the table has no value of the parameter, the comparison
    doesn't hold: the entry is left out, the derived container doesn't
    match, the next context or the default calibrator applies, the
    lookup takes its next entry. Yamcs reads an ``IncludeCondition``
    so.
* -
  - ``true``
  - The comparison holds, whatever its operator.
* -
  - ``packet-error``
  - Decoding or encoding the packet fails with ``NoValueYet``, naming
    the parameter.
