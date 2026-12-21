* - ``range-form``
  - ``reject``
  - An alarm range without a ``rangeForm`` is rejected.
* -
  - ``outside``
  - An alarm range without a ``rangeForm`` is of the outside form, as the
    schema has it (`contradictory 33`_). It was the default before
    1.0; ``tcsxtce-0`` takes it.
* -
  - ``inside``
  - It is of the inside form, as the Element Description has it.
