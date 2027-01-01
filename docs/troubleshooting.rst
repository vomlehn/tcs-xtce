=========================
Troubleshooting tcs-xtce
=========================

What goes wrong most often, in the order you are likely to meet it:
installing, generating code, building the code generated, running it,
exchanging data with other programs, and building tcs-xtce itself. Each
entry starts with what you see, usually the first words of the message,
then says what it means and what to do.

If what you see isn't here, `open an issue
<https://github.com/vomlehn/tcs-xtce/issues>`__ with the command you ran
and all it printed.

.. contents:: Contents
   :depth: 2
   :local:

Installing
==========

"Unable to locate package tcsxtce_0.8.1-1_amd64.deb"
----------------------------------------------------

``apt`` took the file's name for the name of a package in its
repositories. Give the file as a path, starting ``./``:

.. code-block:: sh

   sudo apt install ./tcsxtce_0.8.1-1_amd64.deb ./tcs-xtce_0.8.1-1_amd64.deb

``dnf`` needs the ``./`` too.

"Depends: libc6 (>= 2.35) but ... is to be installed"
-----------------------------------------------------

The system is older than the packages are built for: they need glibc
2.35, which Ubuntu 22.04, Debian 12 and a current Fedora have, or newer.
Upgrade the system, or build tcs-xtce on it yourself (see `Building and
testing <tcs-xtce.html#building-and-testing>`__ in the manual).

"tcs-xtce depends on tcsxtce (= 0.8.1-1); however: Package tcsxtce is not installed"
-------------------------------------------------------------------------------------

``tcs-xtce`` was installed without ``tcsxtce``, or with a different
version of it. Install the two together, of the same version, in one
command, as above.

"tcs-xtce: command not found"
-----------------------------

The commands are in ``/opt/tcs/bin``, which the packages add to your
``PATH`` when you log in, so a shell started before installing doesn't
have it. Log out and in again, or, in the shell you have:

.. code-block:: sh

   . /etc/profile.d/tcs-xtce.sh

``sudo``, cron and other programs that don't start a login shell never
see ``/opt/tcs/bin``. For them, link the commands into
``/usr/local/bin``, which every one of them searches:

.. code-block:: sh

   sudo /opt/tcs/sbin/tcs-xtce-links

From crates.io, ``cargo install`` puts the commands in ``~/.cargo/bin``,
which rustup adds to your ``PATH``; if it didn't, add it.

"No module named 'tcsxtce'"
---------------------------

The packages put the Python packages on the path of the system's own
``python3``, in ``/usr/bin``. Another Python, such as one in a virtual
environment, from pyenv or from conda, doesn't look there. Either run the
system's ``python3``, or tell the other Python where they are:

.. code-block:: sh

   export PYTHONPATH=/opt/tcs/lib/python3/site-packages

or, in a virtual environment, once:

.. code-block:: sh

   echo /opt/tcs/lib/python3/site-packages \
       > "$(python -c 'import site; print(site.getsitepackages()[0])')/tcsxtce.pth"

``pip install tcsxtce`` answers ``No matching distribution found``: PyPI
publication is pending. Until it is done, the Python packages come with
the packages above.

Generating code
===============

``tcs-xtce`` writes its file only if it can generate all of it; whatever
the error, nothing is written. Its messages name the file and the line,
and the item, by its path of SpaceSystems, such as
``/Thermometer/Reading``.

"OUTPUT is required" or "--lang is required"
--------------------------------------------

``tcs-xtce`` takes the XTCE files, then the file to write, then the
language:

.. code-block:: sh

   tcs-xtce mission.xtce mission.h --lang c

The last file named is the one written. If it looks like an XTCE
document, ``tcs-xtce`` stops, saying so, rather than overwrite it: give
the file to write after the XTCE files.

"expected the root element" or "unexpected element"
---------------------------------------------------

The file isn't XTCE as tcs-xtce reads it: it isn't XML at all, or it has
an element where XTCE's schema allows none, such as::

   tcs-xtce: inv.xtce: 10: unexpected element <Bogus>

tcs-xtce reads XTCE 1.3, and holds every document to its schema. A
misspelt element, or one in the wrong place or order, is the usual
cause; so is a document written for XTCE 1.1, which tcs-xtce doesn't
read, or an XTCE 1.2 document read with ``--match-implementation
element-namespace:yamcs``, which reads it as 1.3 without converting it. The line given is where the element is. A document written for Yamcs may use elements the schema
doesn't have, which Yamcs accepts: `Extensions to XTCE in other
implementations <xtce-extensions.html#outside-the-schema>`__ lists them.

"the XTCE 1.3 schema ... isn't on this machine"
-----------------------------------------------

tcs-xtce checks every document against OMG's XTCE 1.3 schema before it
reads it, and OMG doesn't allow the schema to be shipped with tcs-xtce,
so it must be downloaded once. The message gives the address to
download it from, where to save it, and every place it looked. Download
it there:

.. code-block:: sh

   mkdir -p ~/.local/share/tcs-xtcee
   curl -fsSL -o ~/.local/share/tcs-xtcee/xtce-1.3.xsd \
       https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd

or give ``--schema-dir`` naming a directory that holds it as
``xtce-1.3.xsd`` (``schema_dir`` in Python, the ``schema_dir`` argument
of ``xtce_dyn_mission_read_schema`` in C). A file there that isn't the
schema, such as a web page saved in its place, is refused as one
libxml2 can't use: download it again. `Finding OMG's schema
<tcs-xtce.html#finding-omg-s-schema>`__ in the manual says more.

"the XTCE 1.3 schema ... refuses"
---------------------------------

The document breaks a rule of the schema, such as::

   tcs-xtce: mission.xtce: 27: attribute name of <Parameter> is "a b",
   which isn't a name: ...

Each message says what was found, where, what the schema expects there
and how to put it right; where the schema refuses several places, the
first is given with its line and the rest are listed after it. Versions
of tcs-xtce before every document was checked read some documents the
schema refuses, such as one with a value outside its type's range or
pattern, or with an element where the schema allows none; correct the
document as the message says. `Checking documents against OMG's schema
<tcs-xtce.html#checking-documents-against-omg-s-schema>`__ in the manual
says what is checked.

"issues in the XTCE documents"
------------------------------

Followed by a list of issues in the document, each with its line,
such as::

   tcs-xtce: ref.xtce: issues in the XTCE documents:
     ref.xtce: 17:7: unresolved parameter type reference 'Celsius' in /Thermometer: no parameter type of that name exists. [...]

The commonest:

unresolved ... reference
   A name that names nothing, where XTCE's schema requires what it names
   to exist: a parameter's or an argument's type, a type's
   ``baseType``, or a stream a ``CustomStream`` or ``RateInStream``
   names. Any other reference that names nothing is reported as
   unsupported instead (see `"unsupported XTCE constructs"`_). Check
   its spelling and case. A path such as ``CCSDS/Header`` is taken from
   the SpaceSystem the reference is written in; a document written for
   Yamcs may expect it to be looked for further up too, which XTCE
   doesn't do. Write the path from the top, starting ``/``, or from
   where the reference is.

a reference into another file
   A mission split across several files is generated in one run, with
   every file named, those that others build on first:

   .. code-block:: sh

      tcs-xtce common.xtce instrument.xtce instrument.h --lang c

`Issues in the documents <tcs-xtce.html#issues-in-the-documents>`__
in the manual lists every check.

"unsupported XTCE constructs"
-----------------------------

The document is valid XTCE, but uses something tcs-xtce can't do. Each
line names the packet, what it uses, and why, such as::

   tcs-xtce: uns.xtce: unsupported XTCE constructs:
     uns.xtce: 19:7: /Thermometer/Reading: type /Thermometer/Label: a string size from _yamcs_ignore, which names no parameter, is not supported (a Yamcs extension to XTCE; see Extensions to XTCE in other implementations); leave the DynamicValue out

A reference that names nothing is reported here too, where XTCE
doesn't require what it names to exist, such as::

   tcs-xtce: ref.xtce: unsupported XTCE constructs:
     ref.xtce: 20:7: /Thermometer/Reading: unresolved parameter reference 'Temp' in /Thermometer: no parameter of that name exists. [...]

Check its spelling and case, as for `"issues in the XTCE documents"`_.
`References that name nothing
<tcs-xtce.html#references-that-name-nothing>`__ in the manual says
which references are which, and why.

To generate code for the other packets, leaving these out, add
``--skip-unsupported``: each packet left out is named in a warning.
`Not implemented <tcs-xtce.html#not-implemented>`__ lists all that
tcs-xtce can't do, and `Extensions to XTCE in other implementations
<xtce-extensions.html>`__ what other tools add to XTCE that it refuses.

"--resolve-open: no issue ..."
------------------------------

``--resolve-open`` takes ``ISSUE:RESOLUTION`` pairs, and the message
lists the issues there are. Each is a point XTCE leaves open, and its
resolutions are the readings of it tcs-xtce offers: `Resolving open
issues: --resolve-open
<tcs-xtce.html#resolving-open-issues-resolve-open>`__ in the manual lists
them, with which to choose for documents written for Yamcs or
space_packet_parser. Without it, each issue takes its first resolution,
which is right for most documents.

Building and linking C and C++
==============================

"fatal error: tcsxtce.h: No such file or directory"
---------------------------------------------------

The compiler wasn't told where the runtime's header is. Build with
``pkg-config``, which says:

.. code-block:: sh

   cc -std=c11 prog.c -o prog $(pkg-config --cflags --libs tcsxtce)

If ``pkg-config`` says "Package tcsxtce was not found", the shell
doesn't have ``/opt/tcs/lib/pkgconfig`` on ``PKG_CONFIG_PATH``, which
the packages add when you log in: log out and in, or run ``.
/etc/profile.d/tcsxtce.sh``.

"undefined reference to \`xtce_pk_reader_init'"
-----------------------------------------------

The program wasn't linked with the runtime, ``libtcsxtce``: the
``--libs`` of the ``pkg-config`` line above. A program that also reads
XTCE or computes digests links ``tcsxtce-parse`` instead, which holds
``libtcsxtce`` too.

"error while loading shared libraries: libtcsxtce.so.2"
-------------------------------------------------------

The program was built, but the system can't find the library when it
runs. The packages tell the loader about ``/opt/tcs/lib``; with tcs-xtce
installed some other way, such as ``make install-files`` under your home,
either link statically:

.. code-block:: sh

   cc prog.c -o prog $(pkg-config --cflags --libs --static tcsxtce-parse)

or tell the loader where it is:

.. code-block:: sh

   export LD_LIBRARY_PATH=$HOME/lib

Building Rust
=============

Errors in the generated file about ``tcsxtce``
----------------------------------------------

The runtime crate isn't the version of ``tcs-xtce`` that generated the
code. Keep them the same, exactly:

.. code-block:: sh

   cargo add tcsxtce@=0.8.1

``cargo install --list`` shows which ``tcs-xtce`` crates.io gave you;
``dpkg -s tcs-xtce`` or ``rpm -q tcs-xtce``, which the packages did.
When you update one, update the other and generate the code again.

Running the generated code
==========================

Encoding and decoding return an error rather than write or read a bad
packet. Every language gives the same kinds; `Errors
<tcs-xtce.html#errors>`__ in the manual lists them all.

``OutOfRange``
--------------

A value doesn't fit its encoding or its valid range, or a string has a
character whose code point its ``SizeRangeInCharacters`` doesn't allow,
such as::

   value of Sequence is outside its valid range, its encoding, its allowed characters or its restrictionPattern

for a ``Sequence`` of 70000 in 16 bits. Check the value, or widen the
encoding in the XTCE file and generate again.

``Truncated``
-------------

The bytes given to decode end before the packet does::

   packet too short for Temperature

Give decoding the whole packet. When packets are stored one after
another, each needs a length, from a length field in it or kept beside
it, to know where it ends: the `housekeeping example
<../examples/housekeeping/index.html>`__ shows how.

``Mismatch``
------------

The bytes are a packet, but not the one asked for: a restriction, such
as an identifier field's value, doesn't match. Decode them as the
packet's base container to have the generated code find which it is.

Exchanging data with other programs
===================================

The other side decodes different values
---------------------------------------

First check that both sides were built from the same XTCE: run
``xtce-digest`` on each side's file, which prints a digest of what it
means, and compare. Different digests mean different layouts.

If both are the same, and the other side is another XTCE tool, such as
Yamcs, the difference is in how the two read XTCE. The likeliest are
little-endian fields that aren't whole bytes, and
``leastSignificantBitFirst`` fields, which Yamcs and
space_packet_parser lay out differently from XTCE: `Issues with other
XTCE implementations <xtce-implementation-issues.html>`__ says where
each departs, and `How the implementations compare
<tcs-xtce.html#how-the-implementations-compare>`__ which
``--resolve-open`` choices read as each does where XTCE leaves it open.

Building tcs-xtce from source
=============================

"No tcs-helpers checkout at ..."
--------------------------------

The build uses tcs-helpers, the make rules the TCS projects share, from
a checkout of it beside this one. Clone it there:

.. code-block:: sh

   git clone https://github.com/vomlehn/tcs-helpers.git ../tcs-helpers

or give ``TCS_HELPERS=<path>`` on the make line where it is somewhere
else.

A newer stable Rust is out
--------------------------

The build is held to the newest stable Rust, and stops when a newer one
is out. Update it:

.. code-block:: sh

   rustup update stable

"libxml2 isn't installed" or "Unable to find libclang"
------------------------------------------------------

tcs-xtce checks documents with libxml2, and the ``libxml`` crate it
reaches libxml2 through reads libxml2's headers with bindgen, which
needs libclang. Install both, then build again:

.. code-block:: sh

   sudo apt-get install libxml2-dev libclang-dev pkg-config

or, on Fedora and RHEL:

.. code-block:: sh

   sudo dnf install libxml2-devel clang-devel pkgconf-pkg-config

``make install-tools`` installs them with the rest. Where libxml2 is
installed somewhere pkg-config doesn't look, give its ``.pc`` file's
directory in ``PKG_CONFIG_PATH``.

"error while loading shared libraries: libxml2.so"
--------------------------------------------------

A program built with tcs-xtce, or tcs-xtce itself, was run on a machine
without libxml2. Install the library (without its development files):
``libxml2`` on Fedora and RHEL; ``libxml2`` or ``libxml2-16`` on Debian
and Ubuntu, whichever the message's soname names, as ``apt-cache search
libxml2`` lists them. The .deb and .rpm packages bring it in themselves.

A missing tool, or a compiler too old
-------------------------------------

``make install-tools`` installs what the build needs, with ``apt-get``
or ``dnf``, and says what it can't install; ``DRY_RUN=1`` shows what it
would run. The C++ compiler must have ``<expected>``, from C++23: GCC 12
or later. `Building and testing <tcs-xtce.html#building-and-testing>`__
in the manual lists every requirement.
