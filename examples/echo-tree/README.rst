echo-tree
=========

Reads an XTCE document into a tree, then echoes it, writing it back as
XML, by walking the tree, and checks that the echo matches the document,
in Rust, C, C++ and Python. It is a test of the tree, as well as an
example of reading one; `echo-callbacks <../echo-callbacks/index.html>`__
echoes the same document from the reader's callbacks instead.

The library reads the whole document and gives its root, the
``SpaceSystem`` that holds every other element: ``Document::from_bytes``
in Rust, ``xtce_read`` in C and C++, and ``Document.from_bytes`` in
Python. Nothing is echoed while it reads. Then the walk starts at the
root: for each element it writes the start tag, with the attributes from
the element's struct or object, then the element's text or each of its
children, walked in turn, then the end tag.

Each program writes the echo to standard output, then compares it with
the document it read. If they differ, it prints the first line that
differs in each, on standard error, and exits with status 1. The four
programs write the same echo, byte for byte.

What is echoed, and what isn't
------------------------------

The sample, ``../echo-common/echo-sample.xtce``, is about 40 lines of
XTCE 1.3: a header, three parameter types (integer, float and
enumerated) with units and encodings, three parameters, one with
properties, and a container, with text that needs escaping and a
comment. Both examples read it, and in each language share the code
that echoes each kind of element in it, in ``../echo-common``. An
element of a kind it doesn't hold isn't echoed, and the comparison finds
it missing.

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
   Build the programs, run each on the sample, writing its echo to
   ``build/``, fail if an echo doesn't match the sample, and check that
   the four echoes are the same. Where clang is installed, the C program
   is built with clang and with link-time optimization too (see
   ``../lto.mk``). ``make examples`` at the top level runs this.

``rust/target/release/echo-tree FILE.xtce``
   Echo another document, with the Rust program; ``build/echo-tree_c
   FILE.xtce`` and ``build/echo-tree_cxx FILE.xtce`` do the same with the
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
       and the program's main function, shared with echo-callbacks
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
