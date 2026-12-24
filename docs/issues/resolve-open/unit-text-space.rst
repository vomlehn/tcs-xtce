* - ``unit-text-space``
  - ``reject``
  - A ``Unit`` whose text starts or ends with white space (a space, tab,
    carriage return or line feed) is refused, naming the type and the
    text. The schemas make ``UnitType`` mixed content and its text a
    string, and leave unsaid whether such white space is part of the
    unit (`undefined 150`_).
* -
  - ``as-written``
  - The text is the unit as written, white space and all. Source: XML,
    which keeps the white space of mixed content.
* -
  - ``trim``
  - The white space at either end is dropped; white space inside, as in
    ``m / s``, is kept under every reading. Source: tcs-xtce's own, as
    no unit's symbol starts or ends with white space.
