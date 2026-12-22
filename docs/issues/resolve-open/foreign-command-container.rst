* - ``foreign-command-container``
  - ``reject``
  - A ``CommandContainer`` of a meta-command without a
    ``BaseMetaCommand`` that extends another meta-command's is refused
    as unsupported, as XTCE doesn't say whose arguments that container
    holds (`undefined 73`_).
* -
  - ``own-arguments``
  - They are the extending meta-command's arguments of the same names;
    one it hasn't is an issue (see `reading-undefined-73`_).
