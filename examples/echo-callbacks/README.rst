echo-callbacks
==============

Echoes an XTCE document, writing it back as XML, from the callbacks the
library's reader calls for each element, and checks that the echo
matches the document, in Rust, C, C++ and Python. It is a test of the
callbacks, as well as an example of reading with them; `echo-tree
<../echo-tree/index.html>`__ echoes the same document by walking the
tree the reader makes instead.

The library reads the document bottom-up, calling a callback for an
element once it has called those of the element's children:
``tcsxtce_parse::handler::parse`` with an ``Observer`` in Rust,
``xtce_observe`` with an ``xtce_observer`` in C and C++, and
``tcsxtce_parse.handler.parse`` with a handler object in Python. Each
callback echoes its element: it writes the start tag, with the
attributes of the element it is given, then the element's text or the
echo of each of its children, then the end tag. A child's echo, made by
the child's callback, waits until its parent's callback takes it. In
Rust it is kept by where the child starts in the document. The C and
Python callbacks aren't told where an element starts, so a callback
first walks its element once only to count its children, then takes
that many echoes, the last ones made, in the order they were made. When
the root's callback has run, its echo is the whole document's.

Each program writes the echo to standard output, then compares it with
the document it read. If they differ, it prints the first line that
differs in each, on standard error, and exits with status 1. The four
programs write the same echo, byte for byte.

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
   Build the programs, run each on the sample, writing its echo to
   ``build/``, fail if an echo doesn't match the sample, and check that
   the four echoes are the same. Where clang is installed, the C program
   is built with clang and with link-time optimization too (see
   ``../lto.mk``). ``make examples`` at the top level runs this.

``rust/target/release/echo-callbacks FILE.xtce``
   Echo another document, with the Rust program; ``build/echo-callbacks_c
   FILE.xtce`` and ``build/echo-callbacks_cxx FILE.xtce`` do the same with the
   C and C++ programs.

``python3 python/main.py FILE.xtce``
   The same, with the Python program, with ``PYTHONPATH`` set to
   ``../../python:../echo-common/python``.

``make html``
   Turn this file into ``index.html``.

``make clean``
   Remove ``build/`` and ``rust/target/``.

Files
-----

.. list-table::
   :widths: auto

   * - ``rust/Cargo.toml``, ``rust/src/main.rs``
     - The Rust program
   * - ``c/main.c``
     - The C and C++ program
   * - ``python/main.py``
     - The Python program
   * - ``../echo-common/echo.rs``, ``../echo-common/c/echo.h``,
       ``../echo-common/c/echo.c``, ``../echo-common/python/echo.py``
     - In each language, the echo of each element type, the comparison
       and the program's main function, shared with echo-tree
   * - ``../echo-common/echo-sample.xtce``
     - The sample both examples echo
   * - ``Makefile``, ``../echo-common/echo.mk``
     - Builds, runs and checks; see above
   * - ``README.rst``, ``index.html``
     - This document
   * - ``build/``
     - The C and C++ programs and the echoes

Requirements
------------

Building needs what the top-level build needs: Rust with ``rustfmt``, a
C11 compiler, a C++20 compiler, and Python 3.10 or later, with the
library built for each (``make cpp python`` at the top). ``make html``
needs ``rst2html``, from Docutils.
