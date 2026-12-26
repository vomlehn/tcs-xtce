* - ``indirect-boolean``
  - ``reject``
  - An ``IndirectParameterRefEntry`` chosen by a boolean is refused as
    unsupported, as XTCE doesn't say how a boolean names a parameter
    (`undefined 33`_).
* -
  - ``string``
  - The boolean's ``oneStringValue`` or ``zeroStringValue`` is the
    parameter's name, or its alias with ``aliasNameSpace``.
