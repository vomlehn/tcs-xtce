* - ``json-dimensions``
  - ``reject``
  - The JSON ``initialValue`` of an array of several dimensions is
    rejected, as XTCE doesn't say whether it is arrays inside arrays
    or one array of every element (`ambiguous 18`_).
* -
  - ``nested``
  - It is arrays inside arrays, the first dimension outermost, as
    Yamcs reads it.
