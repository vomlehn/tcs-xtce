* - ``self-name``
  - ``reject``
  - An unqualified SpaceSystem reference that only the name of a
    SpaceSystem the search looks in matches, such as ``T`` inside the
    root ``T``, is rejected (`undefined 86`_), and so is a relative
    path whose first step only the SpaceSystem it is written in
    matches, such as ``T/P`` inside ``T``, where the readings differ.
    ``tcsxtce-0`` refuses either as tcs-xtce 0 did: the reference as
    unresolved, an issue in the document, and the path as
    ``path-scope`` says.
* -
  - ``includes-self``
  - Each SpaceSystem searched counts itself as a node of the tree, so
    the reference names it, and a path's first step may name it.
    Source: the Green Book, 3.3.1 a) (p. 3-2).
