* - ``boolean-strings``
  - ``reject``
  - A boolean held as a string without a ``oneStringValue`` or a
    ``zeroStringValue`` is rejected, and so is a value written ``True`` or
    ``False`` of a boolean type that gives no string for it.
* -
  - ``capitalized``
  - A boolean held as a string without ``oneStringValue`` or
    ``zeroStringValue`` is ``True`` or ``False``, as every version of the
    schema says (`contradictory 39`_). It was the default before 1.0;
    ``tcsxtce-0`` takes it.
* -
  - ``lowercase``
  - It is ``true`` or ``false``, as the Element Description says.
