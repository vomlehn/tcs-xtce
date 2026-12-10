echo-tree
=========

Reads an XTCE document into the tree of the Rust library's structs, then
echoes it, writing it back as XML, by walking the tree, and checks that
the echo matches the document. It is a test of the tree, as well as an
example of reading one; `echo-callbacks <../echo-callbacks/index.html>`__
echoes the same document from the reader's callbacks instead.

``Document::from_bytes`` reads the whole document and gives its root,
the ``SpaceSystemType`` that holds every other element. Nothing is
echoed while it reads. Then the walk starts at the root: for each
element it writes the start tag, with the attributes from the element's
struct, then the element's text or each of its children, walked in turn,
then the end tag.

The program writes the echo to standard output, then compares it with
the document it read. If they differ, it prints the first line that
differs in each, on standard error, and exits with status 1.

What is echoed, and what isn't
------------------------------

The sample, ``../echo-common/echo-sample.xtce``, is about 40 lines of
XTCE 1.3: a header, three parameter types (integer, float and
enumerated) with units and encodings, three parameters, one with
properties, and a container, with text that needs escaping and a
comment. Both examples read it, and share the code that echoes each kind
of element in it, ``../echo-common/echo.rs``. An element of a kind it
doesn't hold isn't echoed, and the comparison finds it missing.

The library keeps each element, its attributes' values and its text, and
the echo reproduces those exactly. It doesn't keep the rest, so the echo
writes the rest in one fixed way, and the sample is written that way too:

* the XML declaration ``<?xml version="1.0" encoding="UTF-8"?>``;
* no namespace prefix, with the XTCE namespace declared on the root;
* attributes in the order the schema declares them, in double quotes,
  on the line of their start tag;
* two spaces of indentation for each level, one element on each line,
  an element holding only text on one line, and an empty element as
  ``<a/>``;
* ``&``, ``<`` and ``>`` escaped in text, and ``"`` in attributes too;
* each value in the form the library writes it in: ``true`` and
  ``false``, integers without a sign or leading zeros, and so on.

A document written another way is echoed in this way, and the comparison
then fails where it differs. The library doesn't keep comments at all,
so the comparison takes them out of the document first: that is the one
thing it leaves out.

Running it
----------

``make``
   Build the program, run it on the sample, writing the echo to
   ``build/echo.xtce``, and fail if the echo doesn't match.
   ``make examples`` at the top level runs this.

``rust/target/release/echo-tree FILE.xtce``
   Echo another document.

``make html``
   Turn this file into ``index.html``.

``make clean``
   Remove ``build/`` and ``rust/target/``.

Files
-----

.. list-table::
   :widths: auto

   * - ``rust/Cargo.toml``, ``rust/src/main.rs``
     - The program
   * - ``../echo-common/echo.rs``
     - The echo of each element type, the comparison and the program's
       main function, shared with echo-callbacks
   * - ``../echo-common/echo-sample.xtce``
     - The sample both examples echo
   * - ``Makefile``, ``../echo-common/echo.mk``
     - Builds, runs and checks; see above
   * - ``README.rst``, ``index.html``
     - This document
   * - ``build/``
     - The echo

Requirements
------------

Rust with ``rustfmt``, and the generated Rust binding of the top-level
build (``make rust/tcsxtce-parse/src/generated.rs`` at the top). ``make
html`` needs ``rst2html``, from Docutils.

The example is in Rust only. The C, C++ and Python libraries read into a
tree and by callbacks too (see the top-level README), each in its own
form, but there is no version of this example in those languages.
