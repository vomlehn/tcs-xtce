* - ``base-type-merge``
  - ``reject``
  - A type is rejected where it inherits from its ``baseType`` differently
    under the two readings: both are worked out and compared.
* -
  - ``table-rules``
  - A type inherits from its ``baseType`` as the Element Description's Tables
    4-1 and 4-2 say (`contradictory 9`_; see `Supported XTCE`_). It was the
    default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``replace-or-merge``
  - As Yamcs reads it, and as the schema's "any of which may be
    redefined" has it for attributes: what a type gives replaces its
    base type's, whole, but for a data encoding of the same kind as its
    base type's, whose attributes and child elements it gives replace
    the base type's one by one, and an empty enumeration list, which
    inherits the base type's. A data encoding where the base type has
    none is allowed.
