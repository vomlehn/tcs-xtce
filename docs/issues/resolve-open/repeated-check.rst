* - ``repeated-check``
  - ``reject``
  - An ``ErrorDetectCorrect`` check in a repeated container, of it, a
    base container of it or a container it includes, is refused as
    unsupported, as XTCE doesn't say what it covers (`undefined 31`_).
* -
  - ``each-copy``
  - Each copy is checked on its own: the container's and its bases'
    checks cover the copy, an included container's that container.
