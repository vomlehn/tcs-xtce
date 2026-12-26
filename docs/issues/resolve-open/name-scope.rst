* - ``name-scope``
  - ``reject``
  - A name found only in an enclosing SpaceSystem is rejected.
* -
  - ``upward``
  - An unqualified name is looked up in its SpaceSystem, then in each
    enclosing one, as the Element Description says (`contradictory 29`_). It
    was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``local``
  - It is looked up in its SpaceSystem alone, as the schema says.
