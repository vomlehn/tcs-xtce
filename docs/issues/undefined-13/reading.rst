13. .. _reading-undefined-13:

    **Values that a boolean or enumeration doesn't list**
    (`undefined 13`_). Under ``--resolve-open unlisted-enum:runtime-error``
    decoding and encoding refuse a raw value that no label of an
    enumeration lists with ``InvalidValue``, and decoding refuses a
    boolean's raw value other than 0 and 1 in the same way: 0 is false and
    1 true. ``unlisted-enum:accept`` keeps an enumeration's unlisted
    value. In the run-time codec it keeps a boolean's other raw value too:
    the slot holds that integer, as decoded, and encoding writes it back
    unchanged; a program may set such an integer as well, if the encoding
    holds it, and 0 and 1 set false and true. A criterion finds such a
    value neither true nor false: comparing it with either by ``==``
    doesn't hold, and by ``!=`` does; its raw value compares as the
    integer it is. The generated
    code holds a boolean as true or false only, and so generating code
    for a boolean held in more than one bit is refused under ``accept``,
    naming ``unlisted-enum:runtime-error`` and the run-time codec as the
    ways on. A string boolean must be
    one of its two strings exactly, and decoding fails with
    ``OutOfRange`` otherwise, under every reading: none of them settles
    it. A range's label encodes as its first value, and a label given
    twice as its first.

    By default tcs-xtce refuses as unsupported an enumerated type whose
    integer encoding can hold a value that no label lists, and a boolean
    type held in an integer of more than one bit, which can hold a raw
    value other than 0 and 1 (``--resolve-open unlisted-enum:reject``).
    The reading of tcs-xtce 0 is ``unlisted-enum:runtime-error``, which
    ``unlisted-enum:tcsxtce-0`` and ``all:tcsxtce-0`` give too; tcs-xtce
    0 read a boolean's raw value other than 0 as true, and
    ``unlisted-enum:tcsxtce-0`` now refuses one other than 0 and 1.
