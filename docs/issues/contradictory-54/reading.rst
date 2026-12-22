54. .. _reading-contradictory-54:

    **What** ``signed`` **means, and its values** (`contradictory 54`_).
    The XML form is not in doubt: tcs-xtce reads ``signed`` as the
    schema's ``xs:boolean``, ``true`` or ``false``. What it means is
    chosen by ``--resolve-open signed-encoding``, and only for an
    uncalibrated integer type, argument and parameter types alike. A
    calibrated type's ``signed`` is the sign of the value its calibrator
    gives, which both sources allow, and its raw value is the encoding's
    under every reading; that covers ``BCD`` and ``packedBCD`` too, whose
    raw digits are unsigned while a calibrator may give negative values.

    The readings differ only for an uncalibrated type whose ``signed``
    disagrees with its encoding: ``signed="false"`` on a
    ``twosComplement``, ``signMagnitude`` or ``onesComplement`` encoding,
    or ``signed="true"``, which is the schema's default, on an
    ``unsigned``, ``BCD`` or ``packedBCD`` one.

    * ``signed-encoding:keep-raw``, the default, follows the schema:
      ``signed`` says nothing of the raw value, and the value is the
      encoding's, so that an 8-bit ``twosComplement`` ``FF`` is -1
      whatever ``signed`` says. tcs-xtce 0 read it so, and
      ``signed-encoding:tcsxtce-0`` and ``all:tcsxtce-0`` give it. It is
      the default though ``reject`` is offered, an exception the user
      approved to the rule that the most restrictive reading is the
      default: ``reject`` would refuse every uncalibrated type on an
      ``unsigned`` encoding that leaves ``signed`` at its default, which
      is most of them.
    * ``signed-encoding:reject`` refuses such a type, naming the issue.
    * ``signed-encoding:wrap`` lets the type's ``signed`` govern, as the
      Element Description ties it to the encoding: the encoding's bits
      are read as unsigned for an unsigned type and as two's complement
      for a signed one, and written the same way, so that ``FF`` is 255
      for ``signed="false"`` on a ``twosComplement`` encoding, and -1 for
      ``signed="true"`` on an ``unsigned`` one. A signed type on a
      ``BCD`` or ``packedBCD`` encoding is refused, as decimal digits have
      no two's complement form; so is a signed type on a 1-bit encoding
      while ``--resolve-open signed-one-bit:reject`` refuses a 1-bit two's
      complement value (`undefined 21`_).
