echo-callbacks
==============

Echoes an XTCE document, writing it back as XML, from the callbacks the
Rust library's reader calls for each element, and checks that the echo
matches the document. It is a test of the callbacks, as well as an
example of reading with them; `echo-tree <../echo-tree/index.html>`__
echoes the same document by walking the tree the reader makes instead.

``tcsxtce_parse::handler::parse`` reads the document bottom-up: it calls
the observer's callback for an element once it has called those of the
element's children. Each callback echoes its element: it writes the
start tag, with the attributes of the element it is given, then the
element's text or the echo of each of its children, then the end tag.
A child's echo, written by the child's callback, waits until its
parent's callback takes it, keyed by where the child starts in the
document. When the root's callback has run, its echo is the whole
document's.

The program writes the echo to standard output, then compares it with
the document it read. If they differ, it prints the first line that
differs in each, on standard error, and exits with status 1.

What is echoed, and what isn't
------------------------------

The sample, ``../echo-common/echo-sample.xtce``, and what the echo
reproduces of it exactly and what it writes in a fixed way, are the same
as for echo-tree, and `its README
<../echo-tree/index.html#what-is-echoed-and-what-isn-t>`__ lists them.
In short, the comparison is exact, except that the library doesn't keep
comments, so they are taken out of the document before it is compared.

Running it
----------

``make``
   Build the program, run it on the sample, writing the echo to
   ``build/echo.xtce``, and fail if the echo doesn't match.
   ``make examples`` at the top level runs this.

``rust/target/release/echo-callbacks FILE.xtce``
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
       main function, shared with echo-tree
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
