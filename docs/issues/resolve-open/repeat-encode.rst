* - ``repeat-encode``
  - ``reject``
  - An argument entry with a ``RepeatEntry`` whose count can be above
    1, a fixed count above 1 or one another value gives, is rejected, as
    XTCE doesn't say whether encoding takes a value for each copy or one
    value for them all (`ambiguous 107`_); a parameter's or a
    container's copies each take a value of their own. A fixed count of 1 is
    accepted. Decoding is the same under every reading. A repeated
    segment entry is not refused: its copies are successive segments
    of one value, which no reading changes.
* -
  - ``each-copy``
  - Encoding takes a list with a value for each copy; where another
    value gives the count, encoding works it out from the list's
    length. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own.
* -
  - ``same-value``
  - Encoding takes a list of one value, written into every copy of an
    argument; where
    another value gives the count, the program gives that value (see
    `reading-ambiguous-107`_). Source: tcs-xtce's own.
