* - ``no-value-yet-validity``
  - ``reject``
  - A ``ValidityCondition`` that reads from the current value table a
    parameter with no ``initialValue``, which may have no value yet, is
    refused as unsupported (`undefined 129`_), and so is one that reads
    a parameter its packet doesn't hold under
    ``alarm-reevaluation:same-packet``. So is the ``ValidityCondition``
    of a parameter no container holds, whose value is one set or its
    ``initialValue``, that reads a parameter with no ``initialValue``
    or an earlier value of one, except under
    ``validity-without-packet:never``, which never judges that
    condition; a parameter that an ``IndirectParameterRefEntry`` can
    name is one a container holds.
* -
  - ``not-evaluated``
  - While the table has no value of the parameter, the value's
    validity is left unjudged.
* -
  - ``false``
  - The condition doesn't hold, so the value is invalid.
* -
  - ``true``
  - The condition holds, so the value is valid.
