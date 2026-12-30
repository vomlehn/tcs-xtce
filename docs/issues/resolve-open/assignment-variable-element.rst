* - ``assignment-variable-element``
  - ``reject``
  - An ``ArgumentAssignment`` to an element of an array argument whose
    size is known only when the command is sent is refused as
    unsupported, as XTCE doesn't say what sending a command whose array
    lacks the element does (`undefined 175`_).
* -
  - ``refuse-if-short``
  - It is taken; building a command whose array has no element at the
    place assigned fails with ``ShortArray``, naming the argument, the
    place and the array's size. Source: tcs-xtce's own.
