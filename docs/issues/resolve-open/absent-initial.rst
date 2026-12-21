* - ``absent-initial``
  - ``reject``
  - A container or meta-command holding a parameter with a starting
    value, its own ``initialValue``, its type's, or its members' or
    elements', in an entry the packet may leave out, such as one whose
    ``IncludeCondition`` doesn't hold, is refused as unsupported, with
    those derived from it (`undefined 37`_).
* -
  - ``absent``
  - A packet that leaves such a parameter out gives it no value, and no
    alarm level; the run-time codec's ``Store`` keeps the value it had.
    It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
    tcs-xtce's own. ``initial-value`` and ``last-value`` readings are
    planned (see `reading-undefined-37`_).
