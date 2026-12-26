* - ``argument-no-value``
  - ``reject``
  - A concrete meta-command that sends an argument with no starting
    value, its own ``initialValue`` or its type's (an array of a fixed
    size, one for each element), that no ``ArgumentAssignment`` or
    ``==`` criterion fixes, is refused as unsupported, with those
    derived from it (`undefined 37`_).
* -
  - ``zero``
  - The generated code and the run-time codec send such an argument
    as zero (or empty) until the application sets it, an array of a
    fixed size full of zeros. It was the default before 1.0;
    ``tcsxtce-0`` takes it, though, as tcs-xtce 0 did, the run-time
    codec then refuses to pack the argument with ``Unset`` until it is
    set, and the generated code starts such an array empty, which
    encoding refuses until it is filled. Source: tcs-xtce's own, as XTCE never says
    what such an argument is sent as. A ``runtime-error`` reading is
    planned (see `reading-undefined-37`_).
