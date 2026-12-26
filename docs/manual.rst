=======================
tcs-xtce Manuals
=======================

.. note::

   This is an alpha release of tcs-xtce. It is not fully tested and not
   feature complete. Comments are very welcome, as are people interested in
   collaborating on it. Please open an issue or a pull request at
   https://github.com/vomlehn/tcs-xtce; the contributing guide,
   https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html, says
   how.

**XTCE** (XML Telemetric and Command Exchange) is a standard for
describing the telemetry and command messages that a spacecraft,
instrument or ground system exchanges, published by the Object Management
Group (OMG), at https://www.omg.org/spec/XTCE/, and by CCSDS, as
CCSDS 660.0-B-2. An XTCE document is a mission database: each message's
parameters, their types, units and encodings, and how they are laid out
in packets.

New to tcs-xtce? Start with these two:

`Getting started <getting-started.html>`__
    Installing tcs-xtce and a first program, step by step: describing a
    packet in XTCE, generating code for it, and encoding and decoding it
    in Python, C, C++ and Rust, with what to expect at each step.

`Troubleshooting <troubleshooting.html>`__
    What goes wrong most often, from installing to exchanging data with
    other programs, each entry headed by the message you see.

tcs-xtce works with those documents. It has two programs, each with a
manual of its own:

`The tcs-xtce manual <tcs-xtce.html>`__
    The code generator. From a mission's XTCE document, ``tcs-xtce``
    generates data structures for every packet, with methods that encode
    them to the bytes on the wire and decode them again, in C/C++, Rust
    and Python 3, all writing the same bit-packed bytes. Its code can be
    written without dynamic memory allocation, for flight software. The
    manual is laid out in the order you use it: installing, generating
    code, using the generated code and its runtimes (with the integers of
    any size, the CCSDS time codes of tcsccsds and ``xtce-digest``, which
    tells whether two programs use the same document), the examples, what
    it supports, and last building and testing it yourself.

`The tcs-xtcee manual <tcs-xtcee.html>`__
    The XTCE editor. ``tcs-xtcee`` is a graphical editor for XTCE 1.2 and
    1.3 documents, holding each to the schema OMG published for its
    version and changing a file only where it is edited. It converts
    documents between versions, and shows a packet's layout and encodes
    and decodes packets with the code generator.

`Issues in the XTCE specifications <xtce-issues.html>`__
    The points where XTCE's documents, the OMG specifications and
    schemas of XTCE 1.1, 1.2 and 1.3 and the CCSDS Blue and Green Books
    (1.1's cited as history, as tcs-xtce doesn't read it),
    are undefined, incomplete, ambiguous or contradictory, each with
    every place it appears and a link to what tcs-xtce does about it.

`Differences between XTCE versions <xtce-version-differences.html>`__
    Every place where XTCE 1.2 and 1.3 differ, found by comparing their
    schemas, each sorted by what it means for reading a 1.2 document: the same meaning, a different meaning 1.3 can state, an
    open point, or something 1.3 can't state at all.

`Issues with other XTCE implementations <xtce-implementation-issues.html>`__
    Where other tools that read XTCE, Yamcs, space_packet_parser and the
    documents written for them, depart from XTCE's documents.

`Extensions to XTCE in other implementations <xtce-extensions.html>`__
    The constructs other tools that read XTCE add to it, through
    ``AncillaryData``, outside the schema, or as a meaning given to valid
    XTCE, what each means to its tool, and what tcs-xtce does with it.

`The tcs-xtce design documents <design.html>`__
    How the code generator, its runtimes and the editor work inside, and
    why: each program has a design document of its own.

tcs-xtce is licensed under either of the Apache License, Version 2.0 or
the MIT license, at your option; the manuals say more.
