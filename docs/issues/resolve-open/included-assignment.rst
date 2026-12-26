* - ``included-assignment``
  - ``reject``
  - A value an argument assignment fixes in a conditional or repeated copy of
    an included container is rejected.
* -
  - ``checked``
  - A value that an argument assignment or an ``==`` restriction criterion
    fixes in a container another meta-command includes is written by the
    codec in a plain copy, and is a field, which decoding and encoding check,
    in a conditional or repeated one (`undefined 39`_). It was the default
    before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``fixed``
  - It is written by the codec, and checked when decoding, in every
    copy, and is never a field: the generated code has no member for
    it and the run-time codec no slot, whose lookup says what fixes
    it; a value whose size or count it gives has the size it gives.
