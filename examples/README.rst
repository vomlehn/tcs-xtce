========
Examples
========

Every example supports all four languages ``tcs-xtce`` generates: C, C++,
Rust and Python 3. The C and C++ versions share one source file.
``make examples`` fails if an example is missing a version, or its
``README.rst``.

Each example is a self-contained directory holding:

* an XTCE file describing some data;
* a small program in each language that uses the code ``tcs-xtce``
  generates from it;
* a ``README.rst`` explaining what the example shows and how to run each
  program, and the ``index.html`` made from it;
* a ``Makefile`` that builds and runs the programs and makes
  ``index.html``.

The generated code isn't kept in git; building an example generates it.
The two echo examples generate no code: they read XTCE with the library
itself, and share their sample and the code that echoes it in
``echo-common``.

Run ``make`` in an example's directory, or ``make examples`` at the top
level. This generates the code, or regenerates it if the XTCE file or
the generator changed, builds and runs the programs (the C one both as C,
against the ``--lang c`` header, and as C++, against the ``--lang c++``
header), and checks that their output is identical.

Run ``make html`` in an example's directory to turn its ``README.rst``
into ``index.html``. Run ``make`` in this directory to do that for this
file and every example's.

.. list-table:: The examples
   :header-rows: 1
   :widths: auto

   * - Example
     - Shows
   * - `echo-callbacks <echo-callbacks/index.html>`__
     - An XTCE document written back as XML from the callbacks the
       reader calls for each element, and checked against the document
   * - `echo-tree <echo-tree/index.html>`__
     - An XTCE document read into a tree, written back as XML by walking
       the tree, and checked against the document
   * - `enum-labels <enum-labels/index.html>`__
     - A status whose mode is an enumeration that its include conditions,
       a derived packet and an alarm all compare by label, so that
       renumbering the modes changes nothing but the bytes
   * - `housekeeping <housekeeping/index.html>`__
     - Status packets with a packet length field, calibrated values and a
       field present only when the heater is on, stored one after another
       in a stream and split apart again
   * - `simple-string <simple-string/index.html>`__
     - A structure holding one string of up to 8 bytes, serialized into
       and deserialized from managed buffers
   * - `split-mission <split-mission/index.html>`__
     - A rover's PUS telemetry described in three documents (data types,
       packet headers and the rover's packets), with types derived by
       ``baseType``, recorded after the digest of the set of documents
   * - `to-from <to-from/index.html>`__
     - Words of varying length, with a leading size tag, written by the
       program in one language and read by the program in another, for
       any pair of C, C++, Rust and Python
   * - `variable-array <variable-array/index.html>`__
     - Two two-dimensional arrays whose dimensions both vary, the lines
       and words of a paragraph, sent one after the other over one TCP
       connection from one thread to another, each after its length
