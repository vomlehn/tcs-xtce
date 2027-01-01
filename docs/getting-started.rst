=============================
Getting started with tcs-xtce
=============================

.. contents:: Steps
   :depth: 1
   :local:

What you will do
================

In about fifteen minutes you will:

1. install tcs-xtce;
2. describe a small packet, a thermometer's reading, in XTCE;
3. have ``tcs-xtce`` generate code for it;
4. encode a reading into bytes and decode it again, in Python, C, C++
   and Rust, and see that every language gives the same bytes.

Each step says what to type, what you should see, and how to check that
it worked. If something else happens, `Troubleshooting
<troubleshooting.html>`__ lists what goes wrong most often and what to do
about it.

The commands are for 0.8.1, the release when this was written. For a
later one, put its version in their place: `the releases page
<https://github.com/vomlehn/tcs-xtce/releases>`__ lists them.

1. Install tcs-xtce
===================

tcs-xtce runs on Linux on x86-64. Install it one of two ways:

* **From the packages** (A, below), for every language. The packages
  install on Ubuntu 22.04 or later, Debian 12 or later and a current
  Fedora, and need ``sudo``.
* **From crates.io** (B, below), for Rust alone. It needs a Rust
  toolchain from https://rustup.rs, and libxml2's development files and
  libclang, which tcs-xtce is built against, from the system's packages
  (installing them needs ``sudo`` once): ``libxml2-dev``,
  ``libclang-dev`` and ``pkg-config`` on Debian and Ubuntu,
  ``libxml2-devel``, ``clang-devel`` and ``pkgconf-pkg-config`` on
  Fedora.

Building tcs-xtce yourself is for working on tcs-xtce, and `Building and
testing <tcs-xtce.html#building-and-testing>`__ in the manual says how.

Whichever way, tcs-xtce checks every XTCE document against OMG's XTCE
1.3 schema before it reads it, and OMG doesn't allow the schema to be
shipped with tcs-xtce, so download it once, into the directory where
tcs-xtce looks for it:

.. code-block:: sh

   mkdir -p ~/.local/share/tcs-xtcee
   curl -fsSL -o ~/.local/share/tcs-xtcee/xtce-1.3.xsd \
       https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd

`Finding OMG's schema <tcs-xtce.html#finding-omg-s-schema>`__ in the
manual says where else it may be.

A. From the packages
--------------------

1. Download the two packages, ``tcsxtce``, the libraries that generated
   code runs on, and ``tcs-xtce``, the commands.

   On Debian or Ubuntu:

   .. code-block:: sh

      curl -LO https://github.com/vomlehn/tcs-xtce/releases/download/v0.8.1/tcsxtce_0.8.1-1_amd64.deb
      curl -LO https://github.com/vomlehn/tcs-xtce/releases/download/v0.8.1/tcs-xtce_0.8.1-1_amd64.deb

   On Fedora:

   .. code-block:: sh

      curl -LO https://github.com/vomlehn/tcs-xtce/releases/download/v0.8.1/tcsxtce-0.8.1-1.x86_64.rpm
      curl -LO https://github.com/vomlehn/tcs-xtce/releases/download/v0.8.1/tcs-xtce-0.8.1-1.x86_64.rpm

2. Install both together, so that the installer fetches what they need.
   The ``./`` matters: without it, the installer looks for a package of
   that name in its own repositories, and doesn't find one.

   .. code-block:: sh

      sudo apt install ./tcsxtce_0.8.1-1_amd64.deb ./tcs-xtce_0.8.1-1_amd64.deb

   or, on Fedora:

   .. code-block:: sh

      sudo dnf install ./tcsxtce-0.8.1-1.x86_64.rpm ./tcs-xtce-0.8.1-1.x86_64.rpm

3. Log out and log in again. Everything is installed under ``/opt/tcs``,
   and the packages put ``/opt/tcs/bin`` on your ``PATH`` and
   ``/opt/tcs/lib/pkgconfig`` on ``PKG_CONFIG_PATH`` when you log in. To
   use them in the shell you have now instead, run:

   .. code-block:: sh

      . /etc/profile.d/tcs-xtce.sh
      . /etc/profile.d/tcsxtce.sh

4. Check the installation. Each of these should print what is shown:

   .. code-block:: console

      $ tcs-xtce --help | head -1
      usage: tcs-xtce [-h] [--lang {c,c++,rust,python}] [--prefix PREFIX]
      $ pkg-config --modversion tcsxtce
      0.8.1
      $ python3 -c 'import tcsxtce; print("ok")'
      ok

   If ``tcs-xtce`` isn't found, see `"tcs-xtce: command not found"
   <troubleshooting.html#tcs-xtce-command-not-found>`__; if Python
   can't import ``tcsxtce``, see `"No module named 'tcsxtce'"
   <troubleshooting.html#no-module-named-tcsxtce>`__.

B. From crates.io, for Rust
---------------------------

1. Install the commands into ``~/.cargo/bin``, which rustup put on your
   ``PATH``:

   .. code-block:: sh

      cargo install tcs-xtce@0.8.1

   This builds them, which takes a few minutes.

2. Check:

   .. code-block:: console

      $ tcs-xtce --help | head -1
      usage: tcs-xtce [-h] [--lang {c,c++,rust,python}] [--prefix PREFIX]

The runtime that generated Rust code runs on, the ``tcsxtce`` crate, is
added to each program that uses it, in step 4.

2. Describe a packet
====================

Make a directory to work in, and in it a file named ``thermometer.xtce``
holding:

.. code-block:: xml

   <?xml version="1.0" encoding="UTF-8"?>
   <!-- One packet, Reading: a sequence number and a temperature. -->
   <SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
                name="Thermometer">
     <TelemetryMetaData>
       <ParameterTypeSet>
         <IntegerParameterType name="CountType" signed="false">
           <IntegerDataEncoding sizeInBits="16"/>
         </IntegerParameterType>
         <FloatParameterType name="CelsiusType" sizeInBits="32">
           <UnitSet><Unit>degC</Unit></UnitSet>
           <FloatDataEncoding sizeInBits="32"/>
         </FloatParameterType>
       </ParameterTypeSet>
       <ParameterSet>
         <Parameter name="Sequence" parameterTypeRef="CountType"/>
         <Parameter name="Temperature" parameterTypeRef="CelsiusType"/>
       </ParameterSet>
       <ContainerSet>
         <SequenceContainer name="Reading">
           <EntryList>
             <ParameterRefEntry parameterRef="Sequence"/>
             <ParameterRefEntry parameterRef="Temperature"/>
           </EntryList>
         </SequenceContainer>
       </ContainerSet>
     </TelemetryMetaData>
   </SpaceSystem>

It says three things:

* **Types** (``ParameterTypeSet``): ``CountType`` is an unsigned
  integer sent as 16 bits; ``CelsiusType`` a float in degrees Celsius,
  sent as a 32-bit IEEE 754 float.
* **Parameters** (``ParameterSet``): the values, each of a type:
  ``Sequence`` and ``Temperature``.
* **A packet** (``ContainerSet``): ``Reading`` is ``Sequence`` followed
  by ``Temperature``, 6 bytes in all.

3. Generate code
================

Run ``tcs-xtce`` once for each language you want. It takes the XTCE
file, the file to write and the language:

.. code-block:: sh

   tcs-xtce thermometer.xtce thermometer.py --lang python
   tcs-xtce thermometer.xtce thermometer.h --lang c

Each prints nothing when it succeeds, and writes its file. The C header
serves C and C++ alike. For Rust, the file goes into the program, in
step 4.

If it prints an error instead, `Troubleshooting
<troubleshooting.html#generating-code>`__ says what each kind means. An
error names the file, the line and what is wrong, such as::

   tcs-xtce: thermometer.xtce: issues in the XTCE documents:
     thermometer.xtce: 17:7: unresolved parameter type reference 'Celsius' in /Thermometer: no parameter type of that name exists. [...]

4. Encode and decode
====================

Each program below makes a ``Reading`` with sequence number 1 and a
temperature of 21.5 °C, encodes it, prints the bytes, then decodes them
and prints what it got back. Do whichever languages you like; each
should print the same two lines:

.. code-block:: text

   encoded: 000141ac0000
   decoded: Reading{sequence=1, temperature=21.5}

Python
------

Needs the packages (A). Make ``reading.py`` beside ``thermometer.py``:

.. code-block:: python

   """Encodes a Reading packet, then decodes it again."""

   from tcsxtce.packet import Codec

   from thermometer import Reading

   codec = Codec.for_packet(Reading)
   reading = Reading(sequence=1, temperature=21.5)
   with codec.encode(reading) as view:
       data = bytes(view)
   print("encoded:", data.hex())

   codec.load(data)
   back = codec.decode(Reading)
   print("decoded:", back.describe())

and run it:

.. code-block:: sh

   python3 reading.py

The codec owns the buffers it encodes into and decodes from, made once
and reused for every packet, so encoding gives a view of its buffer,
which ``bytes()`` copies.

C and C++
---------

Needs the packages (A). Make ``reading.c`` beside ``thermometer.h``:

.. code-block:: c

   /* Encodes a Reading packet, then decodes it again. */
   #include <stdio.h>

   #include "thermometer.h"

   int main(void) {
           uint8_t buf[thermometer_Reading_MAX_BYTES];
           thermometer_Reading reading, back;
           xtce_pk_error err;
           char text[128];
           size_t len, i;

           thermometer_Reading_init(&reading);
           reading.sequence = 1;
           reading.temperature = 21.5;
           if (thermometer_Reading_encode(&reading, buf, sizeof buf, &len,
                                          &err))
                   return 1;
           printf("encoded: ");
           for (i = 0; i < len; ++i)
                   printf("%02x", buf[i]);
           printf("\n");

           if (thermometer_Reading_decode(&back, buf, len, &err))
                   return 1;
           thermometer_Reading_describe(&back, text, sizeof text);
           printf("decoded: %s\n", text);
           return 0;
   }

Build it as C, and again as C++, and run each:

.. code-block:: sh

   cc -std=c11 reading.c -o reading $(pkg-config --cflags --libs tcsxtce)
   ./reading
   c++ -std=c++20 -x c++ reading.c -o reading-cxx \
       $(pkg-config --cflags --libs tcsxtce)
   ./reading-cxx

Nothing here allocates memory: ``thermometer_Reading_MAX_BYTES`` is the
most bytes a ``Reading`` can take, so the buffer is an array of that
size. If the build can't find ``tcsxtce.h`` or a function such as
``xtce_pk_reader_init``, see `Building and linking C and C++
<troubleshooting.html#building-and-linking-c-and-c>`__.

Rust
----

Needs ``tcs-xtce`` from either A or B. Make a program, add the runtime
crate at the same version as ``tcs-xtce``, and generate its code into
it:

.. code-block:: sh

   cargo new reading-rs
   cd reading-rs
   cargo add tcsxtce@=0.8.1
   tcs-xtce ../thermometer.xtce src/thermometer.rs --lang rust

Replace ``src/main.rs`` with:

.. code-block:: rust

   //! Encodes a Reading packet, then decodes it again.

   mod thermometer;

   use tcsxtce::packet::Codec;
   use thermometer::Reading;

   fn main() {
       let mut codec = Codec::for_packet::<Reading>();
       let reading = Reading {
           sequence: 1,
           temperature: 21.5,
       };
       let data = codec.encode(&reading).expect("encode").to_vec();
       let hex: String = data.iter().map(|b| format!("{b:02x}")).collect();
       println!("encoded: {hex}");

       codec.load(&data);
       let back: Reading = codec.decode().expect("decode");
       println!("decoded: {back}");
   }

and run it:

.. code-block:: sh

   cargo run

The ``=`` in ``tcsxtce@=0.8.1`` keeps the runtime at exactly the version
of ``tcs-xtce`` that generated the code, which it must match: ``cargo
install --list`` shows the version of a ``tcs-xtce`` from crates.io, and
``dpkg -s tcs-xtce`` or ``rpm -q tcs-xtce`` that of one from the
packages.

5. Read the bytes
=================

``000141ac0000`` is the whole packet, 6 bytes, with nothing added:

* ``0001`` is ``Sequence``, 1, in 16 bits, most significant byte first;
* ``41ac0000`` is ``Temperature``, 21.5 as a 32-bit IEEE 754 float.

There are no field names, tags or lengths in it. A program that reads
it knows the layout because it was generated from the same XTCE file.
``xtce-digest thermometer.xtce`` prints a digest of what the file means,
which two programs can compare to be sure they agree: see `Exchanging
data between programs <tcs-xtce.html#exchanging-data-between-programs>`__.

Where next
==========

* `The examples <tcs-xtce.html#examples>`__: complete programs in all
  four languages, each showing one thing more, such as calibrated values,
  strings, optional fields and arrays.
* `Generating code <tcs-xtce.html#generating-code>`__ and `Using the
  generated code <tcs-xtce.html#using-the-generated-code>`__ in the
  manual: every option, and every type and function the generated code
  has.
* `Troubleshooting <troubleshooting.html>`__: what goes wrong, and what
  to do.
* `What tcs-xtce supports <tcs-xtce.html#what-tcs-xtce-supports>`__:
  which parts of XTCE it implements.
