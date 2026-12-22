* - ``offset-from-value``
  - ``reject``
  - An ``xs:dateTime`` value, such as an ``initialValue``, of a time
    whose ``ReferenceTime`` is an ``OffsetFrom`` is refused as
    unsupported, as XTCE doesn't say how it combines with the other
    time's value, known only at run time (`undefined 15`_). It is the
    only resolution for now.
