* - ``enum-number``
  - ``reject``
  - A value of an enumerated type written as a number is rejected, unless it
    is a label whose own value is that number.
* -
  - ``label-first``
  - A value of an enumerated type, written in a comparison, an assignment or
    an ``initialValue``, is one of its labels, or else an integer, one of its
    values (`contradictory 10`_). A label that is itself a number wins over a
    value. It was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``label``
  - It must be a label, as the schema and the Element Description's
    text say; a number that is no label is refused.
* -
  - ``value-first``
  - A number is a value, even where a label is that number, as an
    example in the Element Description (5.6.2) has it; anything else
    is a label.
