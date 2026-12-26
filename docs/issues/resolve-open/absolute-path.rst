* - ``absolute-path``
  - ``reject``
  - An absolute path that names something is refused as unsupported,
    as XTCE doesn't say whether its first name is a root SpaceSystem's
    or one's within the root, and the two never name the same thing
    (`undefined 101`_).
* -
  - ``root-named``
  - The first name after ``/`` is the name of a root SpaceSystem, the
    top element of one of the documents read. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``root-implied``
  - ``/`` is the root of the document the reference is in, and the
    first name after it is a SpaceSystem's within that root, as ``/``
    is the top directory of a Unix file system. Source: the Element
    Description's "Unix-like" paths (3.3.3.1).
