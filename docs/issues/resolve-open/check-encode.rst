* - ``check-encode``
  - ``reject``
  - The run-time codec refuses to pack a packet whose error check field
    the program set, with ``CheckGiven``, as XTCE doesn't say whether
    the encoder computes the field or writes the value given
    (`undefined 93`_); one left unset is computed, and generated code
    computes it. Decoding verifies the check.
* -
  - ``compute``
  - Encoding computes the check and writes it into the field; the
    run-time codec refuses a value set for it that differs. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: the example
    command of 660.1-G-2, 9.3.2.2, p. 9-6, whose checksum "is calculated
    by the system".
* -
  - ``caller-value``
  - Encoding writes the value the program gives, and the generated
    struct has a field for it. Source: the schema's annotation of an
    error check's ``parameterRef`` (XTCE 1.3 schema, line 2543).
