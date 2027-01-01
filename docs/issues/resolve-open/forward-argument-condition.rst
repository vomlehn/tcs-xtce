* - ``forward-argument-condition``
  - ``reject``
  - A command's ``IncludeCondition`` on an argument whose entry comes
    after it in the command, or one a base meta-command's condition
    compares that a derived meta-command places, is refused as
    unsupported (`contradictory 79`_).
* -
  - ``given-value``
  - Such a condition tests, when the command is built, the value the
    program gives that argument; decoding such a command fails with
    ``Undecodable``, as the argument isn't read yet (see
    `reading-contradictory-79`_). Source: the Green Book's example in
    5.8.4 (p. 5-29), whose condition compares a value that comes later.
