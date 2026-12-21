* - ``command-criteria``
  - ``reject``
  - A ``RestrictionCriteria`` in commanding with a criterion other than
    an ``==`` comparison of a value with a constant is refused as
    unsupported (`undefined 38`_).
* -
  - ``checked``
  - Such a criterion leaves the value a field, which the application
    sets and decoding and encoding check. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as the Element
    Description (4.4.5.2.4.8, p. 4-168) has the system work out a value
    that makes it true.
