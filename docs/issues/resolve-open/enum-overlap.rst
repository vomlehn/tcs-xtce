* - ``enum-overlap``
  - ``reject``
  - ``Enumeration`` ranges that overlap are refused as unsupported, as
    the schema's "cannot be duplicated" may mean (`undefined 20`_).
* -
  - ``first``
  - A raw value in more than one range has the label listed first: each
    range keeps only the values no earlier one has, so a label's value,
    which encoding it writes, is its lowest value of its own. A
    ``value`` given twice is still refused, and so is a label left
    with no values.
