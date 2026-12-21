* - ``unlisted-enum``
  - ``reject``
  - An enumerated type whose encoding can hold a value that no label lists is
    rejected, and so is a boolean type held in an integer of more than
    one bit, which can hold a raw value other than 0 and 1.
* -
  - ``runtime-error``
  - Decoding and encoding refuse an enumerated value that no label lists,
    and decoding a boolean's raw value other than 0 and 1, with
    ``InvalidValue`` (`undefined 13`_). It was the default before 1.0;
    ``tcsxtce-0`` takes it.
* -
  - ``accept``
  - Both take an enumerated value that no label lists: the generated
    code keeps the raw value, and the run-time codec's Python ``decode``
    gives its number. The run-time codec keeps a boolean's raw value
    other than 0 and 1 as that integer, and encodes it back unchanged;
    the generators refuse a boolean held in more than one bit.
