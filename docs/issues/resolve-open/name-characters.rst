* - ``name-characters``
  - ``reject``
  - A name with a character other than a letter of either case, a
    digit, ``_``, ``-`` or ``\`` is rejected, as the schema allows it
    and the specification's text doesn't (`contradictory 32`_).
* -
  - ``permissive``
  - A name may hold any character but ``.``, ``[``, ``]``, ``:``,
    ``/`` and white space. Source: the schema, ``NameType``. It was the
    default before 1.0; ``tcsxtce-0`` takes it.
