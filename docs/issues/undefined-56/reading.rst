56. .. _reading-undefined-56:

    **An operand that isn't a number** (`undefined 56`_). tcs-xtce takes
    an enumeration as its integer value and a boolean as 1 or 0, and a
    relative time as its seconds. An absolute time is rejected;
    ``--resolve-open time-operand:type-epoch`` takes its seconds since its
    own type's reference time (its ``Epoch`` or ``OffsetFrom``), which
    differs from type to type. A string, binary data, an array or an
    aggregate is refused as unsupported (``--resolve-open
    operand-kind:reject``, its only resolution), as no reasonable reading
    exists: XTCE defines its math operators on numbers only, and gives no
    number for text, bytes or a structure. A ``ValueOperand`` that isn't
    a number in XML Schema 1.0's form for a ``double``, the type XTCE 1.1
    gave it, is an issue in the document. A raw value, under
    ``useCalibratedValue="false"``, is the number encoded.
