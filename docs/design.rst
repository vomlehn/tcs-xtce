===============
tcs-xtce Design
===============

How tcs-xtce works inside, and why. Each of its two programs has a design
document of its own, as it has a manual of its own:

`The tcs-xtce design <tcs-xtce-design.html>`__
    The code generator and its runtimes: the XML binding, managed buffers,
    the packet codecs and how they are generated, integers of any size, the
    CCSDS time codes of tcsccsds, ``xtce-digest``, the testing strategy,
    and the limitations and the work still to do.

`The tcs-xtcee design <tcs-xtcee-design.html>`__
    The XTCE editor: how it holds a document to its version's schema and
    keeps the rest of the file as it was written.

`tcs-xtce in Rust <rust-migration-design.html>`__
    Done, but for building the C runtime without Rust's standard
    library: moving the parser, its emitters, the binding generator and
    the Python, C and C++ runtimes and bindings to Rust, with interfaces
    to it in each language, and proving each step by identical output.

`The run-time codec design <runtime-codec-design.html>`__
    Built, as ``tcsxtce_parse::dynxtce``: a codec that reads XTCE while
    a program runs, resolves it
    as the parser does, and packs and unpacks its containers and
    meta-commands with dynamic values, for tools such as expectb that
    are given their XTCE when they run.

`Machinery for XTCE-defined actions <processor-design.html>`__
    A draft for review: a processor that does what XTCE defines over
    time -- algorithms across packets and on timers, values from other
    packets, command verification, constraints, interlocks, parameters
    to set and alarm suspension -- with its alternatives, its UAC points
    and its phases.
`The current value table design <cvt-design.html>`__
    A design for review, not built: a table of every parameter's last
    recorded value, kept from one packet to the next, which conditions
    on parameters a packet doesn't carry read, as the Green Book
    settles; what an entry holds, how it is sized without allocating,
    when it changes, and how threads share it.

How to use each is in its manual: see `the tcs-xtce manuals
<manual.html>`__.

Philosophy
==========

tcs-xtce, like the rest of TCS, is developed primarily with and for Rust.
Its executables are all Rust executables. Its libraries for C, C++ and
Python have the full functionality of its Rust libraries, because they
are simply front ends to them: each language gets everything the Rust
library does, with nothing of its own to write, test or keep in step.
C and C++ have two such libraries, declared by one header, ``tcsxtce.h``:
``libtcsxtce``, the packet runtime, and ``libtcsxtce-parse``, which reads
XTCE, computes digests and is the run-time codec. `tcs-xtce in Rust
<rust-migration-design.html>`__ says how tcs-xtce came to work this way.
