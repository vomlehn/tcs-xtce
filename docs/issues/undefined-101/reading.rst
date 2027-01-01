101. .. _reading-undefined-101:

     **The first name of an absolute path** (`undefined 101`_). By
     default, ``--resolve-open absolute-path:reject``, tcs-xtce refuses as
     unsupported an absolute path, one that starts with ``/``, that names
     something under either reading below, naming what it is under each
     and suggesting a relative path, which ``..`` takes up the tree, in
     its place. The two readings never name the same thing, so every
     absolute path that names something is refused; one that names
     nothing under either is an unresolved reference, refused as
     `References that name nothing`_ says. Under
     ``absolute-path:root-named`` the first name after ``/`` is the name
     of a root SpaceSystem, the top element of one of
     the documents read, so that ``/Sat/Bus/Voltage``, written anywhere in
     any of them, is ``Voltage`` in ``Bus`` in the root ``Sat``; this lets
     one document name what another defines (see `Missions in several
     documents`_).
     tcs-xtce 0 read it so, which ``absolute-path:tcsxtce-0`` and
     ``all:tcsxtce-0`` give too. Under ``absolute-path:root-implied``,
     ``/`` stands for the root of the document the reference is in, as
     ``/`` stands for the top directory of a Unix file system, and the
     first name is that of a SpaceSystem within it: written in a document
     whose root is ``Sat``, ``/Bus/Voltage`` is ``Voltage`` in ``Bus`` in
     ``Sat``. An absolute path can then name nothing in another document;
     a relative path can, climbing above its root with ``..``, such as
     ``../PUS/pus-tm`` written in the root ``PUS17``. The run-time
     codec's lookups by path (``Mission::parameter`` and the like) take an
     absolute path as tcs-xtce writes a qualified name, the root's name
     first, under every reading: it is the interface's own form, not a
     reference in a document. The editor, tcs-xtcee, finds references by
     the reading it is given, as the parser does.
