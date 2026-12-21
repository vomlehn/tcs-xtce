=================================
Issues in the XTCE specifications
=================================

.. contents:: Contents
   :depth: 2
   :local:

Purpose

This is a record of the issues found in the documents that define XTCE
while implementing it in tcs-xtce: the places where they say nothing a
tool needs, say only part of what a tool needs, say something that can
be read more than one way, or say different things in different
places. It is for users of tcs-xtce, who
need to know where its reading is one choice among several, and for
reporting the issues to the bodies that publish XTCE, the Object
Management Group (OMG) and the Consultative Committee for Space Data
Systems (CCSDS).

For each issue it gives the specifics, every place in the documents
where the issue appears, and a link to what tcs-xtce does about it,
which the `tcs-xtce manual <tcs-xtce.html>`__ describes (its section
`Where XTCE is undefined, incomplete, ambiguous or contradictory
<tcs-xtce.html#where-xtce-is-undefined-ambiguous-or-contradictory>`__,
and `Resolving open issues: --resolve-open
<tcs-xtce.html#resolving-open-issues-resolve-open>`__ for the readings
that can be chosen). Where other tools that read XTCE depart from these
documents, `Issues with other XTCE implementations
<xtce-implementation-issues.html>`__ says how; that isn't an issue in
XTCE, and isn't listed here.

The documents
=============

The issues were found in these documents, each called here by the short
name in the first column:

.. list-table:: The documents the issues were found in
   :header-rows: 1
   :widths: 22 50 28

   * - Short name
     - Document
     - Identifier and date
   * - XTCE 1.3 specification
     - OMG, XML Telemetric and Command Exchange (XTCE), Version 1.3
     - formal/26-06-09, March 2026
   * - XTCE 1.3 schema
     - Its normative schema, ``SpaceSystem.xsd``
     - 20250214
   * - XTCE 1.2 specification
     - OMG, XML Telemetric and Command Exchange, Version 1.2
     - formal/18-10-04, January 2019
   * - XTCE 1.2 schema
     - Its normative schema, ``SpaceSystem.xsd``
     - 20180204
   * - XTCE 1.1 specification
     - OMG, XML Telemetric and Command Exchange (XTCE), v1.1
     - formal/2008-03-01, March 2008
   * - XTCE 1.1 schema
     - Its schema
     - 06-11-06 (20061101)
   * - 660.1-G-2
     - CCSDS, XML Telemetric and Command Exchange (XTCE) -- Element
       Description, Informational Report (Green Book), Issue 2
     - CCSDS 660.1-G-2, August 2021
   * - 660.0-B-2
     - CCSDS, XML Telemetric and Command Exchange -- Version 1.2,
       Recommended Standard (Blue Book), Issue 2
     - CCSDS 660.0-B-2, February 2020

The OMG documents are at https://www.omg.org/spec/XTCE/: each version's
specification at ``https://www.omg.org/spec/XTCE/<version>/PDF``, and the
schemas at https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd (1.3),
https://www.omg.org/spec/XTCE/20180204/SpaceSystem.xsd (1.2) and
https://www.omg.org/spec/XTCE/20061101/06-11-06.xsd (1.1). In a checkout
of tcs-xtce, ``make editor`` in ``references/`` fetches all six into that
directory, as ``XTCE-<version>.pdf`` and ``xtce-<version>.xsd``, and
``make references`` in the top directory fetches the latest
specification and schema, as ``XTCE.pdf`` and ``SpaceSystem.xsd``. The
CCSDS documents are at https://public.ccsds.org/Pubs/660x1g2.pdf and
https://public.ccsds.org/Pubs/660x0b2.pdf; tcs-xtce's ``references/``
keeps copies, ``CCSDS-660x1g2.pdf`` and ``CCSDS-660x0b2.pdf``.

The XTCE 1.1 specification reprints its schema in Annex A.2, "Schema
Text" (pp. 19 to 78). Where only the schema addresses an issue, the 1.1
schema's line numbers locate it, and the reprint's page is given in some
entries; "not addressed" for the XTCE 1.1 specification means its text
outside that annex.

660.0-B-2 is CCSDS's adoption of XTCE 1.2: after its own front matter it
reprints the XTCE 1.2 specification (formal/18-10-04), so that page N of
XTCE 1.2 is its page N + 10, and its Annex A, like XTCE 1.2's, gives the
schema only by its address. What it says is what XTCE 1.2 says.

Other documents are cited where they bear on an issue, though they
don't define XTCE and weren't searched as the others were: CCSDS
133.0-B-2, Space Packet Protocol (June 2020), whose conventions for
numbering bits and for spare bits XTCE leaves unstated; W3C, XML Schema
Part 2: Datatypes, Second Edition (October 2004), the version XTCE's
schemas use, and W3C XML Schema Definition Language (XSD) 1.1 Part 2:
Datatypes (April 2012), which define the ``xs:`` types XTCE's values
are written in; and IEEE 754-2019, Standard for Floating-Point
Arithmetic, which defines the double those types hold. They are cited
by section only, as they aren't among tcs-xtce's ``references/``. CCSDS
660.2-G-2, the XTCE Informational Report (February 2021), wasn't
examined.

Kinds of issue
==============

Each issue is of one of four kinds:

* **undefined**: the documents say nothing, so a tool must choose;
* **incomplete**: they address the point but leave part of it unsaid,
  such as a rule given for some cases and not for others, so a tool must
  choose for the rest;
* **ambiguous**: they say something that can be read more than one way,
  and the readings give different bits or values;
* **contradictory**: two statements, in one document or in two (such as
  the schema and a specification's text, or XTCE and the Element
  Description), say different things. An example that the schema
  refuses, or whose text and figures disagree, is counted here too.

Together they are the **issues in XTCE**, of four kinds: undefined,
incomplete, ambiguous and contradictory. Incomplete issues were added as
a kind of their own later. Issues found before then that are
incomplete rather than undefined, such as `undefined 57`_, keep their
kind and number, so that what cites them stays right.

The issues are numbered through each kind, and grouped by area within
it: how bits are laid out; types and encodings; containers and streams;
commands; and alarms, algorithms and names. The numbers don't change
when issues are added, so the tcs-xtce manual and its users can refer to
an issue as, for instance, "undefined 33" or "contradictory 14"; each
issue's anchor in this page is its kind and number, such as
``xtce-issues.html#undefined-33``.

How locations are given
=======================

Each issue lists its locations in every document, in the order of the
table above, and says so where a document doesn't address it.

* For a specification: its section number and title, its printed page
  (the page number in the footer, which for 660.1-G-2 is of the form
  "4-31"), and its table or figure, with a few words quoted to find the
  place.
* For a schema: the name of the type, element or attribute, and the line
  numbers in the file OMG publishes, for each version where they differ.
  Much of XTCE's normative text is in the schema's annotations
  (``xs:documentation``), each of which is one long line.
* Quotations are as the documents give them, spelling included,
  with typographic quotation marks and dashes made plain.

Every issue at a glance
=======================

Each kind's issues in order of number, each with its area and a link to
what tcs-xtce does about it, the reading the tcs-xtce manual gives. The
number leads to the issue itself.

.. list-table:: The undefined issues
   :header-rows: 1
   :widths: 8 56 22 14

   * - No.
     - Issue
     - Area
     - tcs-xtce's reading
   * - `1 <undefined 1_>`__
     - Where bit 0 is
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-1>`__
   * - `2 <undefined 2_>`__
     - Fields of different bit order in one octet
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-2>`__
   * - `3 <undefined 3_>`__
     - ``byteOrder`` for sizes that aren't whole bytes
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-3>`__
   * - `4 <undefined 4_>`__
     - Bit and byte order on strings and binary
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-4>`__
   * - `5 <undefined 5_>`__
     - Binary values that aren't whole bytes
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-5>`__
   * - `6 <undefined 6_>`__
     - The value of bits no entry occupies
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-6>`__
   * - `7 <undefined 7_>`__
     - Containers that don't end on an octet boundary
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-7>`__
   * - `8 <undefined 8_>`__
     - Overlapping entries
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-8>`__
   * - `9 <undefined 9_>`__
     - A value outside any container
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-9>`__
   * - `10 <undefined 10_>`__
     - How a ``FixedValueEntry`` is ordered
     - Bit layout
     - `reading <tcs-xtce.html#reading-undefined-10>`__
   * - `11 <undefined 11_>`__
     - BCD
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-11>`__
   * - `12 <undefined 12_>`__
     - What a string's size tag counts, and what its sizes include
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-12>`__
   * - `13 <undefined 13_>`__
     - Values that a boolean or enumeration doesn't list
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-13>`__
   * - `14 <undefined 14_>`__
     - Rounding to an integer
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-14>`__
   * - `15 <undefined 15_>`__
     - Time types: calibrators, epochs and ``OffsetFrom``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-15>`__
   * - `16 <undefined 16_>`__
     - A calibrator on an enumeration or boolean
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-16>`__
   * - `17 <undefined 17_>`__
     - What a time written in a document means
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-17>`__
   * - `18 <undefined 18_>`__
     - The regular expressions of string types
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-18>`__
   * - `19 <undefined 19_>`__
     - Numbers and times held as text
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-19>`__
   * - `20 <undefined 20_>`__
     - Enumeration ranges that overlap
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-20>`__
   * - `21 <undefined 21_>`__
     - A 1-bit signed integer
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-21>`__
   * - `22 <undefined 22_>`__
     - The precision of calibration
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-22>`__
   * - `23 <undefined 23_>`__
     - Escapes in a string value
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-23>`__
   * - `24 <undefined 24_>`__
     - Which derived container a packet is
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-24>`__
   * - `25 <undefined 25_>`__
     - What an error check covers
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-25>`__
   * - `26 <undefined 26_>`__
     - A check value of another size than its field
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-26>`__
   * - `27 <undefined 27_>`__
     - Checks on a transformed container
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-27>`__
   * - `28 <undefined 28_>`__
     - ``containerEnd`` in a container whose size varies
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-28>`__
   * - `29 <undefined 29_>`__
     - What a stream's settings mean
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-29>`__
   * - `30 <undefined 30_>`__
     - Transforms on data that isn't whole bytes
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-30>`__
   * - `31 <undefined 31_>`__
     - Checksums repeated, compared or assigned
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-31>`__
   * - `32 <undefined 32_>`__
     - A check in a transformed container that covers bytes after it
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-32>`__
   * - `33 <undefined 33_>`__
     - An enumeration or integer that chooses an indirect entry
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-33>`__
   * - `34 <undefined 34_>`__
     - Comparing a value that may be absent
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-34>`__
   * - `35 <undefined 35_>`__
     - Moved to contradictory 79
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-79>`__
   * - `36 <undefined 36_>`__
     - How a received command is recognised
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-36>`__
   * - `37 <undefined 37_>`__
     - What an initialValue gives
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-37>`__
   * - `38 <undefined 38_>`__
     - Criteria other than ``==`` on a command
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-38>`__
   * - `39 <undefined 39_>`__
     - Assignments in an included container
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-39>`__
   * - `40 <undefined 40_>`__
     - The regular expressions of string alarms
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-40>`__
   * - `41 <undefined 41_>`__
     - How kinds of alarm combine
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-41>`__
   * - `42 <undefined 42_>`__
     - Which level a ``CustomAlarm`` raises
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-42>`__
   * - `43 <undefined 43_>`__
     - The level of a value outside every ``AlarmMultiRanges`` range
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-43>`__
   * - `44 <undefined 44_>`__
     - ``minViolations`` and ``minConformance`` with several levels
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-44>`__
   * - `45 <undefined 45_>`__
     - Static alarm ranges that don't nest
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-45>`__
   * - `46 <undefined 46_>`__
     - Raw values no label lists, in an alarm
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-46>`__
   * - `47 <undefined 47_>`__
     - Undefined operations
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-47>`__
   * - `48 <undefined 48_>`__
     - A computed value for an integer or enumeration
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-48>`__
   * - `49 <undefined 49_>`__
     - Comparing floats
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-49>`__
   * - `50 <undefined 50_>`__
     - Ordering enumerations
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-50>`__
   * - `51 <undefined 51_>`__
     - The CRC's ``direction``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-51>`__
   * - `52 <undefined 52_>`__
     - A negative binary size
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-52>`__
   * - `53 <undefined 53_>`__
     - How an array's or an aggregate's JSON ``initialValue`` is read
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-53>`__
   * - `54 <undefined 54_>`__
     - Which SpaceSystem an inherited significance puts at risk
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-54>`__
   * - `55 <undefined 55_>`__
     - ``nextEntry`` before an entry whose size varies
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-55>`__
   * - `56 <undefined 56_>`__
     - An operand that isn't a number
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-56>`__
   * - `57 <undefined 57_>`__
     - Inheriting constraints, an Interlock and alarm suspensions
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-57>`__
   * - `58 <undefined 58_>`__
     - Which SpaceSystem an inherited Interlock holds back
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-58>`__
   * - `59 <undefined 59_>`__
     - What it is to interpret an element
     - Conformance
     - `reading <tcs-xtce.html#reading-undefined-59>`__
   * - `60 <undefined 60_>`__
     - What a block's step may name, and the values it needs
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-60>`__
   * - `61 <undefined 61_>`__
     - What a ``MetaCommandRef`` imports
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-61>`__
   * - `62 <undefined 62_>`__
     - An array ``initialValue`` whose count another value gives
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-62>`__
   * - `63 <undefined 63_>`__
     - A CRC, checksum or XOR in a data encoding
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-63>`__
   * - `64 <undefined 64_>`__
     - The ``initialValue`` of a repeated parameter or argument
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-64>`__
   * - `65 <undefined 65_>`__
     - A type with another kind's data encoding
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-65>`__
   * - `66 <undefined 66_>`__
     - The ``initialValue`` of an entry that holds part of an array
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-66>`__
   * - `67 <undefined 67_>`__
     - Withdrawn; see `contradictory 54`_
     - Types and encodings
     - None
   * - `68 <undefined 68_>`__
     - What ``lastEntryForThisArrayInstance`` means
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-68>`__
   * - `69 <undefined 69_>`__
     - What a ``ParameterSet``'s ``ParameterRef`` includes
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-69>`__
   * - `70 <undefined 70_>`__
     - A SpaceSystem's alias as a step of a reference path
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-70>`__
   * - `71 <undefined 71_>`__
     - A size or count from a value that isn't an integer
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-71>`__
   * - `72 <undefined 72_>`__
     - A size or count from a value with an ``IncludeCondition``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-72>`__
   * - `73 <undefined 73_>`__
     - Another meta-command's ``CommandContainer`` extended
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-73>`__
   * - `74 <undefined 74_>`__
     - An outside check on a field in a transformed container
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-74>`__
   * - `75 <undefined 75_>`__
     - A checksum field that isn't a plain unsigned integer
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-75>`__
   * - `76 <undefined 76_>`__
     - An indirect entry that chooses a checksum field
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-76>`__
   * - `77 <undefined 77_>`__
     - Comparing a whole array or aggregate
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-77>`__
   * - `78 <undefined 78_>`__
     - Ordering booleans, strings and binary data
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-78>`__
   * - `79 <undefined 79_>`__
     - Comparing values of different kinds
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-79>`__
   * - `80 <undefined 80_>`__
     - Moved to contradictory 80
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-80>`__
   * - `81 <undefined 81_>`__
     - Checks and transforms in a command's base containers
     - Commands
     - `reading <tcs-xtce.html#reading-undefined-81>`__
   * - `82 <undefined 82_>`__
     - An alarm in an array that reads an element of the array
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-82>`__
   * - `83 <undefined 83_>`__
     - A checksum field split into segments
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-83>`__
   * - `84 <undefined 84_>`__
     - A stream fed from two places
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-84>`__
   * - `85 <undefined 85_>`__
     - An algorithm's input decoded after the algorithm runs
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-85>`__
   * - `86 <undefined 86_>`__
     - A SpaceSystem named by its own name
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-86>`__
   * - `87 <undefined 87_>`__
     - The repeats of a segment entry with an order
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-87>`__
   * - `88 <undefined 88_>`__
     - A checksum field as an algorithm's input
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-88>`__
   * - `89 <undefined 89_>`__
     - A context's run of alarm samples while another context applies
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-89>`__
   * - `90 <undefined 90_>`__
     - What a negative ``instance`` refers to
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-90>`__
   * - `91 <undefined 91_>`__
     - A relative path not found from its own SpaceSystem
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-91>`__
   * - `92 <undefined 92_>`__
     - A packet longer than its container
     - Containers and streams
     - `planned <tcs-xtce.html#planned-undefined-92>`__
   * - `93 <undefined 93_>`__
     - Who fills in an error check's field when encoding
     - Containers and streams
     - `planned <tcs-xtce.html#planned-undefined-93>`__
   * - `94 <undefined 94_>`__
     - No context and no default calibrator
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-94>`__
   * - `96 <undefined 96_>`__
     - A value outside a spline that doesn't extrapolate
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-96>`__
   * - `97 <undefined 97_>`__
     - A value given for an entry left out
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-97>`__
   * - `98 <undefined 98_>`__
     - A float value too large for its encoding
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-98>`__
   * - `99 <undefined 99_>`__
     - A number too large for a double
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-99>`__
   * - `100 <undefined 100_>`__
     - An algorithm's output as a raw or an engineering value
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-100>`__
   * - `101 <undefined 101_>`__
     - The first name of an absolute path
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-101>`__
   * - `102 <undefined 102_>`__
     - A terminated string with no terminator within its size
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-102>`__
   * - `103 <undefined 103_>`__
     - Two inputs of one ``InputSet`` with one name
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-103>`__
   * - `104 <undefined 104_>`__
     - An error check that names no field for its value
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-104>`__
   * - `118 <undefined 118_>`__
     - Spline points out of raw order, or two at one raw value
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-118>`__
   * - `119 <undefined 119_>`__
     - What a false ``ValidityCondition`` does
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-119>`__
   * - `124 <undefined 124_>`__
     - The characters of a value shown by its ``NumberFormat``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-124>`__
   * - `125 <undefined 125_>`__
     - How scientific and engineering notation are written
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-125>`__
   * - `126 <undefined 126_>`__
     - The prefix and suffix of zero
     - Types and encodings
     - `reading <tcs-xtce.html#reading-undefined-126>`__
   * - `127 <undefined 127_>`__
     - A ``CustomAlgorithm`` without a ``TriggerSet``
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-127>`__
   * - `128 <undefined 128_>`__
     - What a ``triggerRate`` does to a firing beyond it
     - Alarms, algorithms and names
     - `planned <tcs-xtce.html#planned-undefined-128>`__
   * - `129 <undefined 129_>`__
     - A parameter read before any value of it has come
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-129>`__
   * - `130 <undefined 130_>`__
     - Algorithms whose outputs trigger each other in a loop
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-130>`__
   * - `131 <undefined 131_>`__
     - A ``MathOperation`` that leaves more than one value
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-undefined-131>`__
   * - `138 <undefined 138_>`__
     - What ``perContainerUpdate`` counts, and a rate with one bound
     - Containers and streams
     - `planned <tcs-xtce.html#planned-undefined-138>`__
   * - `140 <undefined 140_>`__
     - The order of several checks in one ``ErrorDetectCorrect``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-undefined-140>`__

.. list-table:: The incomplete issues
   :header-rows: 1
   :widths: 8 56 22 14

   * - No.
     - Issue
     - Area
     - tcs-xtce's reading
   * - `1 <incomplete 1_>`__
     - A binary ``initialValue`` whose size another value gives
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-1>`__
   * - `2 <incomplete 2_>`__
     - A binary ``initialValue`` shorter than its size
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-2>`__
   * - `3 <incomplete 3_>`__
     - A value of a type without a data encoding in a packet
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-3>`__
   * - `4 <incomplete 4_>`__
     - How long a day, a month and a year are
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-4>`__
   * - `5 <incomplete 5_>`__
     - XInclude
     - Documents
     - `reading <tcs-xtce.html#reading-incomplete-5>`__
   * - `6 <incomplete 6_>`__
     - How many bits binary data that isn't whole bytes occupies
     - Bit layout
     - `reading <tcs-xtce.html#reading-incomplete-6>`__
   * - `7 <incomplete 7_>`__
     - Encoding a container whose ``RestrictionCriteria`` fixes values
     - Containers and streams
     - `planned <tcs-xtce.html#planned-incomplete-7>`__
   * - `8 <incomplete 8_>`__
     - Extrapolating a spline
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-8>`__
   * - `11 <incomplete 11_>`__
     - Showing a value as text by its ``NumberFormat``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-11>`__
   * - `13 <incomplete 13_>`__
     - More integer digits than ``maximumIntegerDigits``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-13>`__
   * - `14 <incomplete 14_>`__
     - A ``minimumIntegerDigits`` of 0
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-14>`__
   * - `15 <incomplete 15_>`__
     - The prefix and suffix of a two's complement value
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-15>`__
   * - `16 <incomplete 16_>`__
     - The size of a two's complement without an integer encoding
     - Types and encodings
     - `reading <tcs-xtce.html#reading-incomplete-16>`__
   * - `17 <incomplete 17_>`__
     - When an alarm that reads another parameter is evaluated again
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-incomplete-17>`__
   * - `18 <incomplete 18_>`__
     - A change alarm before enough samples exist
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-incomplete-18>`__
   * - `19 <incomplete 19_>`__
     - A sample between those a change alarm judges
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-incomplete-19>`__
   * - `21 <incomplete 21_>`__
     - Where a message's ``MatchCriteria`` find their values
     - Containers and streams
     - `reading <tcs-xtce.html#reading-incomplete-21>`__

.. list-table:: The ambiguous issues
   :header-rows: 1
   :widths: 8 56 22 14

   * - No.
     - Issue
     - Area
     - tcs-xtce's reading
   * - `1 <ambiguous 1_>`__
     - What ``bitOrder`` means
     - Bit layout
     - `reading <tcs-xtce.html#reading-ambiguous-1>`__
   * - `2 <ambiguous 2_>`__
     - ``bitOrder`` and ``byteOrder`` together
     - Bit layout
     - `reading <tcs-xtce.html#reading-ambiguous-2>`__
   * - `3 <ambiguous 3_>`__
     - ``FixedValueEntry`` values
     - Bit layout
     - `reading <tcs-xtce.html#reading-ambiguous-3>`__
   * - `4 <ambiguous 4_>`__
     - Array and aggregate layout
     - Bit layout
     - `reading <tcs-xtce.html#reading-ambiguous-4>`__
   * - `5 <ambiguous 5_>`__
     - ``ThisParameterOperand`` in a calibrator
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-5>`__
   * - `6 <ambiguous 6_>`__
     - Spline orders above 1
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-6>`__
   * - `7 <ambiguous 7_>`__
     - An array's ``StartingIndex``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-7>`__
   * - `8 <ambiguous 8_>`__
     - Boolean values written in a document
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-8>`__
   * - `9 <ambiguous 9_>`__
     - A container's ``SizeInBits``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-9>`__
   * - `10 <ambiguous 10_>`__
     - The Check state
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-10>`__
   * - `11 <ambiguous 11_>`__
     - What ``reflectData`` reflects
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-11>`__
   * - `12 <ambiguous 12_>`__
     - Which names share a namespace
     - Commands
     - `reading <tcs-xtce.html#reading-ambiguous-12>`__
   * - `13 <ambiguous 13_>`__
     - Inclusive bounds of alarm ranges
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-13>`__
   * - `14 <ambiguous 14_>`__
     - What ``disabled`` cuts short
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-14>`__
   * - `15 <ambiguous 15_>`__
     - Algorithms of one name defined in place
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-15>`__
   * - `16 <ambiguous 16_>`__
     - Which SpaceSystems an algorithm's name spans
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-16>`__
   * - `17 <ambiguous 17_>`__
     - Whether the name or an ``ExternalAlgorithmSet`` says which code an algorithm is
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-17>`__
   * - `18 <ambiguous 18_>`__
     - How the JSON ``initialValue`` of an array of several dimensions is laid out
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-18>`__
   * - `19 <ambiguous 19_>`__
     - Whether a block and a meta-command may share a name
     - Commands
     - `reading <tcs-xtce.html#reading-ambiguous-19>`__
   * - `20 <ambiguous 20_>`__
     - Which bits of a container a segment holds
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-20>`__
   * - `21 <ambiguous 21_>`__
     - When a CRC's ``InitRemainder`` is applied
     - Containers and streams
     - `planned <tcs-xtce.html#planned-ambiguous-21>`__
   * - `22 <ambiguous 22_>`__
     - A boolean's engineering value
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-22>`__
   * - `23 <ambiguous 23_>`__
     - A calibrator's operand naming the calibrated value of its own
       parameter
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-23>`__
   * - `24 <ambiguous 24_>`__
     - Which container a packet is when its base isn't abstract
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-24>`__
   * - `25 <ambiguous 25_>`__
     - What a float type's ``sizeInBits`` means
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-25>`__
   * - `26 <ambiguous 26_>`__
     - Whether the middle of an outside ``AlarmMultiRanges`` range is
       normal
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-26>`__
   * - `103 <ambiguous 103_>`__
     - The fraction digits without ``maximumFractionDigits``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-103>`__
   * - `104 <ambiguous 104_>`__
     - What counts as an update for an ``OnParameterUpdateTrigger``
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-104>`__
   * - `105 <ambiguous 105_>`__
     - An ``OnContainerUpdateTrigger`` on a base container
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-105>`__
   * - `106 <ambiguous 106_>`__
     - An algorithm's ``triggerContainer``
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-ambiguous-106>`__
   * - `107 <ambiguous 107_>`__
     - Values for the copies of a repeated entry
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-107>`__
   * - `108 <ambiguous 108_>`__
     - What a NUL is in UTF-16 and UTF-32
     - Types and encodings
     - `reading <tcs-xtce.html#reading-ambiguous-108>`__
   * - `109 <ambiguous 109_>`__
     - What ``reflectRemainder`` does to a CRC's remainder
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-109>`__
   * - `110 <ambiguous 110_>`__
     - Whether a ``BlockMetaCommand`` is one packet or one per step
     - Commands
     - `reading <tcs-xtce.html#reading-ambiguous-110>`__
   * - `114 <ambiguous 114_>`__
     - What ``badFramesToAutoInvert`` counts
     - Containers and streams
     - `reading <tcs-xtce.html#reading-ambiguous-114>`__

.. list-table:: The contradictory issues
   :header-rows: 1
   :widths: 8 56 22 14

   * - No.
     - Issue
     - Area
     - tcs-xtce's reading
   * - `1 <contradictory 1_>`__
     - A character set's own byte order and ``byteOrder``
     - Bit layout
     - `reading <tcs-xtce.html#reading-contradictory-1>`__
   * - `2 <contradictory 2_>`__
     - A container's ``BinaryEncoding``
     - Bit layout
     - `reading <tcs-xtce.html#reading-contradictory-2>`__
   * - `3 <contradictory 3_>`__
     - The form of a byte order list
     - Bit layout
     - `reading <tcs-xtce.html#reading-contradictory-3>`__
   * - `4 <contradictory 4_>`__
     - The character sets
     - Bit layout
     - `reading <tcs-xtce.html#reading-contradictory-4>`__
   * - `5 <contradictory 5_>`__
     - A location example
     - Bit layout
     - `reading <tcs-xtce.html#reading-contradictory-5>`__
   * - `6 <contradictory 6_>`__
     - Float formats and sizes
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-6>`__
   * - `7 <contradictory 7_>`__
     - More than one size on a string
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-7>`__
   * - `8 <contradictory 8_>`__
     - What ``SizeRangeInCharacters`` restricts
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-8>`__
   * - `9 <contradictory 9_>`__
     - Inheriting a type through ``baseType``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-9>`__
   * - `10 <contradictory 10_>`__
     - An enumeration's value written as a number
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-10>`__
   * - `11 <contradictory 11_>`__
     - A value too large for what it is compared with
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-11>`__
   * - `12 <contradictory 12_>`__
     - Whether a time type needs an encoding
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-12>`__
   * - `13 <contradictory 13_>`__
     - A context with no calibrator
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-13>`__
   * - `14 <contradictory 14_>`__
     - ``ErrorDetectCorrect`` in a data encoding
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-14>`__
   * - `15 <contradictory 15_>`__
     - ``RepeatEntry`` ``Count``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-15>`__
   * - `16 <contradictory 16_>`__
     - ``RepeatEntry`` ``Offset``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-16>`__
   * - `17 <contradictory 17_>`__
     - Criteria on a derived container's own entries
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-17>`__
   * - `18 <contradictory 18_>`__
     - ``NextContainer``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-18>`__
   * - `19 <contradictory 19_>`__
     - ``IndirectParameterRefEntry``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-19>`__
   * - `20 <contradictory 20_>`__
     - Segment ``order``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-20>`__
   * - `21 <contradictory 21_>`__
     - ``idlePattern``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-21>`__
   * - `22 <contradictory 22_>`__
     - Including an abstract container that others derive from
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-22>`__
   * - `23 <contradictory 23_>`__
     - Referring to a meta-command's ``CommandContainer``
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-23>`__
   * - `24 <contradictory 24_>`__
     - Whether ``ArgumentAssignmentList`` is required
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-24>`__
   * - `25 <contradictory 25_>`__
     - Inheriting a ``CommandContainer``
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-25>`__
   * - `26 <contradictory 26_>`__
     - The default of ``minConformance``
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-26>`__
   * - `27 <contradictory 27_>`__
     - Change alarms: absolute or signed
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-27>`__
   * - `28 <contradictory 28_>`__
     - Instance 0
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-28>`__
   * - `29 <contradictory 29_>`__
     - Where an unqualified name is looked for
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-29>`__
   * - `30 <contradictory 30_>`__
     - The math operators
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-30>`__
   * - `31 <contradictory 31_>`__
     - What a math algorithm is
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-31>`__
   * - `32 <contradictory 32_>`__
     - What a name may hold
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-32>`__
   * - `33 <contradictory 33_>`__
     - The default ``rangeForm``
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-33>`__
   * - `34 <contradictory 34_>`__
     - A received value outside its ``ValidRange``
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-34>`__
   * - `35 <contradictory 35_>`__
     - Whether ``ValidRange`` applies to raw or calibrated values
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-35>`__
   * - `36 <contradictory 36_>`__
     - Table 4-6's title says unsigned, its rows signed
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-36>`__
   * - `37 <contradictory 37_>`__
     - Table 4-1's ``@initialValue`` row
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-37>`__
   * - `38 <contradictory 38_>`__
     - ``useCalibratedValue="false"`` for parameters and commands
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-38>`__
   * - `39 <contradictory 39_>`__
     - The default ``oneStringValue`` and ``zeroStringValue``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-39>`__
   * - `40 <contradictory 40_>`__
     - What an ``Epoch`` may be
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-40>`__
   * - `41 <contradictory 41_>`__
     - Escapes in a string ``initialValue``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-41>`__
   * - `42 <contradictory 42_>`__
     - Element Description examples the schema refuses
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-42>`__
   * - `43 <contradictory 43_>`__
     - The stream example's sync pattern
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-43>`__
   * - `44 <contradictory 44_>`__
     - An ``IncludeCondition`` the 5.5 example doesn't have
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-44>`__
   * - `45 <contradictory 45_>`__
     - "Otherwise it is always included"
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-45>`__
   * - `46 <contradictory 46_>`__
     - Integer constants in a comparison
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-46>`__
   * - `47 <contradictory 47_>`__
     - The names of the integer encodings
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-47>`__
   * - `48 <contradictory 48_>`__
     - Slips in the Element Description
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-48>`__
   * - `49 <contradictory 49_>`__
     - Who maps an enumeration's values to labels
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-49>`__
   * - `50 <contradictory 50_>`__
     - The order of an array's elements
     - Bit layout
     - `reading <tcs-xtce.html#reading-contradictory-50>`__
   * - `51 <contradictory 51_>`__
     - Which types may have a ``baseType``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-51>`__
   * - `52 <contradictory 52_>`__
     - Calibrators as named and aliased items
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-52>`__
   * - `53 <contradictory 53_>`__
     - ``changeThreshold`` called a flag
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-53>`__
   * - `54 <contradictory 54_>`__
     - What ``signed`` means, and its values
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-54>`__
   * - `55 <contradictory 55_>`__
     - A ``UTF-16`` example without room for its mark
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-55>`__
   * - `56 <contradictory 56_>`__
     - A parameter without a ``dataSource``
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-56>`__
   * - `57 <contradictory 57_>`__
     - Which way a command's calibrator runs
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-57>`__
   * - `58 <contradictory 58_>`__
     - Where an array's dimensions are sized
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-58>`__
   * - `59 <contradictory 59_>`__
     - The form of a CRC's polynomial
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-59>`__
   * - `60 <contradictory 60_>`__
     - A message's container and its ``BaseContainer``
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-60>`__
   * - `61 <contradictory 61_>`__
     - The inheritance example's abstract packet
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-61>`__
   * - `62 <contradictory 62_>`__
     - ``SystemName`` on an argument
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-62>`__
   * - `63 <contradictory 63_>`__
     - The significance levels, and what they mean
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-63>`__
   * - `64 <contradictory 64_>`__
     - Which way a transmission constraint works
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-64>`__
   * - `65 <contradictory 65_>`__
     - A transmission constraint's ``timeOut``
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-65>`__
   * - `66 <contradictory 66_>`__
     - Inheriting constraints, verifiers and parameters to set
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-66>`__
   * - `67 <contradictory 67_>`__
     - ``verificationProgressPercentage`` at other stages
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-67>`__
   * - `68 <contradictory 68_>`__
     - What a verifier's ``ContainerRef`` means
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-68>`__
   * - `69 <contradictory 69_>`__
     - The Header's ``validationStatus``
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-69>`__
   * - `70 <contradictory 70_>`__
     - Aliases in references
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-70>`__
   * - `71 <contradictory 71_>`__
     - ``spanOfInterestInSamples`` for a change per second
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-71>`__
   * - `72 <contradictory 72_>`__
     - Argument types and command parameter types of one name
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-72>`__
   * - `73 <contradictory 73_>`__
     - A fixed string with neither a terminator nor a size tag
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-73>`__
   * - `74 <contradictory 74_>`__
     - Whether a base meta-command's significance adds to its own
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-74>`__
   * - `75 <contradictory 75_>`__
     - Where a base meta-command's parameters to set go
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-75>`__
   * - `76 <contradictory 76_>`__
     - How a block's step gives argument values
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-76>`__
   * - `77 <contradictory 77_>`__
     - An aggregate member that is an array
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-77>`__
   * - `79 <contradictory 79_>`__
     - A condition on a value that comes later
     - Containers and streams
     - `reading <tcs-xtce.html#reading-contradictory-79>`__
   * - `80 <contradictory 80_>`__
     - A ``CommandContainer`` extending another than its
       ``BaseMetaCommand``'s
     - Commands
     - `reading <tcs-xtce.html#reading-contradictory-80>`__
   * - `81 <contradictory 81_>`__
     - How an argument type's ``ValidRangeSet`` inherits
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-81>`__
   * - `82 <contradictory 82_>`__
     - Which of an alarm's contexts gives its level
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-82>`__
   * - `83 <contradictory 83_>`__
     - Whether a run of alarm samples crosses a change of context
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-83>`__
   * - `86 <contradictory 86_>`__
     - A polynomial's terms by place or by exponent
     - Types and encodings
     - `reading <tcs-xtce.html#reading-contradictory-86>`__
   * - `88 <contradictory 88_>`__
     - ``spanOfInterestInSamples`` above 1
     - Alarms, algorithms and names
     - `reading <tcs-xtce.html#reading-contradictory-88>`__

Undefined
=========

Conformance
-----------

.. _undefined 59:

Undefined 59: What it is to interpret an element
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's conformance clause asks compliant software to
"interpret and/or generate" the elements the schema requires, and fully
compliant software any compliant database, but doesn't say what
interpreting is. For an element that tells a ground system what to do,
such as a transmission constraint or an interlock, it may mean acting on
it, or only reading and understanding it, leaving the acting to other
software.

Locations:

* XTCE 1.3 specification: clause 2, "Conformance", p. 1: "Fully compliant
  implementing software will interpret and/or generate any databases
  compliant with this specification. Compliant implementing software will
  interpret and/or generate all database elements required by the
  schema."
* XTCE 1.3 schema: not addressed.
* XTCE 1.2 specification: the same, clause 2, p. 1.
* XTCE 1.2 schema: not addressed.
* XTCE 1.1 specification: clause 2, "Conformance", p. 1.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: not addressed.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 59 in the manual
<tcs-xtce.html#reading-undefined-59>`__.

Why no option: nothing tcs-xtce encodes, decodes or refuses depends on what
interpreting means, as it acts on no element that tells a ground system what to
do; an option would select nothing it does.

Bit layout
----------

.. _undefined 1:

Undefined 1: Where bit 0 is
~~~~~~~~~~~~~~~~~~~~~~~~~~~

"Each container starts at bit 0", but XTCE doesn't say which bit of the
first octet that is, nor that a container's bits are numbered in the order
they are sent.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (line 585), its
  annotation (line 587): "Each container starts at bit 0, thus
  "containerStart" is an offset from 0".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``LocationInContainerInBitsType``
  (lines 548 and 550). ``ParityType`` (lines 3961 and 3963) adds "Bit
  position starts with 'zero'", again without saying which bit that is
  (1.3's ``ParityType``, line 4197, drops it).
* XTCE 1.1 specification: Annex A (A.2 Schema Text) has the 1.1 schema's
  wording: p. 26, ``LocationInContainerInBits``, "If no LocationInContainer
  value is given, the entry is assumed to begin immediately after the
  previous entry", with no bit 0; p. 65, ``Parity``, "Bit position starts
  with 'zero'".
* XTCE 1.1 schema: not addressed; ``SequenceEntryType``'s
  ``LocationInContainerInBits`` (lines 361 and 363) has no such
  annotation. ``ErrorDetectCorrectType``'s ``Parity`` (lines 2501 and
  2503): "Bit position starts with 'zero'".
* 660.1-G-2: 4.3.4.8.10.2.2, "referenceLocation Attribute", p. 4-148:
  "The containerStart address is calculated from zero"; 5.3.2.2.3,
  "Example #2--ContainerStart", p. 5-4: "absolute addressing from zero
  from the start of the container"; neither says which bit is zero. The
  nearest is the parity offsets of 4.3.2.2.5.3, "ErrorDetectCorrect
  Element", p. 4-25, counted in the order sent: "offset=0: the first bit
  in the stream of the item".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.
* CCSDS 133.0-B-2 (Space Packet Protocol, not an XTCE document): section
  1.6.3, page not checked: "The first bit in the field to be transmitted
  (i.e., the most left justified when drawing a figure) is defined to be
  'Bit 0'".

tcs-xtce's reading: `undefined 1 in the manual
<tcs-xtce.html#reading-undefined-1>`__.

Why no option: the Element Description numbers a container's bits in the order
they are sent, defining ``bitOrder`` by which bit comes first in the stream
(4.3.2.2.5.2, p. 4-24), counting parity offsets from the first bit sent
(4.3.2.2.5.3, p. 4-25) and placing entries one after another with no gap
(4.3.4.8.10.2.2, pp. 4-147 and 4-148), so bit 0 can only be the first bit sent.

Differences between XTCE versions that bear on it: `1112-406
<xtce-version-differences.html#v1112-406>`__.

.. _undefined 2:

Undefined 2: Fields of different bit order in one octet
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Every encoding has a ``bitOrder``, most or least significant bit first,
but XTCE doesn't say whether two entries of different bit order may share
an octet, nor, if they may, which of the octet's bits each occupies.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: each
  encoding "specifies the bit order", nothing more.
* XTCE 1.3 schema: ``BitOrderType`` (line 3821): "Defines two bit-order
  types: most significant bit first and least significant bit first";
  ``DataEncodingType``'s ``bitOrder`` (lines 3987 and 3989): "Describes
  the bit ordering of the encoded value."
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``BitOrderType`` (line 3660), the same annotation;
  ``DataEncodingType``'s ``bitOrder`` (line 3759) has no annotation.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", pp. 8-9: each
  encoding "specifies the bit order"; Annex A, p. 60, ``bitOrder`` with
  no annotation.
* XTCE 1.1 schema: ``DataEncodingType``'s ``bitOrder`` (line 2159), an
  anonymous enumeration with no annotation.
* 660.1-G-2: 4.3.2.2.5.2, "bitOrder Attribute", p. 4-24: "whether the
  Most Significant Bit (MSB) or Least Significant Bit (LSB) is the first
  bit in the stream", for one value only.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 2 in the manual
<tcs-xtce.html#reading-undefined-2>`__.

.. _undefined 3:

Undefined 3: ``byteOrder`` for sizes that aren't whole bytes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE describes big and little endian, and byte lists "viewed as
representing memory", only for whole bytes. Nothing says what byte order
means for a value of, say, 12 or 20 bits: where its shorter group goes,
or whether such a value has a byte order at all. The 1.1 schema's list
was instead in "stream order". Nor does anything say how a
``leastSignificantBitFirst`` value of such a size is laid out, in either
byte order: whether its bits are reversed as one string, or in groups of
8 from its start; the same holds for a string's size tag of such a size,
which is "an unsigned Integer" in the string's encoding, and for binary
data of such a size, which is no integer, so has no most significant bit
for either to start from.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "The byte
  order in the case of multi byte integers can also be specified".
* XTCE 1.3 schema: ``ByteOrderCommonType`` (line 4609): "most significant
  byte first (also known as big endian) and least significant byte first
  (also known as little endian)"; ``ByteOrderArbitraryType`` (lines 4618
  and 4620): "The list is viewed as representing memory, the first item in
  the list is address 0"; ``DataEncodingType``'s ``byteOrder`` (lines 3992
  and 3994): "Describes the endianness of the encoded value."
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``ByteOrderCommonType`` (line 4335) and
  ``ByteOrderArbitraryType`` (lines 4344 and 4346), the same annotations;
  ``DataEncodingType``'s ``byteOrder`` (line 3760) has none.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8: "The byte
  order in the case of multi byte integers can also be specified"; Annex A,
  p. 60, ``ByteOrderList``: "Used to describe an arbitrary byte order in
  multibyte parameters"; p. 63, ``ByteOrderType``: "the order of the bytes
  is in stream order".
* XTCE 1.1 schema: ``DataEncodingType``'s ``ByteOrderList`` (lines 2153
  and 2155): "Used to describe an arbitrary byte order in multibyte
  parameters. First byte in list is the first in the stream";
  ``ByteOrderType`` (lines 2363 and 2365): "An ordered list of bytes where
  the order of the bytes is in stream order".
* 660.1-G-2: 4.3.2.2.5.4, "ByteOrder Attribute", pp. 4-25 to 4-26: "the
  first Byte element in the list corresponds to the first item in the
  stream", with a 24-bit example; nothing on sizes that aren't whole
  bytes.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 3 in the manual
<tcs-xtce.html#reading-undefined-3>`__.

.. _undefined 4:

Undefined 4: Bit and byte order on strings and binary
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``bitOrder`` and ``byteOrder`` are on every encoding, strings and binary
included, but XTCE describes them only for numbers. It doesn't say what
they mean for a string's bytes or code units, for its size tag, or for
binary data.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "StringEncoding: specifies the bit order" and "BinaryDataEncoding:
  specifies the bit order", nothing more.
* XTCE 1.3 schema: ``DataEncodingType`` (line 3976), the parent of
  ``StringDataEncodingType`` and ``BinaryDataEncodingType``: ``bitOrder``
  (line 3987), "Describes the bit ordering of the encoded value", and
  ``byteOrder`` (line 3992), "Describes the endianness of the encoded
  value"; ``LeadingSizeType`` (lines 4185 and 4187): "SizeTag must be an
  unsigned Integer", with no order.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``DataEncodingType`` (line 3752), ``bitOrder`` and
  ``byteOrder`` (lines 3759 and 3760) without annotations;
  ``LeadingSizeType`` (lines 3949 and 3951), the same annotation.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9:
  "StringEncoding: specifies the bit order" and "BinaryDataEncoding:
  specifies the bit order"; Annex A, p. 60, ``ByteOrderList`` "in
  multibyte parameters".
* XTCE 1.1 schema: ``DataEncodingType`` (line 2147): ``ByteOrderList``
  (lines 2153 and 2155), "in multibyte parameters", and ``bitOrder``
  (line 2159); ``LeadingSize`` (lines 2259 and 2261), "SizeTag must be an
  unsigned Integer".
* 660.1-G-2: 4.3.2.2.5.1, "General", p. 4-24: "All DataEncodings share
  the same parent schema type (DataEncodingType)"; 4.3.2.2.5.5.2,
  "encoding Attribute", p. 4-28: "Where the byte order is applicable, it
  may conflict with the byteOrder attribute"; 4.3.2.2.5.5.6,
  "SizeInBits/LeadingSize Element", p. 4-29: "The size should always be
  interpreted as an unsigned integer", with no order.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 4 in the manual
<tcs-xtce.html#reading-undefined-4>`__.

.. _undefined 5:

Undefined 5: Binary values that aren't whole bytes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE allows a binary encoding of any ``SizeInBits``, and its initial
values are ``hexBinary``, whole bytes whose "Extra bits are truncated from
the MSB (leftmost)". Nothing says how the bits of a binary value that
isn't whole bytes map to bytes when it is decoded or encoded, nor so what
a string type held as such binary data holds, its text being whole
bytes.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "BinaryDataEncoding: specifies the bit order, the size in bits".
* XTCE 1.3 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (lines
  3863 and 3865): "Number of bits this value occupies on the stream being
  encoded/decoded"; ``BinaryDataType``'s ``initialValue`` (lines 3363 and
  3365): "Extra bits are truncated from the MSB (leftmost)".
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (lines
  3702 and 3704) and ``BinaryDataType``'s ``initialValue`` (lines 3210 and
  3212), the same annotations.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9; Annex A,
  p. 57, ``BinaryDataType``'s ``initialValue``: "Extra bits are truncated
  from the MSB (leftmost)".
* XTCE 1.1 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (line
  2289), no annotation; ``BinaryDataType``'s ``initialValue`` (lines 1987
  and 1989): "Extra bits are truncated from the MSB (leftmost)".
* 660.1-G-2: 4.3.2.5.2, "Uncalibrated ParameterTypes", Table 4-10,
  "Settings for Uncalibrated BinaryParameterType", p. 4-114: a binary
  ``SizeInBits`` of "1+", with an example of 255 bits; nothing on how the
  bits map to bytes.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 5 in the manual
<tcs-xtce.html#reading-undefined-5>`__.

.. _undefined 6:

Undefined 6: The value of bits no entry occupies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Entries may leave gaps, a container's ``SizeInBits`` may be larger than
its entries, a string's size that another value gives may be larger than
its characters and the terminator or size tag that ends them, and a
packet is sent in whole octets, but XTCE never says what the bits no
entry occupies hold when encoding, nor whether they are checked when
decoding.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed. Gaps come from
  ``LocationInContainerInBitsType`` (lines 585 and 587), "A value of one
  means it is offset 1-bit from the previous entry", and ``RepeatType``'s
  ``Offset`` (line 5549 and following), "an optional offset in bits
  between repeats", and a container's size from ``ContainerType``'s
  ``BinaryEncoding`` (lines 472 and 474), "provide the size (when it can't
  be derived)"; and a string's from ``VariableStringType`` (line 4292 and
  following), whose ``DynamicValue`` or ``DiscreteLookupList`` gives "the
  container entry list allocation in bits" (line 4299), and whose
  ``LeadingSize`` or ``TerminationChar`` says how "the string content is
  encoded or decoded within" it (line 4314); none gives the value of the
  bits left over.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the same annotations,
  ``LocationInContainerInBitsType`` (lines 548 and 550) and
  ``ContainerType``'s ``BinaryEncoding`` (lines 435 and 437).
* XTCE 1.1 specification: not addressed; Annex A, p. 25, the container's
  ``BinaryEncoding``, "provide the size (when it can't be derived)".
* XTCE 1.1 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 312 and 314), the same annotation.
* 660.1-G-2: not addressed. 4.3.4.8.10.2.2, "referenceLocation
  Attribute", p. 4-148: by default entries "are all placed 'back to back'
  without gap"; 4.3.4.8.10.3.3.1, "General", p. 4-149: "The Offset
  element specifies a gap between the entries"; 5.3.2.2.2, "Example
  #1--PrevEntry", p. 5-4: "This example shows a gap created using it";
  none says what the gap holds.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).
* CCSDS 133.0-B-2 (Space Packet Protocol, not an XTCE document): section
  1.6.3, page not checked: "By CCSDS convention, all 'spare' bits shall be
  permanently set to '0'."

tcs-xtce's reading: `undefined 6 in the manual
<tcs-xtce.html#reading-undefined-6>`__.

.. _undefined 7:

Undefined 7: Containers that don't end on an octet boundary
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's size is the sum of its entries' sizes in bits, or its
``BinaryEncoding``'s ``SizeInBits``, and need not be whole octets. XTCE
doesn't say whether such a container is padded to an octet boundary, or
with what.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 472 and 474): "provide the size (when it can't be derived)".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 435 and 437), the same annotation.
* XTCE 1.1 specification: not addressed; Annex A, p. 25, the same
  annotation.
* XTCE 1.1 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 312 and 314), the same annotation.
* 660.1-G-2: not addressed. 4.3.4.8.1, "General", p. 4-138: "The size of
  a container is calculated by summing the lengths of the DataEncodings
  (or segment sizes) of the parameters"; 4.3.4.8.2, "EntryList Entry
  Pattern", p. 4-141: "Using this information, the size of the container
  can be derived"; 4.3.4.7, "BinaryEncoding Element", p. 4-137: "used to
  explicitly set the size of the container". None mentions octets.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).
* CCSDS 133.0-B-2 (Space Packet Protocol, not an XTCE document): section
  4.1.4.3.3, page not checked: "the User Data Field shall consist of an
  integral number of octets."

tcs-xtce's reading: `undefined 7 in the manual
<tcs-xtce.html#reading-undefined-7>`__.

.. _undefined 8:

Undefined 8: Overlapping entries
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A negative ``previousEntry`` offset "overlaps the previous entry", and
negative ``containerStart`` and ``containerEnd`` locations, outside the
container, "are implementation dependent - these should be flagged as
likely errors". Nothing says which entry's bits win where entries overlap.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (lines 585 and 587):
  "Negative container start bits are before the container and are
  implementation dependent - these should be flagged as likely errors",
  the same for "Negative container end addresses", and "a value of
  negative 1 (-1) means it overlaps the previous entry by one bit".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``LocationInContainerInBitsType``
  (lines 548 and 550), with en dashes for the hyphens.
* XTCE 1.1 specification: not addressed; Annex A, p. 26, ``referenceLocation``
  describes the four anchors only.
* XTCE 1.1 schema: not addressed; ``SequenceEntryType``'s
  ``referenceLocation`` (line 368) describes the anchors, not negative
  values or overlap.
* 660.1-G-2: not addressed; 4.3.4.8.10.2.2, "referenceLocation
  Attribute", pp. 4-147 to 4-148, lists the anchors only.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 8 in the manual
<tcs-xtce.html#reading-undefined-8>`__.

.. _undefined 9:

Undefined 9: A value outside any container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE describes how a value is encoded only as an entry of a container,
from the container's start. It has nothing for encoding or decoding one
value on its own: where it starts, or what pads it to whole octets.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the nearest is ``DataEncodingType``
  (lines 3976 and 3978): "Describes how a particular piece of data is sent
  or received from some non-native, off-platform device".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``DataEncodingType`` (line 3752), the
  same annotation.
* XTCE 1.1 specification and schema: not addressed; ``DataEncodingType``
  (line 2147; Annex A, p. 60), the same annotation.
* 660.1-G-2: not addressed.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 9 in the manual
<tcs-xtce.html#reading-undefined-9>`__.

Why no option: how a value is encoded alone is tcs-xtce's API contract, not a
reading of XTCE, which has no notion of encoding a value on its own, so no
document can rely on it.

.. _undefined 10:

Undefined 10: How a ``FixedValueEntry`` is ordered
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FixedValueEntry`` has a ``binaryValue`` and a ``sizeInBits`` but no
encoding, so no ``bitOrder`` or ``byteOrder``. XTCE 1.2 and 1.3 say the
value is "in network byte order" and that "the most significant
unnecessary bits are dropped", but not in which bit order it is sent, nor
whether it is checked when decoding. XTCE 1.1 says nothing.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentFixedValueEntryType``'s ``binaryValue``
  (lines 344 and 346): "If the value is larger, the most significant
  unnecessary bits are dropped. The value provided should be in network
  byte order for encoding"; ``sizeInBits`` (lines 349 and 351): "The
  number of bits that this fixed/constant value should occupy in the
  sequence."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ArgumentFixedValueEntryType``'s ``binaryValue``
  (lines 307 and 309) and ``sizeInBits`` (lines 312 and 314), the same
  annotations.
* XTCE 1.1 specification: not addressed; Annex A, p. 44,
  ``FixedValueEntry``, without annotations.
* XTCE 1.1 schema: not addressed; ``CommandContainerEntryListType``'s
  ``FixedValueEntry`` (line 1263), ``binaryValue`` and ``sizeInBits``
  without annotations.
* 660.1-G-2: 4.4.5.2.4.5, "FixedValueEntry Element", p. 4-167: "a literal
  fixed value that specifies with a specific sizeInBits", with the example
  ``binaryValue="5A" sizeInBits="7"``; no order.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 10 in the manual
<tcs-xtce.html#reading-undefined-10>`__.

Differences between XTCE versions that bear on it: `1112-495
<xtce-version-differences.html#v1112-495>`__.

Types and encodings
-------------------

.. _undefined 11:

Undefined 11: BCD
~~~~~~~~~~~~~~~~~

The schema only lists ``BCD`` and ``packedBCD`` (``IntegerEncodingType``),
and the specification only names them. Neither says how they differ (a
digit in each byte, or in each 4 bits; many systems call the packed form
BCD), what fills the rest of a byte, whether there is a sign, or what
sizes are allowed. The Element Description gives ``BCD`` sizes of "4+ in 4
or 8 bit increments", on signed types too.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "the
  encoding (unsigned, signMagnitude, twosCompliment, onesCompliment, BCD,
  or packedBCD)".
* XTCE 1.3 schema: ``IntegerEncodingType`` (line 4175), the enumerations
  ``BCD`` (line 4181) and ``packedBCD`` (line 4182), without annotations.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``IntegerEncodingType`` (line 3939), ``BCD`` (line
  3945) and ``packedBCD`` (line 3946), without annotations.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8: the same
  words. (In the text of Annex A, p. 60, ``IntegerDataEncodingType``'s
  body is not found.)
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  2187), ``BCD`` (line 2194) and ``packedBCD`` (line 2195), without
  annotations.
* 660.1-G-2: 4.3.2.2.5.6.2, "encoding Attribute", p. 4-33, lists "Binary
  Coded Decimal (BCD)" and "packedBCD"; 4.3.2.5.2, "Uncalibrated
  ParameterTypes", Table 4-7, "Settings for Uncalibrated BCD
  IntegerParameterType", p. 4-112: "4+ in 4 or 8 bit increments", for
  signed and unsigned types, with the example ``sizeInBits="40"
  encoding="BCD"`` (p. 4-113); 4.3.2.5.3, "Calibrated ParameterTypes",
  Table 4-16, p. 4-118, the same sizes.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 11 in the manual
<tcs-xtce.html#reading-undefined-11>`__.

.. _undefined 12:

Undefined 12: What a string's size tag counts, and what its sizes include
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``LeadingSize`` tag gives "the size of the string contents", without a
unit: bytes, bits, characters or code units. ``Fixed`` is the size both of
the memory allocated and of the string in a container, and
``maxSizeInBits`` is an upper bound for allocation; neither says whether
it counts the tag or the terminator.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "the size in
  bits or variable size determined by either a termination character, or
  a leading size parameter", nothing more.
* XTCE 1.3 schema: ``SizeInBitsType``'s ``LeadingSize`` (lines 4243 and
  4245): "the size of the string contents (not the memory allocation
  size) is determined by a leading numeric value"; ``Fixed``'s
  ``FixedValue`` (lines 4230 and 4232): "Size in bits of this string data
  type for both the memory allocation in the implementing software and
  also the size in bits for this parameter when it appears in a
  container"; ``VariableStringType``'s ``maxSizeInBits`` (lines 4328 and
  4330): "The upper bound of the size of this string data type so that
  the implementation can reserve/allocate enough memory" (the same in
  ``ArgumentVariableStringType``, lines 4286 and 4288).
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: the same annotations: ``SizeInBitsType``'s
  ``LeadingSize`` (lines 3990 and 3992), ``FixedValue`` (lines 3977 and
  3979), ``VariableStringType``'s ``maxSizeInBits`` (lines 4059 and 4061).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9; Annex A,
  p. 61, ``LeadingSize``: "the size of the string is given as an integer
  at the start of the string".
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``LeadingSize`` (lines
  2259 and 2261): "Like PASCAL strings, the size of the string is given as
  an integer at the start of the string"; ``Fixed`` (line 2252) has no
  annotation, and there is no ``maxSizeInBits``.
* 660.1-G-2: 4.3.2.2.5.5.4, "SizeInBits/Fixed/FixedValue Element",
  p. 4-28: "If no other elements are set, then this is the specific size
  of the string" and "The SizeInBits should take into the account the
  character encoding information"; 4.3.2.2.5.5.6, "SizeInBits/LeadingSize
  Element", p. 4-29: "This element is the length in bits of that size
  tag", not of what it counts; 4.3.2.4.2.7.2, "Encoding Attribute",
  p. 4-70: "some have byte order marks or other meta data that should be
  accounted for in the size".
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 12 in the manual
<tcs-xtce.html#reading-undefined-12>`__.

.. _undefined 13:

Undefined 13: Values that a boolean or enumeration doesn't list
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A boolean has "two values only", and ``oneStringValue`` and
``zeroStringValue`` name them, but nothing says what a raw 2, or a string
that is neither, is. For enumerations, nothing says what a raw value that
no label lists means, nor what a label given twice, or a ``maxValue``
range's label, encodes as. The nearest is the alarm's
``defaultAlarmLevel``, which is about alarms, not validity.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BooleanDataType`` (lines 3396 and 3398): "has two
  values only: "True" (1) or "False" (0)"; its ``oneStringValue`` (lines
  3408 and 3410): "Enumeration string representing the 1 value";
  ``EnumeratedDataType``'s ``EnumerationList`` (lines 3503 and 3505):
  "Unordered list of label/value pairs where values cannot be
  duplicated" (nothing of labels); ``ValueEnumerationType``'s ``maxValue``
  (line 5688): "the label maps to a range"; ``EnumerationAlarmType``'s
  ``defaultAlarmLevel`` (lines 6091 and 6093): "Alarm state name for when
  no enumeration alarms evaluate to true".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``BooleanDataType`` (lines 3243
  and 3245), ``oneStringValue`` (lines 3255 and 3257),
  ``EnumerationList`` (lines 3350 and 3352), ``maxValue`` (line 5328),
  ``defaultAlarmLevel`` (lines 5673 and 5675).
* XTCE 1.1 specification: not addressed; Annex A, p. 57, ``BooleanDataType``:
  "Contains a boolean value"; p. 58, ``EnumeratedDataType``.
* XTCE 1.1 schema: ``BooleanDataType`` (lines 1995 and 1997), "Contains a
  boolean value", ``oneStringValue`` (line 2007) without annotation;
  ``EnumeratedDataType`` (line 2012) and ``ValueEnumerationType`` (line
  2965), with no ``maxValue``; ``EnumerationAlarmType``'s
  ``defaultAlarmLevel`` (line 3078) without annotation.
* 660.1-G-2: 4.3.2.4.3.3, "initialValue Attribute", p. 4-77: "The mapping
  of values to labels is defined by the implementation"; 4.3.2.4.3.6,
  "EnumerationList/Enumeration Element", p. 4-78: "specifies the
  value/label pairs of the enumeration"; 4.3.2.4.3.8, "MaxValue
  Attribute", p. 4-79: "the value and maxValue attributes form a range
  associated with the label"; 4.3.2.4.3.11.3, "defaultAlarmLevel
  Attribute", p. 4-80: "the alarm level for labels/values not matched";
  4.3.2.4.7.2, "oneStringValue Attribute", p. 4-98: "the string associated
  with value '1'". None says what an unlisted value is.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 13 in the manual
<tcs-xtce.html#reading-undefined-13>`__.

Differences between XTCE versions that bear on it: `1112-669
<xtce-version-differences.html#v1112-669>`__.

.. _undefined 94:

Undefined 94: No context and no default calibrator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An integer or float encoding's ``DefaultCalibrator`` is optional, and
applies when none of its context calibrators' criteria hold. Where it has
context calibrators and no default, and none of their criteria hold,
nothing says whether the engineering value is the raw value, as for a
type with no calibrator, or whether the value is in error. The schema
says only that a context that doesn't match "results in the default
element being used". `Contradictory 13`_ is near it: a context that
replaces the default with nothing, which the schema describes and can't
express.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``DefaultCalibrator``
  (line 4146), whose annotation (line 4148) applies it "when no Context
  Calibrators are provided or evaluate to true", and its
  ``ContextCalibratorList`` (line 4151); ``FloatDataEncodingType``'s
  (lines 4053, 4055 and 4058); ``ContextMatchType`` (line 4712), whose
  annotation (line 4714) says "It is possible that no match evaluates to
  true, which results in the default element being used".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``IntegerDataEncodingType``'s ``DefaultCalibrator``
  (lines 3910 and 3912) and ``ContextCalibratorList`` (line 3915), and
  ``FloatDataEncodingType``'s (lines 3817 and 3822), annotated as in 1.3;
  ``ContextMatchType`` (line 4438) without the sentence.
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``DefaultCalibrator``
  (line 2175) and ``ContextCalibratorList`` (line 2176), "Use the first
  one that tests true"; ``FloatDataEncodingType``'s (lines 2210 and
  2211). Neither says what applies when none does.
* 660.1-G-2: 4.3.2.2.5.7.4, "DefaultCalibrator and ContextCalibratorList
  Elements", p. 4-36: the ``DefaultCalibrator`` "may be used to define a
  calibrator that will apply by default", without saying what applies
  where there is none.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 94 in the manual
<tcs-xtce.html#reading-undefined-94>`__.

Differences between XTCE versions that bear on it: `1112-190
<xtce-version-differences.html#v1112-190>`__.

.. _undefined 14:

Undefined 14: Rounding to an integer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE doesn't say how a calibrated value that isn't whole becomes an
integer type's value, nor how a float goes into an
``IntegerDataEncoding``: rounded (and which way) or truncated.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed.
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: not addressed.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 14 in the manual
<tcs-xtce.html#reading-undefined-14>`__.

.. _undefined 15:

Undefined 15: Time types: calibrators, epochs and ``OffsetFrom``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A time encoding's ``scale`` and ``offset`` describe "a y=mx+b
relationship", but nothing says whether they apply before or after the
calibrator of the integer encoding inside it. The epochs are TAI, J2000,
UNIX and GPS: TAI is a time scale, not an instant, though the Element
Description, and the XTCE 1.1 schema, give it one (1 January 1958); no
other epoch's instant, no epoch's time scale and not that of a date
without a zone is given. ``OffsetFrom`` says times are relative to others
without saying how the values combine.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EncodingType`` (lines 3998 and 4000): "Use scale and
  offset to describe a y=mx+b relationship"; its ``IntegerDataEncoding``
  (line 4013) of ``IntegerDataEncodingType``, whose ``DefaultCalibrator``
  is at line 4146; ``EpochType`` (lines 4040 and 4042): "The enumerations
  are TAI (used by CCSDS and others), J2000, UNIX (also known as POSIX),
  and GPS", a union of ``date``, ``dateTime`` and ``EpochTimeEnumsType``
  (line 4436); ``ReferenceTimeType`` (lines 5530 and 5532): "Most time
  values are relative to another time e.g. seconds are relative to
  minutes", with ``OffsetFrom`` (line 5535).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``EncodingType`` (lines 3762 and
  3764), ``EpochType`` (lines 3804 and 3806), ``EpochTimeEnumsType`` (line
  4167), ``ReferenceTimeType`` (lines 5175 and 5177), ``OffsetFrom`` (line
  5180).
* XTCE 1.1 specification: Annex A, p. 57, the time ``Encoding``: "Scale
  and offset are used in a y =mx +b type relationship"; p. 62,
  ``EpochType``: "TAI (which correlates to 1 January 1958)"; p. 72,
  ``ReferenceTimeType``: "Most time values are relative to another time".
* XTCE 1.1 schema: ``BaseTimeDataType``'s ``Encoding`` (lines 1957 and
  1959): "Scale and offset are used in a y =mx +b type relationship";
  ``EpochType`` (lines 2304 and 2306): "Epochs may be specified as a date
  or TAI (which correlates to 1 January 1958)", TAI the only name;
  ``ReferenceTimeType`` (lines 2898 and 2900), the same annotation, with
  ``OffsetFrom`` (line 2903).
* 660.1-G-2: 4.3.2.4.8.3, "units, scale, and offset Attributes", p. 4-102:
  "The scale attribute supplies a scaling factor for the encoded value";
  4.3.2.4.8.5, "ReferenceTime--OffsetFrom Element", p. 4-102: "the
  stringing together of several dissimilar but related time parameters";
  4.3.2.4.8.6, "ReferenceTime--Epoch Element", p. 4-102: "the string
  International Atomic Time (TAI, January 1, 1958)".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 15 in the manual
<tcs-xtce.html#reading-undefined-15>`__.

.. _undefined 16:

Undefined 16: A calibrator on an enumeration or boolean
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets an enumeration's or a boolean's ``IntegerDataEncoding``
have a ``DefaultCalibrator``, and the Element Description says a
calibrator may be applied to "various other ParameterTypes", but not
whether the labels then match the raw or the calibrated value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203), the base of
  ``EnumeratedDataType`` (line 3496) and ``BooleanDataType`` (line 3396),
  allows an ``IntegerDataEncoding`` (line 3226), whose
  ``IntegerDataEncodingType`` has ``DefaultCalibrator`` (line 4146):
  "Calibrator to be applied to the raw uncalibrated value to arrive at the
  engineering/calibrated value"; ``ValueEnumerationType``'s ``value``
  (line 5683): "Numeric raw/uncalibrated value to associate with a string
  enumeration label", which doesn't say what a calibrated value matches.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``BaseDataType`` (line 3050),
  ``DefaultCalibrator`` (line 3910), ``ValueEnumerationType`` (line 5319).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same structure, without annotations:
  ``BaseDataType`` (line 1919), ``IntegerDataEncodingType``'s
  ``DefaultCalibrator`` (line 2175); ``ValueEnumerationType`` (line 2965).
* 660.1-G-2: 4.3.2.2.5.6.1, "General", p. 4-31: "it is not impossible in
  XTCE for the calibrator to be applied from the IntegerDataEncoding to
  IntegerParameterType, or even various other ParameterTypes";
  4.3.2.4.3.5, "IntegerDataEncoding Element", p. 4-78, of enumerations:
  "They can be calibrated or uncalibrated"; 4.3.2.5.3, "Calibrated
  ParameterTypes", p. 4-116: "Only certain integer telemetry parameters
  and float parameters will use calibrators".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 16 in the manual
<tcs-xtce.html#reading-undefined-16>`__.

Differences between XTCE versions that bear on it: `1112-312
<xtce-version-differences.html#v1112-312>`__.

.. _undefined 17:

Undefined 17: What a time written in a document means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A comparison's or an assignment's value is a string in the XML Schema
type of the XTCE type, ``xs:duration`` for a relative time and
``xs:dateTime`` for an absolute one. Nothing says how an
``xs:dateTime``, a civil time, compares with a value counted from an
epoch whose time scale is undefined (`undefined 15`_).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType``'s ``value`` (lines 4695 and 4697),
  ``ArgumentAssignmentType``'s ``argumentValue`` (lines 1362 and 1364)
  and ``ParameterToSetType``'s ``NewValue`` (lines 2266 and 2268):
  "Specify value as a string compliant with the XML schema (xs) type
  specified for each XTCE type: ... absolute time=xs:dateTime".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``ComparisonType``'s ``value``
  (lines 4421 and 4423), ``ArgumentAssignmentType``'s ``argumentValue``
  (lines 1325 and 1327), ``ParameterToSetType``'s ``NewValue`` (lines
  2202 and 2204).
* XTCE 1.1 specification and schema: not addressed; ``ComparisonType``'s
  ``value`` (line 2404) has no annotation.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", pp. 3-8 to 3-9: "In the case
  of RelativeTimeParameterType and AbsoluteTimeParameterType values,
  xsd:duration and xsd:dateTime are used. Specifying the time zone is
  recommended."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 17 in the manual
<tcs-xtce.html#reading-undefined-17>`__.

Differences between XTCE versions that bear on it: `1112-469
<xtce-version-differences.html#v1112-469>`__, `1112-529
<xtce-version-differences.html#v1112-529>`__.

.. _undefined 18:

Undefined 18: The regular expressions of string types
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A string type's ``restrictionPattern`` is "a regular expression", but
nothing gives its syntax, nor whether the pattern must match all of the
string. The schema says as much of the string alarm's patterns.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType``'s ``restrictionPattern`` (lines
  3760 and 3762): "restriction pattern is a regular expression" (the same
  in ``ArgumentStringDataType``, lines 3729 and 3731); ``StringDataType``
  (line 3744): "The restriction pattern is a regular expression enforcing
  the string value to this pattern"; ``StringAlarmLevelType`` (lines 6215
  and 6217): "The specific implementation of the regular expression
  syntax is not specified in the schema at this time."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``restrictionPattern`` (lines
  3603 and 3605), ``StringDataType`` (line 3587), ``StringAlarmLevelType``
  (lines 5797 and 5799).
* XTCE 1.1 specification: Annex A, p. 60, ``restrictionPattern``:
  "restriction pattern is a regular expression"; p. 77, the string alarm:
  "Pattern may be a regular expression".
* XTCE 1.1 schema: ``StringDataType``'s ``restrictionPattern`` (lines 2131
  and 2133), the same annotation; ``StringAlarmType``'s ``StringAlarm``
  (lines 3156 and 3158): "Pattern may be a regular expression".
* 660.1-G-2: 4.3.2.4.2.4, "RestrictionPattern Attribute", p. 4-69: "used
  to restrict the string with this regular expression"; its examples use
  anchored patterns, ``restrictionPattern="^PSU-B:"`` (4.3.2.2.3.3.2,
  p. 4-20) and ``"^REDALERT"`` (4.3.2.4.2.9.4, "defaultAlarmLevel
  Attribute", p. 4-74), without saying how they match.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 18 in the manual
<tcs-xtce.html#reading-undefined-18>`__.

.. _undefined 19:

Undefined 19: Numbers and times held as text
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets an integer, float or time type have a
``StringDataEncoding``, but nothing says how the text reads: its base,
sign, decimal point, exponent or, for a time, its form.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType``'s ``StringDataEncoding`` (lines 3231
  and 3233) and the time ``EncodingType``'s (lines 4018 and 4020):
  "String encoding is a common encoding where the raw binary is in a form
  that gets interpreted as a character sequence", nothing about the form.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``BaseDataType``'s
  ``StringDataEncoding`` (lines 3078 and 3080), ``EncodingType``'s (lines
  3782 and 3784).
* XTCE 1.1 specification: not addressed; Annex A, pp. 56 and 57, the same
  choice of encodings, without annotations.
* XTCE 1.1 schema: ``BaseDataType``'s ``StringDataEncoding`` (line 1937)
  and ``BaseTimeDataType``'s (line 1966), without annotations.
* 660.1-G-2: 4.3.2.4.4.5, "IntegerDataEncoding Element", p. 4-86:
  "StringDataEncoding and FloatDataEncoding are undefined for
  IntegerParameterType, and their use would be user dependent";
  4.3.2.4.8.4, "DataEncoding Elements", p. 4-102, of times: "The other
  encodings are not defined"; yet Table 4-12, "Settings for Uncalibrated
  Relative and AbsoluteParameterTypes" (4.3.2.5.2, p. 4-114), gives their
  encodings as "Integer and String likely".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 19 in the manual
<tcs-xtce.html#reading-undefined-19>`__.

.. _undefined 20:

Undefined 20: Enumeration ranges that overlap
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``Enumeration``'s ``value`` to ``maxValue`` is an inclusive range of
raw values, but nothing says which label a raw value in two ranges has.
The schema says the list's values "cannot be duplicated", without saying
whether that covers ranges.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ValueEnumerationType``'s ``maxValue`` (lines 5688
  and 5690): "If max value is given, the label maps to a range where value
  is less than or equal to maxValue. The range is inclusive.";
  ``EnumeratedDataType``'s ``EnumerationList`` (lines 3503 and 3505):
  "Unordered list of label/value pairs where values cannot be
  duplicated."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``maxValue`` (lines 5328 and
  5330), ``EnumerationList`` (lines 3350 and 3352).
* XTCE 1.1 specification: not addressed; Annex A, p. 74,
  ``ValueEnumerationType`` has no ``maxValue``.
* XTCE 1.1 schema: not addressed; ``ValueEnumerationType`` (line 2965)
  has only ``value`` and ``label``, no ranges.
* 660.1-G-2: not addressed; 4.3.2.4.3.8, "MaxValue Attribute", p. 4-79:
  "the value and maxValue attributes form a range associated with the
  label".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 20 in the manual
<tcs-xtce.html#reading-undefined-20>`__.

.. _undefined 21:

Undefined 21: A 1-bit signed integer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An integer encoding may be any positive size, but the Element
Description's tables give signed sizes only from 2 bits, and nothing says
what a 1-bit two's complement, one's complement or sign-magnitude value
is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``sizeInBits`` (line
  4162), a ``PositiveLongType``: "Number of bits to use for the raw
  encoding, with 8 being the default."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``IntegerDataEncodingType``'s ``sizeInBits`` (line
  3926), the same.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``sizeInBits`` (line
  2199), a ``positiveInteger`` without annotation.
* 660.1-G-2: 4.3.2.2.5.6.3, "sizeInBits Attribute", p. 4-33: "The size in
  bits of the item can be any positive number"; 4.3.2.5.2, Table 4-6,
  "Settings for Uncalibrated Unsigned IntegerParameterType" (sic, the rows
  are signed), p. 4-112, and 4.3.2.5.3, Table 4-15, "Settings for
  Calibrated Signed IntegerParameterTypes", p. 4-117: signed sizes from
  "2-7".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 21 in the manual
<tcs-xtce.html#reading-undefined-21>`__.

.. _undefined 22:

Undefined 22: The precision of calibration
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Nothing says at what precision a calibrator's arithmetic is done, which
decides the low digits of a value wider than a double holds exactly. A
type's ``sizeInBits`` is only a hint at the precision needed to store the
value, and polynomial coefficients are ``double``.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 8: the
  ParameterType's ``sizeInBits`` "provide hints on the precision required
  to store the data"; nothing on calculation.
* XTCE 1.3 schema: not addressed; ``TermType``'s ``coefficient`` (line
  5615) is ``double``.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 8: the same
  words.
* XTCE 1.2 schema: not addressed; ``TermType``'s ``coefficient`` (line
  5260) is ``double``.
* XTCE 1.1 specification: not addressed; Annex A, p. 72, ``coefficient``
  of type ``double``.
* XTCE 1.1 schema: not addressed; ``PolynomialType``'s ``Term``
  ``coefficient`` (line 2881) is ``double``.
* 660.1-G-2: not addressed. 4.3.2.4.4.3, "sizeInBits Attribute", p. 4-86:
  an integer type's ``sizeInBits`` "should match or exceed the precision
  needed to capture the DataEncoding"; 4.3.2.4.6.3, "sizeInBits
  Attribute", p. 4-95: a float type's ``sizeInBits`` "is used to describe
  the precision of the output of a calibrator".
* 660.0-B-2: as XTCE 1.2, p. 18; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 22 in the manual
<tcs-xtce.html#reading-undefined-22>`__.

.. _undefined 23:

Undefined 23: Escapes in a string value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A string's ``initialValue`` "may include C language style (\\n, \\t,
\\", \\\\, etc.) escape sequences", and "etc." leaves open which. The
Element Description instead speaks of "\\u" escapes.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType``'s ``initialValue`` (lines 3755 and
  3757): "Initial values for string types, may include C language style
  (\\n, \\t, \\", \\\\, etc.) escape sequences" (the same in
  ``ArgumentStringDataType``, lines 3724 and 3726, and in ``MemberType``'s
  ``initialValue``, lines 3678 and 3680).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``StringDataType``'s
  ``initialValue`` (lines 3598 and 3600), ``ArgumentStringDataType``'s
  (lines 3571 and 3573), ``MemberType``'s (lines 3525 and 3527).
* XTCE 1.1 specification: Annex A, p. 60, ``StringDataType``'s
  ``initialValue``, the same words; also p. 39 (an ``Argument``'s
  ``initialValue``) and p. 72 (a ``Parameter``'s).
* XTCE 1.1 schema: ``StringDataType``'s ``initialValue`` (lines 2126 and
  2128), the same annotation; also ``MetaCommandType``'s ``Argument``
  ``initialValue`` (lines 994 and 996) and ``ParameterSetType``'s
  ``Parameter`` ``initialValue`` (lines 2854 and 2856).
* 660.1-G-2: 4.3.2.4.2.3, "initialValue Attribute", p. 4-69: "The
  initialValue attribute uses \\u for Unicode escapes characters."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 23 in the manual
<tcs-xtce.html#reading-undefined-23>`__.

Differences between XTCE versions that bear on it: `1112-585
<xtce-version-differences.html#v1112-585>`__.

.. _undefined 52:

Undefined 52: A negative binary size
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A binary encoding's ``SizeInBits`` is the "Number of bits this value
occupies on the stream", and its ``FixedValue`` may be any ``long``, so
the schema allows a negative size, which no number of bits can be. XTCE
gives it no meaning. Yamcs reads ``-1`` as the rest of the packet, or,
where a ``FromBinaryTransformAlgorithm`` decodes the data, as whatever
the algorithm takes (see `Extensions to XTCE in other implementations
<xtce-extensions.html>`__).

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, ParameterTypeSet, p. 7:
  "BinaryDataEncoding: specifies the bit order, the size in bits, and two
  algorithms to convert to and from the endcode value".
* XTCE 1.3 schema: ``BinaryDataEncodingType`` (line 3856), its
  ``SizeInBits`` (line 3863), ``type="xtce:IntegerValueType"``, its
  annotation (line 3865): "Number of bits this value occupies on the
  stream being encoded/decoded."; the same in
  ``ArgumentBinaryDataEncodingType`` (lines 3830 and 3837);
  ``IntegerValueType`` (line 4923), whose ``FixedValue`` (line 4928) is
  ``long``.
* XTCE 1.2 specification: not addressed; 6.1.2.1, ParameterTypeSet, p. 7,
  the same words.
* XTCE 1.2 schema: the same: ``BinaryDataEncodingType`` (line 3695), its
  ``SizeInBits`` (line 3702) and annotation (line 3704);
  ``ArgumentBinaryDataEncodingType`` (lines 3669 and 3676);
  ``IntegerValueType`` (line 4627), ``FixedValue`` (line 4632) ``long``.
* XTCE 1.1 specification: not addressed; 7.1.2.1, ParameterTypeSet, p. 9,
  the same words.
* XTCE 1.1 schema: ``BinaryDataEncodingType`` (line 2282), its
  ``SizeInBits`` (line 2289) of ``IntegerValueType`` (line 2605), whose
  ``FixedValue`` (line 2610) is ``FixedIntegerValueType`` (line 2546), a
  union including ``integer``.
* 660.1-G-2: not addressed; 4.3.2.2.5.8, BinaryDataEncoding Element,
  pp. 4-36 and 4-37, says nothing of its size.
* 660.0-B-2: not addressed; 6.1.2.1, ParameterTypeSet, p. 17, the same
  words as XTCE 1.2's; and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 52 in the manual
<tcs-xtce.html#reading-undefined-52>`__.

.. _undefined 53:

Undefined 53: How an array's or an aggregate's JSON ``initialValue`` is read
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 gives an array's or an aggregate's ``initialValue`` in "JSON
syntax" or "JSON style notation", with two examples, ``[1, 3, 4]`` and
``{"member1": 1, "member2": "foo"}``, and says how the levels take
precedence: a ``Member``'s own ``initialValue`` over its aggregate
type's, an array type's over its element type's, and a parameter's or
argument's over its type's. It leaves open:

* how each element or member is written inside the JSON: whether as the
  JSON value of its kind (a number, ``true`` or ``false``, a string) or
  as a string in the form XTCE gives a single value of the type, and so
  how an enumeration, binary data and a time are written;
* whether the JSON must give exactly as many elements as the array has;
* what a member the JSON leaves out starts with, and whether a name the
  aggregate doesn't have, or one given twice, is allowed;
* how a parameter's or argument's own JSON, which "takes precedence over
  an initial value given in the data type", combines with a ``Member``'s
  own ``initialValue``, which takes precedence over the aggregate type's;
* which JSON: "JSON style notation" may mean something looser than RFC
  8259, such as single quotes or trailing commas.

The 1.2 schema has no ``initialValue`` on an array or an aggregate type,
and its parameter's and argument's annotations don't mention arrays or
aggregates.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterType``'s ``initialValue`` (lines 1104 and
  1106) and ``ArgumentType``'s (lines 1689 and 1691): "arrays using JSON
  syntax (e.g. '[1, 3, 4]', and aggregates using JSON syntax
  '{"member1": 1, "member2": "foo"}' ). Values must not exceed the
  characteristics for the data type or this is a validation error.
  Takes precedence over an initial value given in the data type";
  ``AggregateDataType``'s (lines 3176 and 3178): "using JSON style
  notation ... When Member elements provide initialValue attributes,
  they take precedence over these"; ``ArrayDataTypeType``'s (lines 3195
  and 3197): "using JSON style array notation (e.g. [1, 2, 3]) ... When
  provided here, the initialValue attributes in the type definition
  specified in attribute arrayTypeRef are ignored"; ``MemberType``'s
  (lines 3678 and 3680): "Will overwrite an initial value defined for the
  ParameterType or ArgumentType".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no JSON; ``ParameterType``'s ``initialValue`` (lines
  1067 and 1069) and ``ArgumentType``'s (line 1630) list scalar forms
  only.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: 4.3.3.4, "initialValue Attribute", p. 4-125: "Any supplied
  initialValue should be interpreted as a format compatible with the
  referenced ParameterType"; 4.3.2.4.11.1, "General", p. 4-110: the
  aggregate "has a number of new elements related to documentation and
  initial value", and no more.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 53 in the manual
<tcs-xtce.html#reading-undefined-53>`__.

Differences between XTCE versions that bear on it: `1213-093
<xtce-version-differences.html#v1213-093>`__.

.. _undefined 62:

Undefined 62: An array ``initialValue`` whose count another value gives
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An array type's ``initialValue`` gives "Initial values for the
individual elements of the array". A dimension's ``EndingIndex`` is an
``IntegerValueType``, which may be a ``DynamicValue`` that another
parameter or argument gives, so that the array has no count of its own.
Nothing says how many elements such an array starts with: as many as the
JSON gives, the other value then set to match; as many as that other
value has when the initial values are set, the JSON cut or filled out;
or whether the ``initialValue`` is allowed at all. Nor, where elements
must be added, what they start with.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayDataTypeType``'s ``initialValue`` (lines 3195
  and 3197): "Initial values for the individual elements of the array
  may be provided here at the type definition using JSON style array
  notation"; ``DimensionType``'s ``EndingIndex`` (line 3431) and
  ``ArgumentDimensionType``'s (line 3444), each an
  ``IntegerValueType``, whose ``DynamicValue`` (line 4933) another value
  gives.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no ``initialValue`` on an array type;
  ``DimensionType``'s ``EndingIndex`` (line 3278) is an
  ``IntegerValueType``.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; no array ``initialValue``.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 62 in the manual
<tcs-xtce.html#reading-undefined-62>`__.

.. _undefined 63:

Undefined 63: A CRC, checksum or XOR in a data encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A data encoding may hold an ``ErrorDetectCorrect``, which XTCE 1.3
deprecates there in favour of the container's. Each of its CRC, checksum
and XOR is described only as "applied to all or part of this container
definition", with bits that "may start at the beginning or the end of the
container" and a ``parameterRef`` to the parameter holding "the value of
the CRC based on this container". In a data encoding there is no
container of the encoding's own: nothing says which bits the check
covers -- the one value's, or the container's that holds it -- nor where
its value is, when no ``parameterRef`` is given, nor whether decoding a
value checks it. (Where a parity's bits are, the documents contradict
each other: see `contradictory 14`_.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DataEncodingType`` (line 3976), its
  ``ErrorDetectCorrect`` (line 3981), annotation (line 3983):
  "DEPRECATED: Use the ErrorDetectCorrect element in the container
  elements instead."; ``ErrorDetectCorrectType`` (line 4820), its
  ``Checksum``, ``CRC`` and ``XOR`` annotations (lines 4827, 4832 and
  4837): "applied to all or part of this container definition";
  ``ChecksumType``'s, ``CRCType``'s and ``XORType``'s ``reference``
  annotations (lines 2506, 3967 and 5715): "may start at the beginning or
  the end of the container", and their ``parameterRef`` annotations
  (lines 2543, 3972 and 5720): "the value of the CRC based on this
  container" (for the XOR, "this computed XOR").
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``DataEncodingType`` (line 3752), its
  ``ErrorDetectCorrect`` (line 3757), not deprecated.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``DataEncodingType`` (line 2147), its
  ``ErrorDetectCorrect`` (line 2152), not deprecated.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25, as
  cited under contradictory 14, which gives a parity's bit positions.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 63 in the manual
<tcs-xtce.html#reading-undefined-63>`__.

Differences between XTCE versions that bear on it: `1112-097
<xtce-version-differences.html#v1112-097>`__, `1112-098
<xtce-version-differences.html#v1112-098>`__, `1112-100
<xtce-version-differences.html#v1112-100>`__, `1112-101
<xtce-version-differences.html#v1112-101>`__, `1213-018
<xtce-version-differences.html#v1213-018>`__, `1213-021
<xtce-version-differences.html#v1213-021>`__.

.. _undefined 65:

Undefined 65: A type with another kind's data encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``BaseDataType`` lets every type of a value -- integer, float,
enumeration, boolean, string and binary -- take any of the four data
encodings, but nothing says how a value converts to and from most of the
pairs that aren't its own kind: an integer held as a float or as binary
data, a float held as binary data, an enumeration held as a float, a
string or binary data, a boolean held as a float or binary data, a string
held as an integer or a float, and binary data held as an integer, a
float or a string. Only the binary encoding is described as a "pass
through" whose "custom transformation capability is available if
needed", without saying what the value is with none. (A number held as
text is `undefined 19`_; a calibrator on an enumeration or boolean is
`undefined 16`_.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203): "The encoding elements
  are optional because they describe the raw wire encoded form of the
  data type"; its choice (line 3215) of ``BinaryDataEncoding`` (lines
  3216 and 3218): "a "pass through" raw encoding form where one of the
  more common encodings is not required for the parameter. A custom
  transformation capability is available if needed.",
  ``FloatDataEncoding`` (lines 3221 and 3223), ``IntegerDataEncoding``
  (lines 3226 and 3228) and ``StringDataEncoding`` (lines 3231 and 3233),
  each "a common encoding where the raw binary is in a form that gets
  interpreted as" its own kind of value; ``ArgumentBaseDataType`` (line
  3247), the same for arguments.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``BaseDataType`` (line 3050) and
  ``ArgumentBaseDataType`` (line 3094), the same choice and annotations.
* XTCE 1.1 specification: not addressed; Annex A, pp. 56 and 57, the same
  choice of encodings, without annotations.
* XTCE 1.1 schema: ``BaseDataType`` (line 1919), its choice (line 1933),
  the same four encodings, without annotations.
* 660.1-G-2: 4.3.2.4.4.5, "IntegerDataEncoding Element", p. 4-86:
  "BinaryDataEncoding is also an option. StringDataEncoding and
  FloatDataEncoding are undefined for IntegerParameterType, and their use
  would be user dependent"; 4.3.2.4.2.7.1, "General" (of
  "StringDataEncoding Element"), p. 4-69: "If the StringDataEncoding
  element cannot describe the string encoding properly,
  BinaryDataEncoding can be used. FloatDataEncoding and
  IntegerDataEncoding are not explicitly defined for
  StringParameterType". It gives a ``BinaryDataEncoding`` to a type of
  another kind whose format the other encodings can't describe:
  4.3.2.2.5.8.1, "General" (of "BinaryDataEncoding Element"), pp. 4-36
  and 4-37: it is for data that "is one of the other data types but
  cannot be described using the other data encodings (for example, a
  float format that is unavaible in FloatDataEncoding)"; 4.3.2.2.5.7.2,
  "encoding Attribute", p. 4-36, and 4.3.2.4.6.4, "BinaryDataEncoding
  and FloatDataEncoding Elements", p. 4-95: another float format uses a
  ``BinaryDataEncoding``, with the rest of its format in
  ``AncillaryData``; Table 4-13, "Settings for Alternative Uncalibrated
  ParameterTypes", p. 4-115: an integer, float or string type with a
  ``BinaryDataEncoding`` whose ``AncillaryData`` named
  ``INTEGER_FORMAT``, ``FLOAT_FORMAT`` or ``STRING_FORMAT`` "holds format
  name convention", without naming any convention; 4.3.2.4.5.3.3,
  "BinaryDataEncoding—FromBinaryTransformAlgorithm or
  ToBinaryTransformAlgorithm Elements", p. 4-90: the transform algorithms
  are "for transforming encoded binary data to the destination's data
  type". Nothing on the other pairs: an enumeration or a boolean held as
  a float, a string or binary data, a float held as a string, and binary
  data held as an integer, a float or a string.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 65 in the manual
<tcs-xtce.html#reading-undefined-65>`__.

.. _undefined 67:

Undefined 67: withdrawn; see `contradictory 54`_.

.. _undefined 71:

Undefined 71: A size or count from a value that isn't an integer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A size, a count or an index is an integer (``IntegerValueType``), and a
``DynamicValue`` takes it from "a parameter instance", any parameter or
argument, adjusted by a ``LinearAdjustment`` whose slope and intercept are
doubles. Nothing says what a value that isn't an integer gives: a float, an
enumeration, or an integer whose adjusted value isn't a whole number.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerValueType`` (line 4923), its annotation (line
  4925): "Contains an Integer value; value may be provided directly or via
  the value in a parameter"; ``DynamicValueType`` (line 4803), its
  annotation (line 4805): "Uses a parameter instance to obtain the value";
  ``ArgumentDynamicValueType`` (line 1485); ``LinearAdjustmentType`` (line
  6147), whose ``slope`` and ``intercept`` are ``double``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IntegerValueType`` (line 4627),
  ``DynamicValueType`` (line 4524), ``ArgumentDynamicValueType`` (line
  1443), ``LinearAdjustmentType`` (line 5729).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``IntegerValueType`` (line 2605), its ``DynamicValue``
  (line 2613), the same annotation, and its ``LinearAdjustment``.
* 660.1-G-2: 3.4.5.3, "DynamicValue Element", p. 3-19: "uses a
  ParameterInstanceRef to look up the size in the named parameter value
  table. The value may be adjusted using the slope and intercept of a
  line", nothing on a value that isn't whole.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 71 in the manual
<tcs-xtce.html#reading-undefined-71>`__.

.. _undefined 72:

Undefined 72: A size or count from a value with an ``IncludeCondition``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A size, count or index may come from a value whose entry has an
``IncludeCondition``. When the condition doesn't hold, "it is as if the
entry does not exist", and nothing says what a size from it is then.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line 687),
  its annotation (line 689): "When the include condition evaluates to
  false, it is as if the entry does not exist"; the same for commands (lines
  724 and 726); ``DynamicValueType`` (line 4803).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IncludeCondition`` (lines 650 and 652, 687
  and 689), ``DynamicValueType`` (line 4524).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``IncludeCondition`` (line 390), and ``IntegerValueType``'s
  ``DynamicValue`` (line 2613).
* 660.1-G-2: not addressed. 3.4.5.3, "DynamicValue Element", p. 3-19,
  says only that it "uses a ParameterInstanceRef to look up the size in
  the named parameter value table"; 5.3.4, "IncludeCondition", p. 5-8,
  that the entry is included "If the conditions are true"; 5.3.5, "In
  Combination", p. 5-9, that the parameter "is only valid if ID (instance
  0) is '1'"; and 5.8.4, "In IncludeCondition", p. 5-29, that its
  instance "cannot refer 'forward'". None says what size a value left
  out gives.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 72 in the manual
<tcs-xtce.html#reading-undefined-72>`__.

.. _undefined 96:

Undefined 96: A value outside a spline that doesn't extrapolate
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator's ``extrapolate`` is false by default, and the
documents say only what happens when it is true: the calibration then
goes on past the end points. Nothing says what a raw value outside the
points is when it is false: an error, or the nearer end point's
calibrated value. Only such a value relies on the point, not the
document.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), its
  ``extrapolate`` (line 2918), ``boolean``, default ``false``, its
  annotation (line 2920): "Extrapolation allows the closest outside point
  and the associated interpolation to extend outside of the range of the
  points in the spline function", nothing on a value outside when it is
  false.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``SplineCalibratorType`` (line 2757), its
  ``extrapolate`` (line 2775) and annotation (line 2777).
* XTCE 1.1 specification: not addressed; Annex A, p. 50, the attribute,
  without annotation.
* XTCE 1.1 schema: ``SplineCalibrator``'s ``extrapolate`` (line 1590),
  default ``false``, without annotation.
* 660.1-G-2: 4.3.2.2.6.2.5, "extrapolate Attribute", p. 4-41: "If
  extrapolate is set to 'true', the values after the end points of the
  specified spline will be extrapolated", nothing on false.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 96 in the manual
<tcs-xtce.html#reading-undefined-96>`__.

.. _undefined 98:

Undefined 98: A float value too large for its encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FloatDataEncoding`` gives a float's format and size, IEEE 754 by
default, and nothing says what an encoder does with a value too large
for it, such as 1e300 for a 32-bit IEEE 754 encoding: whether it is
refused, or encoded as IEEE 754's rounding gives it, an infinity, which
loses the value. The formats other than IEEE 754 have no infinity, and
can only refuse it. No document can be refused for it, as any IEEE 754
encoding narrower than a double may meet such a value: the readings
differ only in the values a program gives.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, says only that ``FloatDataEncoding`` "specifies the bit order,
  size in bits, the encoding".
* XTCE 1.3 schema: not addressed; ``FloatDataEncodingType`` (line 4046),
  its ``encoding`` (line 4064), "IEEE754_1985" by default, and its
  ``sizeInBits`` (line 4069).
* XTCE 1.2 specification: not addressed; 6.1.2.1, p. 7, as in 1.3.
* XTCE 1.2 schema: not addressed; ``FloatDataEncodingType`` (line 3810),
  its ``encoding`` (line 3828) and ``sizeInBits`` (line 3833).
* XTCE 1.1 specification: not addressed; 7.1.2.1, "ParameterTypeSet",
  p. 8, as in 1.3.
* XTCE 1.1 schema: not addressed; ``FloatDataEncodingType`` (line 2203),
  its ``encoding`` (line 2222) and ``sizeInBits`` (line 2230).
* 660.1-G-2: not addressed; 4.3.2.2.5.7, "FloatDataEncoding Element",
  pp. 4-33 and 4-34, lists the formats and sizes, and says nothing of a
  value too large for them.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 98 in the manual
<tcs-xtce.html#reading-undefined-98>`__.

.. _undefined 99:

Undefined 99: A number too large for a double
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Many of XTCE's numbers are ``xs:double``\ s: attributes such as a
polynomial's coefficients, a float type's ``initialValue`` and its
ranges, and, as strings in that form, a comparison's ``value`` for a
float and, in XTCE 1.1, a ``ValueOperand``. XML Schema 1.0's lexical
form of a double allows any number of digits and any exponent, so that
``1E400`` is in that form, while the largest finite double is about
1.8E308. XML Schema 1.0 maps a literal to the nearest double without
saying whether a number past the largest finite one is the largest
finite double, an infinity, or no value at all. XML Schema 1.1, which
XTCE doesn't use, maps it to the infinity of its sign, as IEEE 754's
overflow does when rounding to nearest. XTCE doesn't say which version's
mapping applies to its values. ``INF``, ``-INF`` and ``NaN``, written
so, are the same under every reading, and a number too small rounds to
zero under all of them.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: attributes of type ``double``, such as ``TermType``'s
  ``coefficient`` (line 5615), ``FloatDataType``'s ``initialValue``
  (line 3579) and ``FloatRangeType``'s ``minInclusive`` (line 6111);
  ``ComparisonType``'s ``value`` (lines 4695 and 4697), whose annotation
  gives a float's value as "float=xs:double".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``TermType``'s ``coefficient`` (line
  5260), ``FloatDataType``'s ``initialValue`` (line 3426),
  ``FloatRangeType``'s ``minInclusive`` (line 5693), and
  ``ComparisonType``'s ``value`` (lines 4421 and 4423).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``PolynomialType``'s ``coefficient`` (line 2881),
  ``FloatDataType``'s ``initialValue`` (line 2048), ``FloatRangeType``'s
  ``minInclusive`` (line 3052), and ``MathOperationType``'s
  ``ValueOperand`` (line 2719), each of type ``double``.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.
* XML Schema 1.0 Part 2: 3.2.5, "double": its lexical form, and its
  mapping of a literal to the nearest double, with nothing on a literal
  past the largest.
* XML Schema 1.1 Part 2: 3.3.5, "double", and its lexical mapping, which
  takes a literal too large in magnitude to the infinity of its sign.
* IEEE 754-2019: 7.4, "Overflow": rounding to nearest, a result too
  large in magnitude is the infinity of its sign.

tcs-xtce's reading: `undefined 99 in the manual
<tcs-xtce.html#reading-undefined-99>`__.

.. _undefined 102:

Undefined 102: A terminated string with no terminator within its size
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Variable`` string may take its size in the container from a
``DynamicValue`` or a ``DiscreteLookupList``, and have a
``TerminationChar`` that ends its contents within that size. Nothing
says what a decoder does when the bytes the size gives hold no
terminator: whether the packet is in error, or the string's contents run
to the end of its size, as those of a fixed-size string that fills its
field do. Nor does anything say whether an encoder may write a value that
fills the size without a terminator. Only a packet or a value without the
terminator relies on the point, not the document. Where the terminator
is counted apart from the size (`undefined 12`_), it always follows that
size, and the point doesn't arise.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, says only that a variable size is "determined by either a
  termination character, or a leading size parameter".
* XTCE 1.3 schema: ``VariableStringType`` (line 4292): an optional
  choice of ``DynamicValue`` (line 4301) or ``DiscreteLookupList`` (line
  4306), whose annotation (line 4299) calls the size they give the
  container's "allocation in bits"; then a choice (line 4312) whose
  annotation (line 4314) says the contents are encoded or decoded within
  that allocation, of ``LeadingSize`` or ``TerminationChar`` (line 4321),
  whose annotation (line 4323) says it marks the end of the contents,
  nothing on an allocation without one. ``ArgumentVariableStringType``
  (line 4250) is the same (lines 4257, 4272 and 4279).
* XTCE 1.2 specification: not addressed; 6.1.2.1, p. 7, as in 1.3.
* XTCE 1.2 schema: ``VariableStringType`` (line 4031): a required choice
  (line 4036) of ``DynamicValue`` (line 4037) or ``DiscreteLookupList``
  (line 4042), then an optional ``TerminationChar`` (line 4053), nothing
  on an allocation without one.
* XTCE 1.1 specification: not addressed; a string has no ``Variable``
  size.
* XTCE 1.1 schema: not addressed; ``StringDataEncodingType``'s
  ``SizeInBits`` (line 2249) has no ``Variable`` size.
* 660.1-G-2: 4.3.2.2.5.5.5, "SizeInBits/TerminationChar Element",
  p. 4-29: a fixed-size string "may be shorter due to the presence of
  the terminatingChar", so may fill its field; 4.3.2.2.5.5.7,
  "Variable", pp. 4-29 to 4-31, lists the ways a variable string's length
  is given, nothing on an allocation without a terminator.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 102 in the manual
<tcs-xtce.html#reading-undefined-102>`__.

.. _undefined 118:

Undefined 118: Spline points out of raw order, or two at one raw value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator lists its points one by one, each with a raw value,
a calibrated value and an optional ``order`` of its own. Nothing asks
for the points to be given in increasing order of raw value, nor
forbids two at one raw value. A spline written out of order may be
sorted first, but then nothing says whether a point's own ``order``
goes with it or stays with the segment at its place in the list; and
two points at one raw value give that raw value two calibrated values,
which may be read as a step, the later point applying from there on,
or as no reading at all.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), whose
  ``SplinePoint`` (line 2907) is a list of at least two with no
  constraint on its order or its raw values; ``SplinePointType`` (line
  5591), its ``order`` (line 5595), which "may be used to override the
  interpolation order for this point", and its ``raw`` (line 5600), a
  ``double``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``SplineCalibratorType`` (lines 2757 and
  2764) and ``SplinePointType`` (lines 5236, 5240 and 5245).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 50 and
  73, reprints the 1.1 schema's elements.
* XTCE 1.1 schema: ``SplineCalibrator``'s ``SplinePoint`` (line 1587),
  at least two, and ``SplinePointType`` (line 2937), its ``raw``
  (line 2942), with no constraint on either.
* 660.1-G-2: 4.3.2.2.6.2.6.1, "SplinePoint", pp. 4-41 and 4-42: each
  point maps a raw value to a calibrated value, its examples in
  increasing raw order, nothing on the order required; 4.3.2.2.6.2.6.2,
  "SplinePoint--order Attribute", p. 4-42.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 118 in the manual
<tcs-xtce.html#reading-undefined-118>`__.

.. _undefined 124:

Undefined 124: The characters of a value shown by its ``NumberFormat``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat`` (see `incomplete 11`_) says which digits a value
shows, but not every character of its text:

* the character that separates the fraction from the integer part;
* the character between groups of integer digits that
  ``showThousandsGrouping`` asks for, how many digits a group has, which
  the schema leaves to the locale, and whether the zeros
  ``minimumIntegerDigits`` adds in front are grouped with the rest;
* how NaN and the infinities are written, and whether they take the
  prefixes and suffixes;
* whether the hexadecimal digits from 10 to 15 are upper or lower case;
* whether a value in a ``numberBase`` other than ``Decimal`` shows a
  mark of its base, such as ``0x``, beside its prefix.

Every value with a fraction, with more than three integer digits and
grouping, that isn't finite, or in another base reaches one of them.

Known and not built: grouping in a hexadecimal, octal or binary
``numberBase``, which tcs-xtce refuses as unsupported.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType`` (line 5389), which names no
  separator or other character beyond the prefixes and suffixes; its
  ``showThousandsGrouping`` (line 5438), whose separators "are specific
  to locale"; ``RadixType`` (line 5510), which names the bases alone.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``NumberFormatType`` (line 5034),
  ``showThousandsGrouping`` (line 5083), ``RadixType`` (line 5155).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element (line 2784), its
  attributes without annotation; ``RadixType`` (line 2887).
* 660.1-G-2: 4.3.2.4.4.6, "ToString Element", p. 4-86, which says only
  that it is used to print an integer.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 124 in the manual
<tcs-xtce.html#reading-undefined-124>`__.

.. _undefined 125:

Undefined 125: How scientific and engineering notation are written
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat``'s ``notation`` may be ``scientific`` or
``engineering`` as well as ``normal``, but nothing says what either
looks like: how the power of ten is marked (``E``, ``e``, ``x10^``),
whether a positive power has a sign or a fixed number of digits, how
many integer digits the digits before it have, nor how the digit
counts and ``showThousandsGrouping`` of the ``NumberFormat`` apply to
them. The schema leaves "the precise characters" to the locale.

Known and not built, which tcs-xtce refuses as unsupported: either
notation in a hexadecimal, octal or binary ``numberBase``; scientific
notation with a ``minimumIntegerDigits`` of 0; and engineering notation
with a ``minimumIntegerDigits`` other than 1 or with a
``maximumFractionDigits``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``notation`` (line 5443),
  "Engineering, scientific, or traditional decimal notation", its
  characters "locale specific"; ``FloatingPointNotationType`` (line
  6099), which lists the three names alone.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``notation`` (line 5088),
  ``FloatingPointNotationType`` (line 5681).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's ``notation`` (line
  2796), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 125 in the manual
<tcs-xtce.html#reading-undefined-125>`__.

.. _undefined 126:

Undefined 126: The prefix and suffix of zero
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat`` gives a prefix and a suffix for negative values and
for positive ones, and says of the positive ones that zero "is
considered to be specific to the implementation/platform": zero may
take them, or not. Nor does anything say whether negative zero, which a
float can hold, or a negative value shown as zero once its fraction is
rounded away, takes the negative ones, as ``-0``, or shows as zero.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``positiveSuffix`` and
  ``positivePrefix`` (lines 5423 and 5433), whose annotations leave zero
  to the implementation; its ``negativeSuffix`` and ``negativePrefix``
  (lines 5418 and 5428), which say nothing of zero.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (lines 5063, 5068, 5073 and 5078).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's prefixes and suffixes
  (lines 2791 to 2794), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 126 in the manual
<tcs-xtce.html#reading-undefined-126>`__.

Containers and streams
----------------------

.. _undefined 24:

Undefined 24: Which derived container a packet is
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The containers are an unordered set, and a container's restriction criteria
identify it as a kind of its base, but nothing says which derived container
a packet is when the criteria of several hold. The Element Description
leaves the order of evaluation to the implementer, and, for a
``ContainerRefEntry`` to an abstract container, includes every match as a
union (see `contradictory 22`_).

Locations:

* XTCE 1.3 specification: 6.1.2.3, "ContainerSet", p. 9: "an unordered
  collection of SequenceContainers"; 6.1.2.3.1, "BaseContainer", p. 9:
  RestrictionCriteria "is used as a constraint to identify a
  SequenceContainer subtype from its BaseContainer", without saying what
  follows when several match.
* XTCE 1.3 schema: ``ContainerSetType`` (line 518), its annotation (line
  520): "Unordered Set of Containers"; ``BaseContainerType``'s
  ``RestrictionCriteria`` (lines 447 and 449): "the conditions that must
  evaluate to true in order for this container to be an extension of the
  parent container".
* XTCE 1.2 specification: the same text, 6.1.2.3 and 6.1.2.3.1, p. 9.
* XTCE 1.2 schema: the same annotations, ``ContainerSetType`` (lines 481
  and 483) and ``BaseContainerType``'s ``RestrictionCriteria`` (line 410).
* XTCE 1.1 specification: the same text, 7.1.2.3, "ContainerSet", and
  7.1.2.3.1, "BaseContainer", p. 10; Annex A.2, "Schema Text", p. 28:
  "Unordered Set of Containers".
* XTCE 1.1 schema: ``ContainerSetType`` (lines 442 and 444), the same
  annotation; ``SequenceContainerType``'s ``BaseContainer/RestrictionCriteria``
  (line 332).
* 660.1-G-2: 5.5, "Dynamic Container Matching", p. 5-15: "The order of
  evaluation of the conditions in each derived child are defined by the
  implementer"; 4.3.4.8.5.2, "Dynamic Container Matching", p. 4-143: "If
  multiple derived containers of that abstract container match, all will be
  dynamically included as a union."
* 660.0-B-2: as XTCE 1.2, p. 19.

tcs-xtce's reading: `undefined 24 in the manual
<tcs-xtce.html#reading-undefined-24>`__.

.. _undefined 25:

Undefined 25: What an error check covers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The bits an error check covers may start at the beginning or the end of the
container, offset by ``bitsFromReference``, but nothing says where they
stop, nor whether the field that holds the check value is left out. The
Element Description says, only for a parameter's encoding, that a parity
runs from its start to the last bit of the item, leaving out the parity bit,
and that a CRC is "similar".

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet", p. 7,
  only lists "error detection (CRC or Parity checks)" among the encodings.
* XTCE 1.3 schema: the ``reference`` attribute of ``ChecksumType`` (lines
  2504 and 2506), ``CRCType`` (lines 3965 and 3967), ``ParityType`` (lines
  4211 and 4213) and ``XORType`` (lines 5713 and 5715): "The bits involved
  in the calculation may start at the beginning or the end of the
  container"; their ``bitsFromReference`` (lines 2499, 3960, 4206 and 5708)
  "skip some bits against the reference position". ``ErrorDetectCorrectType``
  (line 4820), which the manual names, has no such text.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ChecksumType`` (lines 2389-2390),
  ``CRCType`` (lines 3749-3750) and ``ParityType`` (lines 3966-3967) have
  ``bitsFromReference`` and ``reference`` without annotation; there is no
  ``XORType``.
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 65:
  ``ErrorDetectCorrectType`` "provides for simple, but common error checking
  and detection", its ``Parity`` "Bit position starts with 'zero'".
* XTCE 1.1 schema: not addressed; ``ErrorDetectCorrectType`` (line 2496)
  gives ``Parity`` and ``CRC`` a ``bitsFromReference`` and ``reference``
  (lines 2514-2515 and 2533-2534) without annotation.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25: "The
  parity calculates from the location (reference, bitsFromReference) to the
  last bit of the item, not including the parity bit itself"; for the CRC,
  "BitsFromReference and reference are similar to Parity"; the checksum's
  paragraph is unfinished ("The Checksum...").
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 25 in the manual
<tcs-xtce.html#reading-undefined-25>`__.

Differences between XTCE versions that bear on it: `1213-022
<xtce-version-differences.html#v1213-022>`__.

.. _undefined 26:

Undefined 26: A check value of another size than its field
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A CRC's ``width`` is the size of its shift register, which need not be the
size of the parameter that holds the value, and a checksum may compute more
bits than it emits, but nothing says how a value goes into a smaller or
larger field: which bits are kept, or what fills the rest.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType``'s ``width`` (line 3940), its annotation (line
  3942): "not necessarily the number of bits of the parameter holding the
  value"; ``ChecksumType``'s ``hashSizeInBits`` (lines 2536 and 2538): "may
  use a larger internal bucket size than the emitted value size in bits".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``CRCType``'s ``width`` (line 3746) and
  ``ChecksumType``'s ``hashSizeInBits`` (line 2418) have no annotation.
* XTCE 1.1 specification and schema: not addressed; the ``CRC`` of
  ``ErrorDetectCorrectType`` (schema line 2525; specification Annex A.2,
  p. 66) has only a ``Polynomial``, no width.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  p. 4-25, says only that other CRC details "may need to be stored in
  AncillaryData".
* 660.0-B-2: not addressed (the XTCE 1.2 schema, through Annex A, has the
  attributes without annotation).

tcs-xtce's reading: `undefined 26 in the manual
<tcs-xtce.html#reading-undefined-26>`__.

.. _undefined 27:

Undefined 27: Checks on a transformed container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``BinaryEncoding`` may carry both an error check, applied to
"all or part of this container", and transform algorithms that convert its
binary data, but nothing says which side of the transform the check
covers: the bytes before it or after it. The same holds for a check of a
container included in a transformed one, and for each copy of a
repeated transformed container.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerBinaryDataEncodingType`` (line 3892): its
  ``ErrorDetectCorrect`` (line 3897) and its ``FromBinaryTransformAlgorithm``
  and ``ToBinaryTransformAlgorithm`` (lines 3907 and 3912, annotations 3909
  and 3914): "Used to convert binary data to an application data type";
  ``ErrorDetectCorrectType`` (line 4820), the annotations of its elements
  (lines 4827, 4832, 4837 and 4842): "applied to all or part of this
  container definition".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 435 and
  437): "May be used to indicate error detection and correction, ... or
  perform some custom processing"; it is a ``BinaryDataEncodingType`` (line
  3695), with ``ErrorDetectCorrect`` from ``DataEncodingType`` (line 3757)
  and the transform algorithms (lines 3707 and 3712).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 25: the container's
  ``BinaryEncoding`` "May be used to indicate error detection and
  correction"; p. 61: the transform algorithms.
* XTCE 1.1 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 312 and
  314), the same annotation; a ``BinaryDataEncodingType`` (line 2282), with
  ``ErrorDetectCorrect`` from ``DataEncodingType`` (line 2152) and the
  transform algorithms (lines 2290 and 2295).
* 660.1-G-2: 4.3.4.7, "BinaryEncoding Element", p. 4-137: it "may be used to
  indicate error detection and correction, change byte order, provide the
  size, or perform some custom processing", without an order; 4.3.2.2.5.3,
  "ErrorDetectCorrect Element", p. 4-24: the checks "may be used during
  the transmission of information on the link", which suggests the bytes
  on the wire without saying so.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 27 in the manual
<tcs-xtce.html#reading-undefined-27>`__.

.. _undefined 28:

Undefined 28: ``containerEnd`` in a container whose size varies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``containerEnd`` is an offset from the end of the container, and the
Element Description says its use depends on a known fixed size or range,
but nothing says where the end of a packet whose size varies is. The 1.2
and 1.3 schemas also propose ``nextEntry`` for deprecation, without saying
what a reader is to do with a document that uses it.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (line 585), its
  annotation (line 587): ""containerEnd" is given as a positive offset from
  the end of the container" and "The "nextEntry" attribute value is proposed
  for deprecation and should be avoided"; ``ReferenceLocationType`` (lines
  828 and 830): "If going backwards (containerEnd and nextEntry) then, the
  location refers to the end of the entry".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``LocationInContainerInBitsType``
  (lines 548 and 550) and ``ReferenceLocationType`` (lines 791 and 793).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 26: "relative to the
  end of the container (containerEnd)"; ``nextEntry`` is not deprecated.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``LocationInContainerInBits``
  (line 361), its ``referenceLocation`` (lines 368 and 370), with only the
  text of ``ReferenceLocationType``; ``nextEntry`` is not deprecated.
* 660.1-G-2: 4.3.4.8.10.2.2, "referenceLocation Attribute", p. 4-148: "The
  use of both containerEnd and nextEntry depends on a known fixed size or
  range"; 5.3.2.2.4, "Example #3--ContainerEnd", p. 5-5, Table 5-3, uses a
  container whose ``SizeInBits`` is fixed at 100.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 28 in the manual
<tcs-xtce.html#reading-undefined-28>`__.

Differences between XTCE versions that bear on it: `1112-408
<xtce-version-differences.html#v1112-408>`__, `1112-481
<xtce-version-differences.html#v1112-481>`__.

.. _undefined 29:

Undefined 29: What a stream's settings mean
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``inverted`` has no annotation, so whether the line levels or the decoded
bits are inverted is open (they differ for NRZ-M, NRZ-S, Bi-phase-M and
Bi-phase-S), as is the starting level of an NRZ-M or NRZ-S stream. A
variable stream's flag is a series of ones or zeros made illegal elsewhere
by bit insertion, with no pattern given, nor which bits are inserted, nor
what a flag of one bit, which ``flagSizeInBits`` allows, would be. A sync mask is truncated from the
left, without saying whether a 1 in it compares a bit. Nor is it said
whether a bi-phase stream's ``frameLengthInBits`` counts bits or half bits.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10, only
  names the kinds of stream.
* XTCE 1.3 schema: ``PCMStreamType`` (line 3032), its ``inverted`` (line
  3040), with no annotation; ``VariableFrameStreamType`` (lines 3111 and
  3113): "a series of one's or zero's (usually one's)" ... "made to be
  illegal in the PCM stream by zero or one bit insertion"; ``FlagType``'s
  ``flagSizeInBits`` (line 2971), with no annotation, a
  ``PositiveLongType`` that allows 1; ``SyncPatternType``'s
  ``maskLengthInBits`` (lines 3100 and 3102): "truncate the mask from the
  left"; ``FixedFrameStreamType``'s ``frameLengthInBits`` (line 3012), with
  no annotation.
* XTCE 1.2 specification: not addressed; 6.1.2.5, "StreamSet", p. 10.
* XTCE 1.2 schema: the same, ``PCMStreamType`` (line 2889; ``inverted``,
  line 2897), ``VariableFrameStreamType`` (lines 2968 and 2970),
  ``FlagType``'s ``flagSizeInBits`` (line 2828), ``SyncPatternType``'s
  ``maskLengthInBits`` (lines 2957 and 2959) and ``frameLengthInBits``
  (line 2869).
* XTCE 1.1 specification: 7.1.2.5, "StreamSet", p. 12, only names the kinds
  of stream; Annex A.2, "Schema Text", p. 52 ("truncate the mask from the
  left"), p. 53 ("zero or one bit insertion") and p. 54 (``inverted``).
* XTCE 1.1 schema: the same, ``PCMStreamType`` (line 1796; ``inverted``,
  line 1815), ``VariableFrameStreamType`` (lines 1739 and 1741), its
  ``Flag``'s ``flagSizeInBits`` (line 1756), the ``SyncPattern``'s
  ``maskLengthInBits`` (lines 1712 and 1714) and ``frameLengthInBits``
  (line 1735).
* 660.1-G-2: not addressed; 4.3.6, "StreamSet", p. 4-156, has an example
  with ``pcmType="NRZM"`` and no starting level.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 29 in the manual
<tcs-xtce.html#reading-undefined-29>`__.

.. _undefined 30:

Undefined 30: Transforms on data that isn't whole bytes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Transform algorithms convert binary data, but nothing says how one takes
data that doesn't fill whole bytes, or doesn't start on a byte boundary;
nor whether one takes the bytes of ``leastSignificantBitFirst`` binary
data as sent or with each byte's bits reversed; nor how many bytes on
the wire a transformed container without a ``SizeInBits`` takes when it
is included or repeated.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``ContainerBinaryDataEncodingType``'s
  ``FromBinaryTransformAlgorithm`` and ``ToBinaryTransformAlgorithm`` (lines
  3907 and 3912) and ``BinaryDataEncodingType``'s (lines 3868 and 3873) say
  only "Used to convert binary data to an application data type".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``BinaryDataEncodingType``'s transform
  algorithms (lines 3707 and 3712), the same annotation.
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 61,
  the same annotation.
* XTCE 1.1 schema: not addressed; ``BinaryDataEncodingType``'s transform
  algorithms (lines 2290 and 2295).
* 660.1-G-2: not addressed; 4.3.2.2.5.8.2, "From/ToBinaryTransformAlgorithm",
  p. 4-37: "custom algorithms used to describe the conversion from a binary
  format to the destination format"; 4.3.4.7, "BinaryEncoding Element",
  p. 4-137: a container's ``BinaryEncoding`` is "used to explicitly set
  the size of the container", without saying it must when there is a
  transform.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 30 in the manual
<tcs-xtce.html#reading-undefined-30>`__.

.. _undefined 31:

Undefined 31: Checksums repeated, compared or assigned
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A checksum field's value is computed from the container, but nothing says
what a repeated one covers (one in a ``RepeatEntry``, or in a repeated
container), nor what a restriction criterion or an argument assignment
means on a value that the packet computes.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the ``parameterRef`` of ``ChecksumType``
  (lines 2541 and 2543), ``CRCType`` (lines 3970 and 3972), ``ParityType``
  (lines 4216 and 4218) and ``XORType`` (lines 5718 and 5720): "Reference
  to the parameter that contains the value of ... based on this container",
  with nothing on repeats, criteria or assignments.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the check types have no ``parameterRef``.
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: not addressed; 9.3.2.2, "The Parameters", p. 9-6: "The
  CheckSum is calculated by the system and inserted into the EntryList";
  5.3.4, "IncludeCondition", p. 5-8, includes a ``CheckSum`` parameter only
  when a flag is set; 4.3.4.8.10.3.1, "General" (of "RepeatEntry"),
  p. 4-148: repeats are "samples of the same memory location over time",
  which a computed check is not; 4.3.4.8.5.1, "General" (of
  "ContainerRefEntry"), p. 4-143: a ``RepeatEntry`` on a
  ``ContainerRefEntry`` is "treated against the entire container being
  inserted", without saying whether its check is then of each copy or of
  all of them; 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25: a
  parity bit's range runs "to the last bit of the item", without saying
  what the item is for a copy.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 31 in the manual
<tcs-xtce.html#reading-undefined-31>`__.

.. _undefined 32:

Undefined 32: A check in a transformed container that covers bytes after it
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Nothing says where an error check in a transformed container stops when it
covers bytes after it and the container's size varies, as what follows it
is the transform's output. Where its bits start after the container,
nothing says where they start either, as that depends on the size of the
container on the wire, known only once it is transformed.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the ``reference`` attributes of the check
  types (lines 2504, 3965, 4211 and 5713) give "the end of the container"
  as a start, and ``ContainerBinaryDataEncodingType`` (line 3892) holds the
  check (line 3897) and the transforms (lines 3907 and 3912) together.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``BinaryDataEncodingType`` (line 3695).
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  p. 4-25, gives ``reference="end"`` as "the last bit in the stream of the
  item", without saying which stream that is when the item is
  transformed.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 32 in the manual
<tcs-xtce.html#reading-undefined-32>`__.

.. _undefined 33:

Undefined 33: An enumeration or integer that chooses an indirect entry
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IndirectParameterRefEntry``'s value is a parameter's name or, with
``aliasNameSpace``, its alias, but nothing says which of an enumeration's
raw value or label that is, nor how an integer is one. (A
``ParameterInstance`` uses the calibrated value by default.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IndirectParameterRefEntryType`` (line 572), its
  annotation (line 574): "The value of the parameter in ParameterInstance
  must use either the name of the Parameter or its alias"; its
  ``aliasNameSpace`` (line 581); ``ParameterInstanceRefType``'s
  ``useCalibratedValue`` (line 1040), default ``true``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IndirectParameterRefEntryType`` (lines 535
  and 537; ``aliasNameSpace``, line 544) and ``useCalibratedValue`` (line
  1003).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 29, the same
  annotation.
* XTCE 1.1 schema: the same, ``IndirectParameterRefEntryType`` (lines 524
  and 526; ``aliasNameSpace``, line 533) and ``useCalibratedValue`` (line
  681).
* 660.1-G-2: 4.3.4.8.8, "IndirectParameterRefEntry", pp. 4-144 and 4-145:
  "The value of the parameter in parameter instance must use either the
  name of the parameter or its alias" and "The ParameterInstance should hold
  the name of a parameter", without types.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 33 in the manual
<tcs-xtce.html#reading-undefined-33>`__.

.. _undefined 34:

Undefined 34: Comparing a value that may be absent
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A criterion may compare a value that an ``IncludeCondition`` leaves out of
some packets, and an entry left out is as if it did not exist, but nothing
says what a comparison with it gives.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (lines 687
  and 689): "When the include condition evaluates to false, it is as if the
  entry does not exist"; ``ComparisonType`` (line 4684) says nothing of an
  absent value.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IncludeCondition`` (lines 650 and 652).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 27: "A parameter
  that is not included will be treated as if it did not exist in the
  sequence at all."
* XTCE 1.1 schema: the same, ``IncludeCondition`` (lines 390 and 392).
* 660.1-G-2: not addressed; 4.3.4.8.10.4, "IncludeCondition Element",
  p. 4-149, and 5.3.4, "IncludeCondition", p. 5-8, say only that the entry
  is included when the condition holds; 4.3.4.8.8, on the
  ``IndirectParameterRefEntry``, and 5.5, p. 5-15, on including an
  abstract container, say only what is included.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 34 in the manual
<tcs-xtce.html#reading-undefined-34>`__.

.. _undefined 35:

Undefined 35: Moved to contradictory 79
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A condition on a value that comes later in the packet was listed here,
but the Green Book contradicts itself on it, so it is `contradictory 79`_
now. The number is kept, so that the others don't change.

tcs-xtce's reading: `undefined 35 in the manual
<tcs-xtce.html#reading-undefined-35>`__.

.. _undefined 36:

Undefined 36: How a received command is recognised
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE describes building commands, not telling which ``MetaCommand`` a
received packet is. The commands are an unordered collection, and the
Element Description calls a command's restriction criteria "assertions",
whose values the system works out, rather than tests.

Locations:

* XTCE 1.3 specification: 5, "Symbols (and abbreviated terms)", p. 3: "a
  MetaCommandSet is an unordered collection of command descriptions";
  6.1.3.2, "MetaCommandSet", p. 14: "an unordered collection of
  MetaCommands"; 6.1.3.2.3, "CommandContainer", p. 15: RestrictionCriteria
  "constrain the values of one or more entries from the parent Container".
* XTCE 1.3 schema: ``MetaCommandSetType`` (lines 1990 and 1992): "an
  unordered collection of command definitions"; ``CommandContainerType``'s
  ``BaseContainer`` (line 1881), a ``BaseContainerType`` whose
  ``RestrictionCriteria`` (lines 447 and 449) "must evaluate to true in order
  for this container to be an extension of the parent container".
* XTCE 1.2 specification: the same text, 5, p. 2; 6.1.3.2, p. 14; 6.1.3.2.3,
  p. 15.
* XTCE 1.2 schema: the same, ``MetaCommandSetType`` (lines 1926 and 1928),
  ``CommandContainerType``'s ``BaseContainer`` (line 1822) and
  ``BaseContainerType``'s ``RestrictionCriteria`` (line 410).
* XTCE 1.1 specification: the same text, 5, p. 3; 7.1.3.2, "MetaCommandSet",
  p. 15; 7.1.3.2.3, "CommandContainer", p. 16; Annex A.2, "Schema Text",
  p. 44: ``CommandContainerType``, "The Key = Command Op Code".
* XTCE 1.1 schema: ``MetaCommandSet`` (lines 136 and 138): "A set of
  Command Definitions"; ``CommandContainerType`` (lines 1275 and 1277): "The
  Key = Command Op Code"; its ``BaseContainer/RestrictionCriteria`` (line
  1286).
* 660.1-G-2: 4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "In
  CommandMetaData, RestrictionCriteria are assertions"; 5.4.2.3.2, note 3,
  p. 5-14, for telemetry: "If possible, the expressions only use the
  operator '=='".
* 660.0-B-2: as XTCE 1.2, pp. 12, 24 and 25.

tcs-xtce's reading: `undefined 36 in the manual
<tcs-xtce.html#reading-undefined-36>`__.

.. _undefined 37:

Undefined 37: What an initialValue gives
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An argument's or parameter's ``initialValue`` takes precedence over its
type's, and is the value it starts with, but XTCE says no more of what it
gives:

* XTCE never says that an argument's is sent when the operator gives none,
  nor that a command can't be sent without one, nor what an argument with
  none is sent as.
* It doesn't say what a packet gives a parameter with one that the packet
  leaves out, such as an entry whose ``IncludeCondition`` doesn't hold: no
  value, the ``initialValue``, or the value the last packet that held it
  gave.
* It doesn't say which a derived meta-command sends where its
  ``ArgumentAssignment`` gives an argument of its base another value than
  the argument's ``initialValue``: the assigned value, the
  ``initialValue`` being only where the argument starts, or neither, the
  two disagreeing.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.2, "ArgumentList",
  pp. 14-15: "command arguments are variable inputs to a command either
  supplied by an operator or automation software".
* XTCE 1.3 schema: ``ArgumentType``'s ``initialValue`` (lines 1689 and
  1691): "Takes precedence over an initial value given in the data type".
* XTCE 1.2 specification: not addressed; the same text, 6.1.3.2.2, p. 15.
* XTCE 1.2 schema: the same, ``ArgumentType``'s ``initialValue`` (lines 1630
  and 1632), which adds "Values are calibrated unless there is an option to
  override it".
* XTCE 1.1 specification: not addressed; 7.1.3.2.2, "ArgumentList", p. 16;
  Annex A.2, "Schema Text", p. 39: "Will overwrite an initial value defined
  for the ArgumentType".
* XTCE 1.1 schema: ``MetaCommandType``'s ``ArgumentList/Argument``
  ``initialValue`` (lines 994 and 996): "Used to set the initial calibrated
  values of Arguments. Will overwrite an initial value defined for the
  ArgumentType."
* 660.1-G-2: not addressed for arguments; 4.3.3.4, "initialValue
  Attribute", p. 4-125, for a parameter: "it will override any initialValue
  in the ParameterType".
* 660.0-B-2: as XTCE 1.2, p. 25; otherwise through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 37 in the manual
<tcs-xtce.html#reading-undefined-37>`__.

.. _undefined 38:

Undefined 38: Criteria other than ``==`` on a command
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description has the system work out from a command's
restriction criteria the values that make them true. An ``==`` with a
constant gives one value; for ``<``, ``!=`` or ``ORedConditions`` no one
value does, and nothing says what is sent.

Locations:

* XTCE 1.3 specification: 6.1.3.2.3, "CommandContainer", p. 15: "the
  function of RestrictionCriteria is to constrain the values of one or more
  entries from the parent Container", without saying how a value is chosen.
* XTCE 1.3 schema: ``CommandContainerType``'s ``BaseContainer`` (line 1881):
  "this references the CommandContainer from the BaseMetaCommand"; a
  ``BaseContainerType``, whose ``RestrictionCriteria`` (lines 447 and 449)
  are conditions "that must evaluate to true".
* XTCE 1.2 specification: the same text, 6.1.3.2.3, p. 15.
* XTCE 1.2 schema: the same, ``CommandContainerType``'s ``BaseContainer``
  (line 1822) and ``BaseContainerType``'s ``RestrictionCriteria`` (line
  410).
* XTCE 1.1 specification: the same text, 7.1.3.2.3, "CommandContainer",
  p. 16; Annex A.2, "Schema Text", p. 44: RestrictionCriteria "lists
  conditions that must be true for this Container to be 'this' subContainer
  type".
* XTCE 1.1 schema: ``CommandContainerType``'s
  ``BaseContainer/RestrictionCriteria`` (lines 1286 and 1288), the same.
* 660.1-G-2: 4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "The
  system processes the expressions to determine which values will make the
  expressions true."
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `undefined 38 in the manual
<tcs-xtce.html#reading-undefined-38>`__.

.. _undefined 39:

Undefined 39: Assignments in an included container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A meta-command may include, with a ``ContainerRefEntry``, the
``CommandContainer`` of another whose ``BaseMetaCommand`` assigns some of
its arguments, or whose container's restriction criteria compare one
``==`` with a constant ("assertions", whose values the system works out).
XTCE doesn't say whether the including command's packet is built with
those values, as its own assignments are, or only checked for them; nor,
when the container is included more than once, conditionally or repeated,
which copies they apply to.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.1, "BaseMetaCommand",
  p. 14: "Arguments of the BaseMetaCommand are inherited by this
  MetaCommand"; 6.1.3.2.3, "CommandContainer", p. 15.
* XTCE 1.3 schema: not addressed; ``CommandContainerEntryListType``'s
  ``ContainerRefEntry`` (lines 1819 and 1821): "Specify the content of
  another Container to be a part of this container layout definition";
  ``ArgumentAssignmentListType`` (lines 1341 and 1343): assignments
  "specialize a MetaCommand or BlockMetaCommand when inheriting from another
  MetaCommand".
* XTCE 1.2 specification: not addressed; the same text, 6.1.3.2.1, p. 14.
* XTCE 1.2 schema: not addressed; the same, ``ContainerRefEntry`` (lines
  1760 and 1762) and ``ArgumentAssignmentListType`` (lines 1304 and 1306).
* XTCE 1.1 specification: not addressed; 7.1.3.2.1, "BaseMetaCommand",
  p. 15; Annex A.2, "Schema Text", p. 38 (``ArgumentAssignmentList``) and
  p. 44 (``ContainerRefEntry``).
* XTCE 1.1 schema: not addressed; ``CommandContainerEntryListType``'s
  ``ContainerRefEntry`` (line 1248) and ``BaseMetaCommand``'s
  ``ArgumentAssignmentList`` (line 959).
* 660.1-G-2: 4.4.5.2.4.3, "ContainerRefEntry Element", p. 4-166: "It is
  probably bad form to refer to another MetaCommand/CommandContainer here";
  4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "RestrictionCriteria
  are assertions"; Table 4-20, "MetaCommand Inheritance Rules", p. 4-164:
  "If argument is the same name, it overrides the parent's
  ArgumentAssignment", for inheritance only.
* 660.0-B-2: as XTCE 1.2, p. 24; otherwise through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 39 in the manual
<tcs-xtce.html#reading-undefined-39>`__.

.. _undefined 51:

Undefined 51: The CRC's ``direction``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 gives ``CRCType`` a ``direction``, a ``BitOrderType`` that
defaults to ``mostSignificantBitFirst``: "The direction to perform the CRC
calculation." It says nothing of how that relates to ``reflectData``,
which the same type's annotation says reverses "the bit order in the
incoming data", nor to ``reflectRemainder`` or to the bit order of the
data covered. ``direction="leastSignificantBitFirst"`` and
``reflectData="true"`` may be two ways of saying the same thing, may
combine (and cancel), or one may override the other. See also
`ambiguous 11`_, on what ``reflectData`` reflects.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921):
  "reflectData and reflectRemainder may also be specified to reverse the
  bit order in the incoming data and/or the result."; ``reflectData``
  (lines 3945 and 3947): "Endianness of the input data, true=little,
  false=big."; ``reflectRemainder`` (lines 3950 and 3952); ``direction``
  (line 3955), ``type="xtce:BitOrderType"
  default="mostSignificantBitFirst"``, its annotation (line 3957): "The
  direction to perform the CRC calculation."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``CRCType`` (line 3730) has the same
  type annotation (lines 3732 to 3738), ``reflectData`` and
  ``reflectRemainder`` (lines 3747 and 3748), but no ``direction``.
* XTCE 1.1 specification: not addressed; Annex A.2, Schema Text, p. 66,
  has the 1.1 ``CRC`` element, without reflections or a direction.
* XTCE 1.1 schema: not addressed; ``ErrorDetectCorrectType``'s ``CRC``
  (line 2525) has only a ``Polynomial``, ``bitsFromReference`` and
  ``reference``.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, ErrorDetectCorrect Element, p.
  4-25, gives the CRC only "the offset (bitsFromReference) and the
  reference (start or end), then the polynomial itself", and "Other CRC
  details may need to be stored in AncillaryData."
* 660.0-B-2: not addressed; its schema, XTCE 1.2's, has no
  ``direction``.

tcs-xtce's reading: `undefined 51 in the manual
<tcs-xtce.html#reading-undefined-51>`__.

Differences between XTCE versions that bear on it: `1213-024
<xtce-version-differences.html#v1213-024>`__.

.. _undefined 55:

Undefined 55: ``nextEntry`` before an entry whose size varies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``nextEntry`` location places the end of an entry, so its start is that
end less its size. The Element Description makes its use depend on "a
known fixed size or range", which allows a size that varies within a
range, such as one a value decoded earlier gives, but nothing says where
an entry starts whose size only decoding it tells, such as a terminated
string. See also `undefined 28`_, on ``containerEnd``, which the same
sentence covers, and which also has the deprecation of ``nextEntry``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ReferenceLocationType`` (lines 828 and 830): "If
  going backwards (containerEnd and nextEntry) then, the location refers
  to the end of the entry"; ``LocationInContainerInBitsType`` (line 585),
  its annotation (line 587): "The "nextEntry" attribute value is proposed
  for deprecation and should be avoided".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``ReferenceLocationType`` (lines
  791 and 793) and ``LocationInContainerInBitsType`` (lines 548 and 550).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``SequenceEntryType``'s
  ``LocationInContainerInBits`` (line 361) and its ``referenceLocation``
  (lines 368 and 370).
* 660.1-G-2: 4.3.4.8.10.2.2, "referenceLocation Attribute", p. 4-148: "The
  use of both containerEnd and nextEntry depends on a known fixed size or
  range".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 55 in the manual
<tcs-xtce.html#reading-undefined-55>`__.

.. _undefined 64:

Undefined 64: The ``initialValue`` of a repeated parameter or argument
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An entry with a ``RepeatEntry`` reports the same parameter or argument
more than once, and a parameter or argument may have an
``initialValue``, its own or its type's. Nothing says what the copies
start with: each the ``initialValue``; only the first, the others
nothing; or whether the ``initialValue`` is allowed at all on a repeated
entry. Nor, where another value gives the ``Count``, how many copies
there are before that value is decoded. The ``RepeatEntry`` annotation
says the copies have "the same physical meaning" but are not to be
"construed to be equivalent to arrays", while the ``initialValue`` is
given for one value of the type.

The same holds of a ``ContainerRefEntry`` with a ``RepeatEntry``: the
container it names is included several times, and the parameters or
arguments of its entries may have ``initialValue`` attributes. Nothing
says whether every copy of the container starts with them, only the
first, or none, so a command that includes such a container repeatedly
has no stated starting value for the copies its program leaves unset.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 682 and
  684): "When an entry repeats, it effectively specifies that the same
  entry is reported more than once in the container and has the same
  physical meaning. This should not be construed to be equivalent to
  arrays"; ``ArgumentSequenceEntryType``'s (lines 719 and 721), the
  same; ``RepeatType`` (lines 5549 and 5551): "how an Entry is
  identically repeated", and its ``Count`` (lines 5554 and 5556), "either
  fixed or dynamic"; ``ArgumentRepeatType`` (line 5566).
  ``ParameterType``'s ``initialValue`` (lines 1104 and 1106) and
  ``ArgumentType``'s (lines 1689 and 1691), which give one value of the
  type and say nothing of repeats. ``ContainerRefEntryType`` (line 496)
  extends ``SequenceEntryType``, and ``ArgumentContainerRefEntryType``
  (line 311), a command container's ``ContainerRefEntry`` (line 1819),
  extends ``ArgumentSequenceEntryType``: both take the same
  ``RepeatEntry``, and say nothing of the included entries' initial
  values.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same ``RepeatEntry`` annotations (lines 645 and
  647, 682 and 684); ``RepeatType`` (lines 5194 and 5196);
  ``ParameterType``'s ``initialValue`` (lines 1067 and 1069) and
  ``ArgumentType``'s (line 1630).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 385 and
  387): "May be used when this entry repeats itself in the sequence
  container"; ``RepeatType`` (lines 2913 and 2915); an ``initialValue``
  only on types, such as ``IntegerDataType``'s (lines 2078 and 2080), and
  on a ``MetaCommand``'s ``Argument`` (lines 994 and 996).
* 660.1-G-2: not addressed; 4.3.3.4, "initialValue Attribute", p. 4-125,
  and 4.3.4.8.10.3.1, "General" (of "RepeatEntry"), p. 4-148, each speak
  of its own element only.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 64 in the manual
<tcs-xtce.html#reading-undefined-64>`__.

.. _undefined 66:

Undefined 66: The ``initialValue`` of an entry that holds part of an array
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``ArrayParameterRefEntry`` or ``ArrayArgumentRefEntry`` with a
``DimensionList`` holds only part of its array, a subset, while the
parameter's or argument's ``initialValue`` gives every element of the
whole array. Nothing says which elements the part starts with: those at
the part's own indices; the first ones, as many as the part holds; or
whether the ``initialValue`` is allowed at all with a subset. A
``DimensionList`` the same size as the type's is, the schema says, not a
subset, and keeps the whole ``initialValue``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayParameterRefEntryType`` (lines 404 and 406):
  "Specify the dimension sizes if you subsetting the array ... otherwise
  the ones in the ParameterType are assumed"; its sequence (lines 410
  and 412): "Only used for subsetting an array"; its ``DimensionList``
  (lines 414 and 416): "The dimension here if used for subsetting must be less than
  the ones in the type. It's not a subset if its the same size";
  ``ArgumentArrayArgumentRefEntryType``'s ``DimensionList`` (lines 279
  and 281) and ``ArgumentArrayParameterRefEntryType``'s (lines 300 and
  302), the same. ``ParameterType``'s ``initialValue`` (lines 1104 and
  1106) and ``ArgumentType``'s (lines 1689 and 1691) give "arrays using
  JSON syntax", and ``ArrayDataTypeType``'s (lines 3195 and 3197) "the
  individual elements of the array", each of the whole array.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same ``ArrayParameterRefEntryType`` (lines 367
  and 369) and its ``DimensionList`` (lines 377 and 379); no
  ``initialValue`` on an array type, and ``ParameterType``'s
  ``initialValue`` (lines 1067 and 1069) lists scalar forms only.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ArrayParameterRefEntryType`` (lines 537 and 539):
  "the entry may represent only a part of the Array"; no array
  ``initialValue``.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 66 in the manual
<tcs-xtce.html#reading-undefined-66>`__.

.. _undefined 74:

Undefined 74: An outside check on a field in a transformed container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An error check's field may be in an included container that has
transform algorithms while the check, of the packet or of another
container, covers bits outside that container. Where those bits run into
the transformed container, nothing says whether the check covers its
bytes on the wire, which hold the field's own value once transformed, or
its bytes before the transform, nor in what order the check and the
transform are computed when encoding.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; the check types' ``parameterRef``
  (``ChecksumType``, lines 2541 and 2543; ``CRCType``, lines 3970 and
  3972; ``ParityType``, lines 4216 and 4218; ``XORType``, lines 5718 and
  5720) names "the parameter that contains the value", in any container,
  and ``ContainerBinaryDataEncodingType`` (line 3892) gives a container
  its transforms (lines 3907 and 3912) with no word on checks of other
  containers.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the check types have no
  ``parameterRef``, and ``BinaryDataEncodingType`` (line 3695) has the
  transforms (lines 3707 and 3712).
* XTCE 1.1 specification and schema: not addressed.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  p. 4-25: "The parity calculates from the location (reference,
  bitsFromReference) to the last bit of the item, not including the
  parity bit itself", with nothing on items transformed in between;
  4.3.4.8.5.1, "General" (of "ContainerRefEntry"), p. 4-143: "The
  container being referred to should be treated as a single unit with its
  addresses resolved first."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 74 in the manual
<tcs-xtce.html#reading-undefined-74>`__.

.. _undefined 75:

Undefined 75: A checksum field that isn't a plain unsigned integer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A check's ``parameterRef`` names "the parameter that contains the value"
of the check, and nothing limits that parameter's type, but nothing says
how a check is held in one that isn't an unsigned binary integer: one
whose type calibrates it, is signed or BCD, is an enumeration or a float,
or whose bits are sent least significant first. The check may be its raw
bits, its calibrated value, or neither.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: the ``parameterRef`` of ``ChecksumType`` (lines 2541
  and 2543): "Reference to the parameter that contains the value of this
  computed checksum or hash based on this container", and the same of
  ``CRCType`` (lines 3970 and 3972), ``ParityType`` (lines 4216 and 4218)
  and ``XORType`` (lines 5718 and 5720), with nothing on the parameter's
  type.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ChecksumType`` (line 2378),
  ``CRCType`` (line 3730) and ``ParityType`` (line 3961) have no
  ``parameterRef``, so name no parameter.
* XTCE 1.1 specification and schema: not addressed; the ``Parity`` and
  ``CRC`` of ``ErrorDetectCorrectType`` (schema lines 2501 and 2525) name
  no parameter.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, gives where a check lies and what it covers, not the
  type of what holds it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 75 in the manual
<tcs-xtce.html#reading-undefined-75>`__.

.. _undefined 76:

Undefined 76: An indirect entry that chooses a checksum field
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IndirectParameterRefEntry`` includes whichever parameter its value
names, and a check's ``parameterRef`` names the parameter that holds the
check, but nothing says what a check is whose field only the value puts in
the packet: whether it covers the packet as laid out with the field, and
when it is computed, since which field is there is known only once the
value is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IndirectParameterRefEntryType`` (line 572), its
  annotation (line 574): "An entry whose name is given by the value of a
  ParamameterInstance"; the ``parameterRef`` of ``ChecksumType`` (lines
  2541 and 2543) and ``CRCType`` (lines 3970 and 3972), "the parameter that
  contains the value", with nothing on one an indirect entry chooses.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``IndirectParameterRefEntryType`` (line
  535), and checks that name no parameter.
* XTCE 1.1 specification and schema: not addressed;
  ``IndirectParameterRefEntryType`` (schema line 524), and checks that
  name no parameter.
* 660.1-G-2: not addressed; 4.3.4.8.8, "IndirectParameterRefEntry",
  pp. 4-144 and 4-145, and 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, say nothing of each other.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 76 in the manual
<tcs-xtce.html#reading-undefined-76>`__.

.. _undefined 92:

Undefined 92: A packet longer than its container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's size is the sum of its entries' sizes, or its
``BinaryEncoding``'s ``SizeInBits``. Nothing says what a decoder does
with the octets of a packet that go on after the container ends: whether
the packet is in error, or the octets are left for whatever comes next.
Any container may meet such a packet, as a packet's length is known only
when it arrives.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 472 and 474), which may "provide the size (when it can't be
  derived)", says nothing of data after the container.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 435 and 437), the same annotation.
* XTCE 1.1 specification: not addressed; Annex A, p. 25, the same
  annotation.
* XTCE 1.1 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 312 and 314), the same annotation.
* 660.1-G-2: not addressed; 4.3.4.8.1, "General", p. 4-138, gives a
  container's size as the sum of its entries' ("calculated by summing the
  lengths of the DataEncodings"), and nothing of a packet that is longer.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open trailing-data``, with the resolutions ``runtime-error``
(decoding fails where the packet is longer than the container) and
``ignore-trailing`` (the octets after the container are ignored). It
has no ``reject``, as any document can meet a longer packet. Once it is
built, ``runtime-error`` will be the default, and ``ignore-trailing``
selectable, replacing what tcs-xtce does now, which is to ignore those
octets (see `Known limitations in
the manual <tcs-xtce.html#known-limitations>`__). See `Not implemented
in the manual <tcs-xtce.html#planned-undefined-92>`__.

.. _undefined 93:

Undefined 93: Who fills in an error check's field when encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An error check in a container's ``BinaryEncoding`` (a ``Checksum``,
``CRC``, ``Parity`` or ``XOR``) may name, with its ``parameterRef``, the
field that holds its value. The XTCE 1.3 schema makes that attribute
optional because not every implementation verifies the field in
telemetry, or creates it in a telecommand, from the XTCE definition. So
when a container is encoded, nothing says whether the encoder computes
the check and writes it into the field, or writes the value it is given,
as for any other field.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: the ``parameterRef`` of ``ChecksumType`` (line 2541),
  ``CRCType`` (line 3970), ``ParityType`` (line 4216) and ``XORType``
  (line 5718), each with the annotation (lines 2543, 3972, 4218 and 5720)
  "This attribute is optional because not all implementations verify
  (telemetry) or create (telecommand) error control fields using the
  XTCE definition."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; its ``ChecksumType`` (line 2378),
  ``CRCType`` (line 3730) and ``ParityType`` (line 3961) have no
  ``parameterRef``, and it has no ``XORType``, so no check names a field.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``ErrorDetectCorrectType`` (line 2496)
  has a ``Parity`` and a ``CRC``, neither with a ``parameterRef``.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, describes the checks and not their fields. Its
  example command of 9.3.2.2, "The Parameters", p. 9-6, has a ``CheckSum``
  parameter that "is calculated by the system and inserted into the
  EntryList", though no error check of its container names it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open check-encode``, with the resolutions ``reject``
(encoding a container with an error check that names its field is
refused), ``compute`` (the encoder computes the check and writes it into
the field, and refuses a value given for the field that differs, as
tcs-xtce does now) and ``caller-value`` (the field holds
the value it is given). See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-93>`__.

.. _undefined 97:

Undefined 97: A value given for an entry left out
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

When a packet or command is encoded, the program may give a value for an
entry whose ``IncludeCondition`` doesn't hold. The entry is then left out
of the packet, "as if the entry does not exist", and so the value given
for it is not written anywhere. Nothing says whether an encoder refuses
such a value or drops it without a word. Only a value a program gives
relies on the point, never the document.

Two other constructs leave out a value given in the same way. An
``IndirectParameterRefEntry`` holds the one parameter its selecting value
names, and a value given for another parameter it could hold is not
written. A ``ContainerRefEntry`` to an abstract container holds the
containers derived from it whose restriction criteria hold (see
`contradictory 22`_), and a value given for an entry of one that isn't
chosen is not written. Neither says what becomes of such a value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line 687),
  its annotation (line 689): "When the include condition evaluates to
  false, it is as if the entry does not exist"; the same for commands
  (lines 724 and 726). Nothing on a value given for such an entry.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IncludeCondition`` (lines 650 and 652, 687
  and 689).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 27,
  says only that a parameter not included is treated as if it were not
  in the sequence.
* XTCE 1.1 schema: ``IncludeCondition`` (lines 390 and 392).
* 660.1-G-2: not addressed; 4.3.4.8.10.4, "IncludeCondition Element",
  p. 4-149, and 5.3.4, "IncludeCondition", p. 5-8, say only that the entry
  is included when the condition holds; 4.3.4.8.8, on the
  ``IndirectParameterRefEntry``, and 5.5, p. 5-15, on including an
  abstract container, say only what is included.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 97 in the manual
<tcs-xtce.html#reading-undefined-97>`__.

.. _undefined 104:

Undefined 104: An error check that names no field for its value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``ErrorDetectCorrect`` may hold a ``CRC``, ``Checksum``,
``XOR`` or ``Parity``, each saying how a check is computed and over which
of the container's bits. In XTCE 1.3 each names the parameter whose field
holds the check's value with ``parameterRef``, but that attribute is
optional, and the schema explains that it is so because some
implementations make or verify such fields without using their XTCE
definition. In XTCE 1.1 and 1.2 no check has a ``parameterRef`` at all.
Where none is given, nothing says where the check's value lies in the
packet, so it can be neither written when encoding nor compared when
decoding; nor does anything say whether a reader should then refuse the
container, leave the check to other software, or place the value
somewhere of its own choosing.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, mentions error detection only as part of a parameter's data
  encoding.
* XTCE 1.3 schema: a container's ``BinaryEncoding`` (line 472), of
  ``ContainerBinaryDataEncodingType`` (line 3892), has an optional
  ``ErrorDetectCorrect`` (line 3897) of ``ErrorDetectCorrectType`` (line
  4820), a choice of ``Checksum``, ``CRC``, ``XOR`` and ``Parity`` (lines
  4825, 4830, 4835 and 4840). The ``parameterRef`` of ``ChecksumType``
  (lines 2541 and 2543), ``CRCType`` (lines 3970 and 3972),
  ``ParityType`` (lines 4216 and 4218) and ``XORType`` (lines 5718 and
  5720) is optional, each annotation saying why: not every implementation
  uses the XTCE definition to verify or create such a field. Nothing says
  what a check without one means.
* XTCE 1.2 specification: not addressed, as in 1.3.
* XTCE 1.2 schema: a container's ``BinaryEncoding`` (line 435), of
  ``BinaryDataEncodingType`` (line 3695), has the ``ErrorDetectCorrect``
  of ``DataEncodingType`` (line 3757), whose ``ErrorDetectCorrectType``
  (line 4541) offers ``Checksum``, ``CRC`` and ``Parity`` (lines 4546 to
  4548), none with a ``parameterRef``, so no check names a field.
* XTCE 1.1 specification: not addressed; it too mentions error detection
  only as part of a parameter's data encoding.
* XTCE 1.1 schema: a container's ``BinaryEncoding`` (line 312), of
  ``BinaryDataEncodingType`` (line 2282), has the ``ErrorDetectCorrect``
  of ``DataEncodingType`` (line 2152), whose ``ErrorDetectCorrectType``
  (line 2496) has a ``Parity`` and a ``CRC`` (lines 2501 and 2525),
  neither naming a field.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, gives where a check starts and what it covers, and,
  for a parity, a bit position at the end of the item, with nothing on
  where a container's check value is held.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 104 in the manual
<tcs-xtce.html#reading-undefined-104>`__.

.. _undefined 138:

Undefined 138: What ``perContainerUpdate`` counts, and a rate with one bound
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``DefaultRateInStream`` and ``RateInStreamSet`` give how
often the container is expected in a stream, between a
``minimumValue`` and a ``maximumValue``, on a ``basis`` of
``perSecond`` or ``perContainerUpdate``. Nothing says what a
``perContainerUpdate`` rate counts the container's appearances against:
each update of the stream's frame container, of any container in the
stream, or of the container's parent. Both bounds are optional with no
default; reading a missing one as no bound needs no choice, as zero or
infinity would say the same. The schema says the rate "generally does
not affect the processing of the received containers", and the Element
Description that "the user defines the action taken".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RateInStreamType`` (line 794) and its annotation
  (line 796), its ``basis``, ``minimumValue`` and ``maximumValue``;
  ``BasisType`` (line 5851), whose annotation (line 5853) names
  ``perContainerUpdate`` without saying what it counts; a container's
  ``DefaultRateInStream`` (line 470) and ``RateInStreamSet`` (line 791).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``RateInStreamType`` (line 757) and
  ``BasisType`` (line 5468), ``DefaultRateInStream`` (line 433) and
  ``RateInStream`` (line 754).
* XTCE 1.1 specification: not addressed outside the reprinted schema.
* XTCE 1.1 schema: ``RateInStreamType`` (line 576), its ``basis`` with
  ``perContainerUpdate`` (line 584); ``DefaultRateInStream`` (line 296)
  and ``RateInStream`` (line 300).
* 660.1-G-2: 4.3.4.5, "DefaultRateInStream Element", p. 4-135: "The user
  defines the action taken"; 4.3.4.6, "RateInStreamSet Element", p.
  4-136. Neither says what is counted per update.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open rate-in-stream-basis``. See `Not implemented in the
manual <tcs-xtce.html#planned-undefined-138>`__.

.. _undefined 140:

Undefined 140: The order of several checks in one ``ErrorDetectCorrect``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``ErrorDetectCorrect`` may hold any number of checks.
Where one check's bits hold another's field, such as a CRC over the
whole packet and a checksum over its header, the order they are computed
in changes the values: computed in the order the document lists them,
each with the fields of those before it filled in; in the order of
their fields in the packet; or each over the data as it is sent. Nothing
says which, nor what is meant when two checks' bits hold each other's
fields.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ErrorDetectCorrectType`` (line 4820), a choice of
  ``Checksum``, ``CRC``, ``XOR`` and ``Parity`` with no bound on how many
  (lines 4820 to 4846), nothing said of order or overlap; a container's
  ``ErrorDetectCorrect`` (line 3897).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ErrorDetectCorrectType`` (line 4541), the same.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ErrorDetectCorrectType`` (line 2496), the same.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", pp. 4-24 and
  4-25, gives what one check covers, nothing on several.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 25`_, what one check covers.

tcs-xtce's reading: `undefined 140 in the manual
<tcs-xtce.html#reading-undefined-140>`__.


Commands
--------

.. _undefined 54:

Undefined 54: Which SpaceSystem an inherited significance puts at risk
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Significance`` without ``spaceSystemAtRisk`` puts "the current
SpaceSystem" at risk. Where a meta-command inherits the significance of
a base meta-command in another SpaceSystem, which is current is not
said: the SpaceSystem of the base, which defines the significance, or
that of the derived meta-command, whose issuance the risk comes from
("the one at risk by the issuance of this command").

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.5, p. 15, says only
  that significance is inherited.
* XTCE 1.3 schema: ``SignificanceType``'s ``spaceSystemAtRisk`` (lines
  2120 and 2122): "If none is supplied, then the current SpaceSystem is
  assumed to be the one at risk by the issuance of this command".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2056 and 2058.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1402 and 1404.
* 660.1-G-2: 4.4.5.3.3.2, "spaceSystemAtRisk Attribute", p. 4-172: "the
  SpaceSystem within the document that will be affected by this
  command", with no default.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 54 in the manual
<tcs-xtce.html#reading-undefined-54>`__.

.. _undefined 57:

Undefined 57: Inheriting constraints, an Interlock and alarm suspensions
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification and the schemas say what a derived meta-command does
with a base's arguments, verifiers and parameters to set, but not with
its ``Interlock`` or ``ParametersToSuspendAlarmsOnSet``, and the
specification says nothing of its ``TransmissionConstraintList``. The
schemas' ``TransmissionConstraintListType`` says the derived command's
constraints are "Appended to the TramsmissionConstraint List of the base
command", checked in order; the Element Description says they are
"prefixed to" the base's, the opposite order. Only the Element
Description says the rest: its Interlock "will override" the base's,
which it otherwise inherits; and its alarm suspensions are prefixed to
the base's, one for the same parameter overriding the base's.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.4, 6.1.3.2.6 and
  6.1.3.2.7, p. 15, describe each without inheritance.
* XTCE 1.3 schema: ``TransmissionConstraintListType``'s annotation (line
  2394): "Appended to the TramsmissionConstraint List of the base command.
  Constraints are checked in order."; otherwise not addressed:
  ``MetaCommandType``'s ``TransmissionConstraintList`` (line 2064),
  ``Interlock`` (line 2079) and ``ParametersToSuspendAlarmsOnSet`` (line
  2094).
* XTCE 1.2 specification: not addressed; the same sections, p. 15.
* XTCE 1.2 schema: the same annotation of
  ``TransmissionConstraintListType`` (line 2320); otherwise not
  addressed: lines 2000, 2015 and 2030.
* XTCE 1.1 specification: not addressed; 7.1.3.2.4 to 7.1.3.2.6, p. 17.
* XTCE 1.1 schema: the same annotation, of ``MetaCommandType``'s
  ``TransmissionConstraintList`` (line 1013); otherwise not addressed:
  lines 1064 and 1214.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  pp. 4-164 and 4-165: ``TransmissionConstraintList``, "Child's content
  prefixed to parent's content if present"; ``Interlock``, "Child's
  content will override parent's content if present; otherwise, child
  gets parent's content if specified"; ``ParameterToSuspendAlarmsOnSet``,
  "Child's content prefixed to parent's content if present. If the
  @parameterRef is the same, the child's overrides the parent's."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 57 in the manual
<tcs-xtce.html#reading-undefined-57>`__.

.. _undefined 58:

Undefined 58: Which SpaceSystem an inherited Interlock holds back
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``Interlock`` without ``scopeToSpaceSystem`` applies to "the
SpaceSystem that contains this MetaCommand". Where a meta-command
inherits the Interlock of a base meta-command in another SpaceSystem,
"this MetaCommand" may be the base, which gives the Interlock, or the
derived one, whose sending sets it. See also `undefined 54`_, the same
question for a significance.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.7, p. 15: "Interlocks
  are scoped to a SpaceSystem basis."
* XTCE 1.3 schema: ``InterlockType``'s ``scopeToSpaceSystem`` (lines 2232
  and 2234): "By default, it only applies to the SpaceSystem that
  contains this MetaCommand."
* XTCE 1.2 specification: not addressed; 6.1.3.2.7, p. 15.
* XTCE 1.2 schema: the same, lines 2168 and 2170.
* XTCE 1.1 specification: not addressed; 7.1.3.2.6, p. 17.
* XTCE 1.1 schema: the same, lines 1069 and 1071.
* 660.1-G-2: 4.4.5.3.5.2, "scopeToSpaceSystem Attribute", p. 4-173: "If
  none is specified, this SpaceSystem is assumed."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 58 in the manual
<tcs-xtce.html#reading-undefined-58>`__.

Differences between XTCE versions that bear on it: `1112-517
<xtce-version-differences.html#v1112-517>`__.

.. _undefined 60:

Undefined 60: What a block's step may name, and the values it needs
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``BlockMetaCommand``'s steps each name a meta-command to send, and the
schema says the block "contains argument values fully specified", but
not where a value may come from: the step only, or also the
meta-command's ``ArgumentAssignment``\ s and its arguments'
``initialValue``\ s. Nor does it say whether a step may give a value
that an ``ArgumentAssignment`` already fixes, or name an abstract
meta-command, which is "not instantiated", or another
``BlockMetaCommand``, though its type is a reference to a meta-command.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BlockMetaCommandType`` (lines 1780 and 1782):
  "Describe an ordered grouping of MetaCommands into a list, duplicates
  are valid. The block contains argument values fully specified.";
  ``MetaCommandStepListType`` (lines 2016 and 2018): "each step is a
  MetaCommand with associated arguments"; ``MetaCommandStepType`` (line
  2028); ``MetaCommandType``'s ``abstract`` attribute: "Abstract
  MetaCommand definitions that are not instantiated".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 1721, 1952 and 1964.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BlockMetaCommand`` (line 156): "simply a list of
  individual MetaCommands"; ``MetaCommandStep`` (line 167).
* 660.1-G-2: 4.4.5.4.3, "BlockMetaCommand Element", p. 4-180: "the
  argument list and the necessary argument values may be specified as
  well".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 60 in the manual
<tcs-xtce.html#reading-undefined-60>`__.

Differences between XTCE versions that bear on it: `1112-440
<xtce-version-differences.html#v1112-440>`__, `1112-442
<xtce-version-differences.html#v1112-442>`__, `1112-444
<xtce-version-differences.html#v1112-444>`__, `1213-091
<xtce-version-differences.html#v1213-091>`__.

.. _undefined 61:

Undefined 61: What a ``MetaCommandRef`` imports
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``MetaCommandRef`` includes "a MetaCommand defined in another
sub-system in this sub-system", and the SpaceSystem holding it "acts as
if the MetaCommand being referenced is in the MetaCommandSet". Neither
says whether that makes a second meta-command, compiled again in its new
SpaceSystem, or only gives the one meta-command a second name; whether
the name may be one already used there; whether a ``MetaCommandRef``
may name another, or a ``BlockMetaCommand``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MetaCommandSetType``'s ``MetaCommandRef`` (lines
  2004 and 2006): "Used to include a MetaCommand defined in another
  sub-system in this sub-system."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, line 1940.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, line 151.
* 660.1-G-2: 4.4.5.4.2, "MetaCommandRef Element", p. 4-180: "allows for
  the importation of a MetaCommand defined in another SpaceSystem. The
  SpaceSystem containing the MetaCommandRef acts as if the MetaCommand
  being referenced is in the MetaCommandSet."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 61 in the manual
<tcs-xtce.html#reading-undefined-61>`__.

.. _undefined 68:

Undefined 68: What ``lastEntryForThisArrayInstance`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A command container's ``ArrayArgumentRefEntry`` and
``ArrayParameterRefEntry`` may say ``lastEntryForThisArrayInstance``,
a boolean whose default is false, but nothing says what it does. Its
name suggests that an array's elements may be spread over several
entries, this one the last, but nothing says how the entries before it
divide the array, whether it changes how the entry is encoded, or what
follows from it being false.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentArrayArgumentRefEntryType``'s
  ``lastEntryForThisArrayInstance`` (line 286) and
  ``ArgumentArrayParameterRefEntryType``'s (line 307), each
  ``type="boolean" default="false"``, with no annotation.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 249 and 270.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: on ``ArrayParameterRefEntryType`` (line 572), which
  both containers' and commands' array entries use, with no annotation.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 68 in the manual
<tcs-xtce.html#reading-undefined-68>`__.

Differences between XTCE versions that bear on it: `1112-397
<xtce-version-differences.html#v1112-397>`__.

.. _undefined 73:

Undefined 73: Another meta-command's ``CommandContainer`` extended
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description lets a meta-command's ``CommandContainer``
extend another meta-command's, and requires it when the meta-command
extends that one through ``BaseMetaCommand``. Without a
``BaseMetaCommand``, the extended container's ``ArgumentRefEntry``
elements name arguments of a meta-command that isn't being sent, and
nothing says whether they are the extending meta-command's arguments of
the same names, the other meta-command's, or not allowed.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15, says only "Each MetaCommand may have one CommandContainer".
* XTCE 1.3 schema: ``CommandContainerType``'s ``BaseContainer`` (line
  1881), annotation (line 1883): "When a MetaCommand inherits/extends
  another MetaCommand, this references the CommandContainer from the
  BaseMetaCommand", with nothing on a meta-command that doesn't;
  ``ArgumentArgumentRefEntryType``'s ``argumentRef`` (line 265),
  unannotated.
* XTCE 1.2 specification: not addressed, as in 1.3.
* XTCE 1.2 schema: the same, ``CommandContainerType`` (line 1810), its
  ``BaseContainer`` (line 1822).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``CommandContainerType`` (line 1275),
  its ``BaseContainer`` (line 1283), unannotated but for its
  ``RestrictionCriteria``.
* 660.1-G-2: 4.4.5.2.4.1, "General", p. 4-165: "A
  MetaCommand/CommandContainer can extend another
  MetaCommand/CommandContainer, CommandContainerSet, or ContainerSet
  container. When a MetaCommand extends another MetaCommand, it is
  required by the XTCE syntax to specify
  MetaCommand/CommandContainer/BaseContainer to the other
  MetaCommand/CommandContainer."; 4.4.5.2.3.4, "MetaCommand
  Inheritance", p. 4-164: "Its CommandContainer is only inherited if the
  BaseContainer is explicitly set between the child and parent"; neither
  says whose arguments the other container's entries are when no
  ``BaseMetaCommand`` is set.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 73 in the manual
<tcs-xtce.html#reading-undefined-73>`__.

.. _undefined 80:

Undefined 80: Moved to contradictory 80
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CommandContainer`` of a meta-command with a ``BaseMetaCommand`` that
extends a container other than its ``BaseMetaCommand``'s was listed here,
but the schema and the Green Book each say both that it may and that it
may not, so it is `contradictory 80`_ now. The number is kept, so that
the others don't change.

tcs-xtce's reading: `undefined 80 in the manual
<tcs-xtce.html#reading-undefined-80>`__.

.. _undefined 81:

Undefined 81: Checks and transforms in a command's base containers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container that a command includes, repeats or extends may have base
containers whose ``BinaryEncoding`` has an ``ErrorDetectCorrect`` check
or transform algorithms. Nothing says whether such a check or transform
covers the base's own entries only, those of the containers derived from
it too, or, where the container is a command's base, the command's own
entries: the container inheritance rules don't list either among what a
derived container takes from its base.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15: "CommandContainers may also be constructed using inheritance.
  Just like SequenceContainers, ...", nothing on a base's encoding.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472),
  of ``ContainerBinaryDataEncodingType`` (line 3892), its
  ``ErrorDetectCorrect`` (line 3897): "used with this container", and
  its transform algorithms (lines 3907 and 3912); ``BaseContainerType``
  (line 442), nothing on its encoding.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ContainerType``'s ``BinaryEncoding`` (line
  435), of ``BinaryDataEncodingType`` (line 3695); ``BaseContainerType``
  (line 405).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, ``BinaryEncoding`` (line 312), unannotated.
* 660.1-G-2: 4.3.4.9.5.2, "Inheritance Rules", p. 4-152, and its Table
  4-19, "Container Inheritance Rules", p. 4-153, which gives only
  ``BinaryEncoding/SizeInContainer``: "Child's content will override
  parent's content if present; otherwise, child gets parent's content if
  specified"; 4.4.5.2.3.4, "MetaCommand Inheritance", p. 4-164: "The same
  rules apply to MetaCommand/CommandContainer inheritance as described in
  4.3.4.9"; 4.3.4.7, "BinaryEncoding Element", p. 4-137, without an
  order or a scope.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 81 in the manual
<tcs-xtce.html#reading-undefined-81>`__.

Alarms, algorithms and names
----------------------------

.. _undefined 40:

Undefined 40: The regular expressions of string alarms
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The syntax of a string alarm's regular expression is not specified, nor
whether a pattern must match the whole string or a part of it.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringAlarmLevelType`` (lines 6215 and 6217): "The
  specific implementation of the regular expression syntax is not specified
  in the schema at this time"; its ``matchPattern`` (line 6220).
  ``StringAlarmType`` (line 6230), which the manual names, has no such
  text.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StringAlarmLevelType`` (lines 5797 and 5799).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 77: "Pattern may be
  a regular expression".
* XTCE 1.1 schema: ``StringAlarmType`` (line 3146), its ``StringAlarm``
  (lines 3156 and 3158): "Pattern may be a regular expression"; no syntax.
* 660.1-G-2: the syntax is not addressed; 4.3.2.4.2.9, "StringAlarm
  Element", p. 4-74: "used to set an alarm against an associated string
  pattern". On matching part of the string, its example in
  4.3.2.4.2.9.4, "defaultAlarmLevel Attribute", p. 4-74, restricts a
  ``StringParameterType`` to "strings that start with 'REDALERT'"
  (``restrictionPattern="^REDALERT"``) and gives it a critical
  ``StringAlarm`` with ``matchPattern="SHIELDS DOWN TO"``, "the critical
  alarm regarding 'SHIELDS DOWN TO'"; that alarm can be raised only if a
  pattern may match part of the string.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 40 in the manual
<tcs-xtce.html#reading-undefined-40>`__.

Differences between XTCE versions that bear on it: `1112-721
<xtce-version-differences.html#v1112-721>`__.

.. _undefined 41:

Undefined 41: How kinds of alarm combine
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An alarm may have static ranges, change ranges, multi-ranges, labels or
patterns, and ``AlarmConditions`` (or a ``CustomAlarm``). Within
``AlarmConditions`` the alarm is the highest level to test true, and within
multi-ranges the most severe range's, but nothing says how the kinds
combine with each other.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), its ``AlarmConditions`` (lines
  5806 and 5808): "the alarm should be the highest level to test true";
  ``NumericAlarmType`` (line 6173) adds ``StaticAlarmRanges``,
  ``ChangeAlarmRanges`` and ``AlarmMultiRanges`` (lines 6180, 6185 and
  6190), all optional; ``AlarmMultiRangesType`` (line 5837): "The most
  severe range level of value within the ranges is the level of the alarm".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmType`` (line 5419; ``AlarmConditions``,
  lines 5427 and 5429), ``NumericAlarmType`` (line 5755) and
  ``AlarmMultiRangesType`` (line 5454).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 75: "the alarm
  should be the highest level to test true".
* XTCE 1.1 schema: the same, ``AlarmType`` (line 3010; ``AlarmConditions``,
  lines 3015 and 3017) and ``NumericAlarmType`` (line 3101).
* 660.1-G-2: 4.3.2.3.6, "AlarmConditions", p. 4-56: "the alarm 'returns' the
  most severe level to test 'true'"; 4.3.2.3.8, "MultiRange", p. 4-62:
  "processed so that the most severe range is the level of the alarm";
  neither across kinds.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 41 in the manual
<tcs-xtce.html#reading-undefined-41>`__.

Differences between XTCE versions that bear on it: `1112-720
<xtce-version-differences.html#v1112-720>`__.

.. _undefined 42:

Undefined 42: Which level a ``CustomAlarm`` raises
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CustomAlarm``'s algorithm returns a boolean, and ``CustomAlarmType`` has
no level attribute, so the level that ``true`` raises is unstated.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CustomAlarmType`` (lines 4720 and 4722): "The
  algorithm is assumed to return a boolean value: true or false"; its
  ``InputAlgorithm`` (lines 4727 and 4729): "Algorithm returns a boolean."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``CustomAlarmType`` (lines 4446 and 4448; its
  ``InputAlgorithm``, lines 4453 and 4455).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 75:
  ``CustomAlarm`` is "An escape for ridiculously complex alarm conditions".
* XTCE 1.1 schema: not addressed; ``AlarmType``'s ``CustomAlarm`` (lines
  3020 and 3022) is an ``InputAlgorithmType``, with no return value stated.
* 660.1-G-2: not addressed; 4.3.2.3.3.4, "CustomAlarm", pp. 4-51 and 4-53.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 42 in the manual
<tcs-xtce.html#reading-undefined-42>`__.

Why no option: the schema has a ``CustomAlarm``'s algorithm return a boolean and
gives no level (XTCE 1.3 schema, ``CustomAlarmType``, lines 4722 and 4729), and
tcs-xtce's hook returns a level, so the application that writes the hook already
chooses the level it means.

Differences between XTCE versions that bear on it: `1112-633
<xtce-version-differences.html#v1112-633>`__.

.. _undefined 43:

Undefined 43: The level of a value outside every ``AlarmMultiRanges`` range
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Values outside every range of ``AlarmMultiRanges`` are "non-normal", but
not which level they are; and a ``Range``'s ``level`` has no default and
isn't required.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmMultiRangesType`` (lines 5835 and 5837) and its
  ``Range`` (lines 5842 and 5844): "Ranges within the value spectrum
  non-specified are non-normal"; ``MultiRangeType``'s ``level`` (line 6165),
  optional, with no default.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmMultiRangesType`` (lines 5452 and 5454;
  ``Range``, lines 5459 and 5461, both spelling it "sprectrum") and
  ``MultiRangeType``'s ``level`` (line 5747).
* XTCE 1.1 specification and schema: not addressed; there is no
  ``AlarmMultiRanges``.
* 660.1-G-2: not addressed; 4.3.2.3.8, "MultiRange", pp. 4-62 and 4-64:
  "the most severe range is the level of the alarm", and ranges "may
  overlap, be of the same level, and so forth".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 43 in the manual
<tcs-xtce.html#reading-undefined-43>`__.

.. _undefined 44:

Undefined 44: ``minViolations`` and ``minConformance`` with several levels
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``minViolations`` and ``minConformance`` count samples to enter and leave
"the alarm state", but nothing says how they apply to a change from one
alarm level to another, nor to contexts, each with its own alarm.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType``'s ``minViolations`` (lines 5817 and 5819):
  "for the alarm to trigger"; ``minConformance`` (lines 5822 and 5824): "to
  leave the alarm state".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``minViolations`` (lines 5439 and 5441) and
  ``minConformance`` (lines 5444 and 5446).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 75: ``minViolations``
  only.
* XTCE 1.1 schema: ``AlarmType``'s ``minViolations`` (lines 3026 and 3028);
  no ``minConformance``.
* 660.1-G-2: 4.3.2.3.3.1, "minViolations", p. 4-49: "before the Parameter
  is in the alarm state"; 4.3.2.3.3.2, "minConformance", p. 4-49: "the
  number of successive non-violations that remove the alarm state".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 44 in the manual
<tcs-xtce.html#reading-undefined-44>`__.

Differences between XTCE versions that bear on it: `1112-622
<xtce-version-differences.html#v1112-622>`__.

.. _undefined 45:

Undefined 45: Static alarm ranges that don't nest
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In the 1.2 and 1.3 schemas, less severe static ranges are a subset of more
severe ones (or the reverse, for ``inside``), but nothing says what ranges
that aren't mean. The 1.1 schema says ranges should not overlap, and that
the most severe applies when they do.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmRangesType`` (lines 5758 and 5760): "either less
  severe ranges are a subset of more severe ranges (outside), or more severe
  ranges are a subset of less severe ranges (inside)".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmRangesType`` (lines 5378 and 5380).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 74: "These ranges
  should not overlap, but if they do, assume the most severe range is to be
  applied."
* XTCE 1.1 schema: the same, ``AlarmRangesType`` (lines 2998 and 3000).
* 660.1-G-2: not addressed; 4.3.2.3.7.2, "StaticAlarmRanges--Fixed Ranges",
  pp. 4-58 and 4-59, gives only nested examples.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 45 in the manual
<tcs-xtce.html#reading-undefined-45>`__.

Differences between XTCE versions that bear on it: `1112-695
<xtce-version-differences.html#v1112-695>`__.

.. _undefined 46:

Undefined 46: Raw values no label lists, in an alarm
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An enumeration's raw values that map to no label are to be an alarm case,
but what that alarm is, is left to the implementation; and
``defaultAlarmLevel`` is for values that no alarm in the list matches,
without saying whether these are among them.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EnumerationAlarmType`` (lines 6077 and 6079):
  "Implementations should implicitly define this as an alarm case, of which
  the manifestation of that is program/implementation specific"; its
  ``defaultAlarmLevel`` (lines 6091 and 6093): "Alarm state name for when no
  enumeration alarms evaluate to true".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EnumerationAlarmType`` (lines 5659 and 5661;
  ``defaultAlarmLevel``, lines 5673 and 5675).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", pp. 75
  and 76: "Alarm conditions for Enumerations", and ``defaultAlarmLevel``
  without annotation.
* XTCE 1.1 schema: not addressed; ``EnumerationAlarmType`` (lines 3057 and
  3059), its ``defaultAlarmLevel`` (line 3078) without annotation.
* 660.1-G-2: 4.3.2.4.3.11.3, "defaultAlarmLevel Attribute", p. 4-80: "the
  alarm level for labels/values not matched in the EnumerationAlarmList",
  not saying whether a raw value with no label is one.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 46 in the manual
<tcs-xtce.html#reading-undefined-46>`__.

Differences between XTCE versions that bear on it: `1112-669
<xtce-version-differences.html#v1112-669>`__.

.. _undefined 47:

Undefined 47: Undefined operations
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The math operators' annotations name conditions, such as division by 0, as
undefined, and say to use bitwise operators only on unsigned operands,
without saying what follows when that happens.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperatorsType`` (line 4973): the appinfo of ``/``
  (lines 4993 and 4996): "An undefined condition exists if x2 is 0", and
  the like for ``%``, ``^`` and other operators (lines 5002 to 5105); the
  appinfo of ``<<`` (lines 5133 and 5136) and the other bitwise operators:
  "Use bitwise operators only on unsigned operands".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``MathOperatorsType`` (line 4677; ``/``, lines
  4697 and 4700; ``<<``, lines 4837 and 4840).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 68:
  ``MathOperatorsType``, "Mathematical operators", without per-operator
  annotations.
* XTCE 1.1 schema: not addressed; ``MathOperatorsType`` (line 2650).
* 660.1-G-2: not addressed; 4.3.7.3, "MathAlgorithm Element", p. 4-158:
  "The various available operands and operations are documented in the
  annotation of the element."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 47 in the manual
<tcs-xtce.html#reading-undefined-47>`__.

.. _undefined 48:

Undefined 48: A computed value for an integer or enumeration
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The example "4 8 /, would result as 0.5" makes the arithmetic floating
point, but nothing says how a result reaches an output parameter of an
integer, enumerated, boolean or other type than a float: whether the
output takes its parameter's type, and if so how a double is rounded,
what a value the type doesn't hold is, and what number is true.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.4, "InputOutputAlgorithm",
  p. 11: an algorithm's outputs "are named ParameterRefs".
* XTCE 1.3 schema: the annotation of ``MathOperationCalibratorType``'s
  operand choice (lines 2849 and 2857) and of
  ``ArgumentMathOperationType``'s (lines 5277 and 5283): "the stack, 4 8 /,
  would result as 0.5"; ``TriggeredMathOperationType``'s
  ``outputParameterRef`` (line 2753), with no conversion stated;
  ``OutputParameterRefType`` (line 2721): its ``parameterName`` names "a
  parameter that will be updated by this algorithm".
  ``MathOperationType`` (line 5312), which the manual names, lacks the
  example.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same example, ``MathOperationCalibratorType`` (lines
  2706 and 2714); ``TriggeredMathOperationType``'s ``outputParameterRef``
  (line 2610).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 69:
  ``MathOperationType``'s ``ValueOperand`` is a ``double``.
* XTCE 1.1 schema: not addressed; ``MathOperationType`` (line 2714), its
  ``ValueOperand`` of type ``double`` (line 2719); ``MathAlgorithmType``'s
  ``outputParameterRef`` (line 1623).
* 660.1-G-2: not addressed; 5.11, "Defining Pseudo-Parameters", p. 5-30:
  "Pseudo-parameters are session parameters (variables) associated with
  an algorithm used to produce them"; p. 5-31 writes its example's result
  to a ``FloatParameterType``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 48 in the manual
<tcs-xtce.html#reading-undefined-48>`__.

.. _undefined 49:

Undefined 49: Comparing floats
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Nothing says at what precision ``==`` compares a float: the schema gives a
comparison's value as an ``xs:double``, converted to the parameter's type
and "truncated" to its size in bits, while the Element Description uses
``xsd:float`` or ``xsd:double`` "depending on the precision".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (lines 4684 and 4686): the value
  "needs to be converted to a type matching the Parameter being compared
  to" and "is truncated to use the least significant bits that match the
  bit size of the Parameter"; its ``value`` (lines 4695 and 4697):
  "float=xs:double".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonType`` (lines 4410 and 4412; its
  ``value``, lines 4421 and 4423).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 63: the same
  annotation of ``ComparisonType``.
* XTCE 1.1 schema: the same, ``ComparisonType`` (lines 2397 and 2399); the
  ``value`` has no annotation.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", p. 3-8: "For
  FloatParameterType, xsd:float or xsd:double is used, depending on the
  precision."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 49 in the manual
<tcs-xtce.html#reading-undefined-49>`__.

.. _undefined 50:

Undefined 50: Ordering enumerations
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Comparisons are on calibrated values, which for an enumeration are labels,
and ``<`` and the like are allowed, but nothing says how labels order; a
label may stand for several raw values.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonOperatorsType`` (line 4671) includes ``<``,
  ``<=``, ``>`` and ``>=``; ``ComparisonType``'s ``value`` (line 4697):
  "enum=xs:string from EnumerationList"; ``EnumerationAlarmType`` (line
  6079): "Enumeration labels may represent several raw/uncalibrated
  values".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonOperatorsType`` (line 4397),
  ``ComparisonType``'s ``value`` (line 4423) and ``EnumerationAlarmType``
  (line 5661).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", pp. 63
  and 64: ``ComparisonOperatorsType``.
* XTCE 1.1 schema: not addressed; ``ComparisonOperatorsType`` (line 2408).
* 660.1-G-2: 3.4.3.2.5, "comparisonOperator Attribute", p. 3-8: "==, <, <=,
  >, >=, and !="; 3.4.3.2.6, "value Attribute", p. 3-9: "for enumerations
  one of the valid labels for the ParameterType is specified"; 4.3.2.4.3.8,
  "MaxValue Attribute", p. 4-79: value and maxValue "form a range associated
  with the label".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 50 in the manual
<tcs-xtce.html#reading-undefined-50>`__.

.. _undefined 56:

Undefined 56: An operand that isn't a number
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The math operators are defined on numbers, and a ``MathOperation`` pushes
"either fixed values or ParameterInstances" as operands, but a parameter
may be of any type, and nothing says what number an enumeration, a
boolean, a time, a string, binary data, an array or an aggregate is. An
absolute time is a point in time, whose number depends on the epoch it is
counted from, and types may have different epochs, or none. A
``ValueOperand`` is a string in the 1.2 and 1.3 schemas, where 1.1 made it
a ``double``, and nothing says which strings are numbers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperatorsType`` (line 4973), its annotation (line
  4975), each operator's annotation giving numbers, such as "addition (x1
  x2 -- x1+x2)"; ``MathOperationType`` (line 5312) and
  ``MathOperationCalibratorType`` (line 2849), their annotations (lines
  5283 and 2857): "operands (either fixed values or ParameterInstances)";
  ``ValueOperand`` (lines 2859 and 5285), ``type="string"``;
  ``ParameterInstanceRefOperand`` (lines 2874 and 5300) and
  ``ArgumentInstanceRefOperand`` (line 5305), references to a parameter or
  argument of any type.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``MathOperatorsType`` (line 4677),
  ``MathOperationCalibratorType`` (line 2706), its ``ValueOperand`` (line
  2716), ``type="string"``, and ``ParameterInstanceRefOperand`` (line
  2731); ``MathOperationType`` (line 4981) extends it.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``MathOperationType`` (line 2714), its annotation (line
  2716): "operands (either fixed values or ParameterInstances)"; its
  ``ValueOperand`` (line 2719) is a ``double``, and its
  ``ParameterInstanceRefOperand`` (line 2729) a reference to a parameter
  of any type.
* 660.1-G-2: not addressed; 4.3.2.2.6.4, "MathOperationCalibrator", p.
  4-44, and 4.3.7.3, "MathAlgorithm Element", p. 4-158: "The various
  available operands and operations are documented in the annotation of
  the element."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 56 in the manual
<tcs-xtce.html#reading-undefined-56>`__.

.. _undefined 69:

Undefined 69: What a ``ParameterSet``'s ``ParameterRef`` includes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ParameterSet`` may hold a ``ParameterRef``, which is "used to
include a Parameter defined in another sub-system in this sub-system",
but nothing says what including it does: whether a name in the
including SpaceSystem then finds the parameter as though it were
declared there, and under which name; whether it is the same parameter
or a copy with values of its own; whether the name may be one a
parameter declared there has; and whether a ``ParameterRef`` may name
another. It may also have no effect on names at all, the parameter
being reachable only by its own path. A document that relies on one
reading may find another parameter of the same name, in an enclosing
SpaceSystem, or none, under another. The Element Description answers
the like question for a ``MetaCommandRef``: the SpaceSystem that holds
one "acts as if" the meta-command were in its ``MetaCommandSet``; it says
nothing of the kind for a ``ParameterRef``, and the answer for one
element is no more than an analogy for the other.

Locations:

* XTCE 1.3 specification: 6.1.2.2, "ParameterSet", p. 9: "The
  sub-element ParameterRef inside of ParameterSet refers to a previously
  defined Parameter definition in another ParameterSet."
* XTCE 1.3 schema: ``ParameterSetType``'s ``ParameterRef`` (lines 5503
  and 5505): "Used to include a Parameter defined in another sub-system
  in this sub-system."
* XTCE 1.2 specification: the same, 6.1.2.2, p. 9.
* XTCE 1.2 schema: the same, lines 5148 and 5150.
* XTCE 1.1 specification: the same, 7.1.2.2, p. 10.
* XTCE 1.1 schema: the same, lines 2864 and 2866.
* 660.1-G-2: 4.3.3.1, "General", p. 4-121: "A ParameterSet may also
  define a ParameterRef, which is used to import a Parameter defined in
  another SpaceSystem into this SpaceSystem ParameterSet."; by analogy
  only, 4.4.5.4.2, "MetaCommandRef Element", p. 4-180: "The SpaceSystem
  containing the MetaCommandRef acts as if the MetaCommand being
  referenced is in the MetaCommandSet."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 69 in the manual
<tcs-xtce.html#reading-undefined-69>`__.

.. _undefined 70:

Undefined 70: A SpaceSystem's alias as a step of a reference path
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A SpaceSystem may have an ``AliasSet``, as other named items may, of
alternate names, each in a ``nameSpace``. A reference path's steps name
SpaceSystems, but nothing says whether a step may be a SpaceSystem's
alias instead of its name, nor, if it may, how its ``nameSpace`` is
written. `contradictory 70`_ is about naming the item at the end of a
reference by an alias; a step of a path is a SpaceSystem's name in the
schemas' annotations, and not addressed.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that "The '/' is used as the SpaceSystem
  separator".
* XTCE 1.3 schema: ``DescriptionType`` (line 4759), the base of a
  SpaceSystem's type, its ``AliasSet`` (line 4769), its annotation (line
  4771): "Used to contain an alias (alternate) name or ID for this
  item"; ``AliasSetType`` (line 4460); ``NameReferenceWithPathType``
  (line 5358), its annotation (line 5360).
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``DescriptionType`` (line 4485), its
  ``AliasSet`` (lines 4495 and 4497); ``AliasSetType`` (line 4191);
  ``NameReferenceType`` (lines 5011 and 5013).
* XTCE 1.1 specification: not addressed; 7.1, p. 5, as in 1.3.
* XTCE 1.1 schema: the same, ``DescriptionType`` (line 2458), its
  ``AliasSet`` (line 2468), without an annotation; ``AliasSetType``
  (line 2320); ``NameReferenceType`` (line 2759).
* 660.1-G-2: 3.4.2.5, "AliasSet Element", p. 3-5, its note, as
  `contradictory 70`_ quotes it: "Aliases are not visible to
  NameReferences", which, if it holds of a path's steps too, makes such
  a step name nothing.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 70 in the manual
<tcs-xtce.html#reading-undefined-70>`__.

.. _undefined 77:

Undefined 77: Comparing a whole array or aggregate
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A comparison's ``parameterRef`` may name an array or an aggregate, and its
value is a string, but the forms given for that string are those of the
scalar types only; nothing says how an array or an aggregate is written to
compare with, nor what ``<`` and the like mean on one. An ``initialValue``
of an array or an aggregate is written in JSON.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (line 4684), its ``value`` (line
  4697): "integer=xs:integer; float=xs:double; string=xs:string;
  boolean=xs:boolean; binary=xs:hexBinary; enum=xs:string from
  EnumerationList; relative time= xs:duration; absolute time=xs:dateTime",
  nothing for an array or an aggregate; ``ComparisonCheckType``'s ``Value``
  (line 4651), the same; a parameter's ``initialValue`` (line 1106):
  "arrays using JSON syntax ... and aggregates using JSON syntax".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonType``'s ``value`` (line 4423)
  and ``ComparisonCheckType``'s ``Value`` (line 4377).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ComparisonCheckType``'s ``Value`` (line 2391):
  "Value is assumed to be of the same type as the comparison Parameter".
* 660.1-G-2: 3.4.3.2.6, "value Attribute", pp. 3-8 and 3-9: the formats
  of numbers, booleans, enumerations and times, nothing for an array or
  an aggregate.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 77 in the manual
<tcs-xtce.html#reading-undefined-77>`__.

.. _undefined 78:

Undefined 78: Ordering booleans, strings and binary data
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``<``, ``<=``, ``>`` and ``>=`` may compare any value, but nothing says
how booleans, strings or binary data are ordered: whether false is
before true, whether text is ordered by its characters or its bytes, and
where binary data that is the start of other binary data stands.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonOperatorsType`` (line 4671), all six
  operators for any comparison; ``ComparisonType``'s ``value`` (line 4697):
  "string=xs:string; boolean=xs:boolean; binary=xs:hexBinary", with no
  order given for them.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonOperatorsType`` (line 4397) and
  ``ComparisonType``'s ``value`` (line 4423).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ComparisonOperatorsType`` (line 2408), all six
  operators.
* 660.1-G-2: 3.4.3.2.5, "comparisonOperator Attribute", p. 3-8: "==, <,
  <=, >, >=, and !=", with no word on the types they apply to.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 78 in the manual
<tcs-xtce.html#reading-undefined-78>`__.

.. _undefined 79:

Undefined 79: Comparing values of different kinds
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Condition`` may compare two parameter instances, and the schema
assumes the second "of the same type as the comparison Parameter", but
nothing says what a comparison of values of different kinds gives, such
as an integer with a string, or a boolean's raw text with its value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonCheckType`` (line 4626), its right hand
  side ``ParameterInstanceRef`` (line 4646): "Parameter is assumed to be of
  the same type as the comparison Parameter"; the same for arguments
  (line 1423).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonCheckType`` (lines 4352 and
  4372), and for arguments (line 1386).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ComparisonCheckType`` (line 2376), its
  ``ParameterInstanceRef``: "Parameter is assumed to be of the same type as
  the comparison Parameter".
* 660.1-G-2: 3.4.3.4.1, "General", pp. 3-10 to 3-12: "Values or other
  parameters may be used on both sides of the comparison operator", and
  3.4.3.4.2, "Condition Element", p. 3-12, nothing on their types.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 79 in the manual
<tcs-xtce.html#reading-undefined-79>`__.

.. _undefined 82:

Undefined 82: An alarm in an array that reads an element of the array
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The alarm of a value in an array, an element or a member of one, is
evaluated for each element. Its ``ContextMatch``, ``AlarmConditions`` or
``CustomAlarm`` input may name an element of that same array by index,
such as ``Recs[1].Id`` for the alarm of ``Recs[].Temp``. Nothing says
whether that means the element at that index in every case, or one taken
relative to the element whose value is judged, nor what it reads when
that element comes after the value in the packet and isn't yet decoded.

Locations:

* XTCE 1.3 specification: 6.1, "The Root Object - The SpaceSystem", p.
  5: "The square brackets are reserved for array indexes", with nothing
  on an index read from inside the array.
* XTCE 1.3 schema: ``ParameterRefType`` (line 1170), its annotation
  (line 1172): "To reference an individual member of an array use the
  zero based bracket notation"; ``ParameterInstanceRefType`` (lines 1033
  and 1035): "a 0 value for count means use the current value of the
  parameter or the first value in a container"; ``AlarmType`` (line
  5799), its ``AlarmConditions`` (line 5806), nothing on alarms of array
  elements.
* XTCE 1.2 specification: the same, 6.1, p. 5.
* XTCE 1.2 schema: the same, ``ParameterRefType`` (lines 1133 and 1135),
  ``ParameterInstanceRefType`` (line 996), ``AlarmType`` (line 5419).
* XTCE 1.1 specification: the same, 7.1, "The Root Object - The
  SpaceSystem", p. 5.
* XTCE 1.1 schema: the same, ``ParameterRefType`` (lines 685 and 687),
  ``ParameterInstanceRefType`` (line 674).
* 660.1-G-2: 3.3.3.2, "ParameterInstanceReference Syntax Rules", p. 3-3:
  "The Array Cell Reference is typical array square bracket ('[ ]')
  notation", with nothing on a reference from inside the array; 3.4.4,
  "ParameterInstanceReferences", p. 3-18: "An instance of zero means the
  last decommutated value of the named Parameter".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 82 in the manual
<tcs-xtce.html#reading-undefined-82>`__.

.. _undefined 83:

Undefined 83: A checksum field split into segments
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An error check names the parameter that holds its value, and the field
may be split into ``ParameterSegmentRefEntry`` segments, each a part of
the value in its own place in the container. A check with
``reference="start"`` covers bits up to its field (`undefined 25`_), but
with segments the field has several places: nothing says which of them
the covered bits run up to, nor whether segments among the covered bits
are covered too, nor when such a value is computed and written. It is
kin to undefined 25, the bits a check covers.

Locations:

* XTCE 1.3 specification: 6.1.2.3, "ContainerSet", p. 9: an entry list
  holds "raw parameters, parameter segments, stream segments, other
  containers, or container segments", with nothing on a check field so
  split.
* XTCE 1.3 schema: ``ParameterSegmentRefEntryType`` (lines 629 and 631):
  "the entire parameter value must be assembled from other parameter
  segments"; the ``parameterRef`` of ``ChecksumType`` (lines 2541 and
  2543): "Reference to the parameter that contains the value of this
  computed checksum", and of ``CRCType`` (line 3970), ``ParityType``
  (line 4216) and ``XORType`` (line 5718), with nothing on a field in
  segments.
* XTCE 1.2 specification: the same, 6.1.2.3, p. 9.
* XTCE 1.2 schema: ``ParameterSegmentRefEntryType`` (lines 592 and 594),
  the same text; ``ChecksumType`` (line 2378), ``CRCType`` (line 3730)
  and ``ParityType`` (line 3961) have no ``parameterRef``.
* XTCE 1.1 specification: the same, 7.1.2.3, "ContainerSet", p. 10.
* XTCE 1.1 schema: ``ParameterSegmentRefEntryType`` (lines 478 and 480),
  the same text; ``ErrorDetectCorrectType`` (line 2496) names no field.
* 660.1-G-2: 4.3.4.8.4, "ParameterSegmentRefEntry", pp. 4-141 and 4-142:
  "The segmented version of ParameterRefEntry is used to define the
  segment's width", with nothing on a check field; 4.3.2.2.5.3,
  "ErrorDetectCorrect Element", p. 4-25: the parity runs "to the last bit
  of the item, not including the parity bit itself".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 83 in the manual
<tcs-xtce.html#reading-undefined-83>`__.

.. _undefined 84:

Undefined 84: A stream fed from two places
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A stream takes its bytes from the stream its ``StreamRef`` names, or from
a ``CustomStream`` whose ``decodedStreamRef`` names it, and a
``CustomStream`` from the stream its ``encodedStreamRef`` names. Nothing
stops two of these from naming one stream: a ``FixedFrameStream`` or
``VariableFrameStream`` with a ``StreamRef`` that a ``CustomStream`` also
decodes into, two ``CustomStream`` elements decoding into one stream, or a
``CustomStream`` that reads one stream and that another decodes into.
Nothing says how the bytes of the two sources would combine: in turn,
frame by frame, or in some other order.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.5, "StreamSet", p. 10,
  describes the kinds of stream, not how they connect.
* XTCE 1.3 schema: ``CustomStreamType`` (line 2941), its
  ``encodedStreamRef`` and ``decodedStreamRef`` (lines 2956 and 2957),
  and the ``StreamRef`` of ``FrameStreamType`` (line 2989), "a reference
  to a connecting stream - say a custom stream", with nothing on a
  stream that two of them name.
* XTCE 1.2 specification: the same, 6.1.2.5, p. 10.
* XTCE 1.2 schema: the same, ``encodedStreamRef`` and
  ``decodedStreamRef`` (lines 2813 and 2814), ``StreamRef`` (line 2846).
* XTCE 1.1 specification: the same, 7.1.2.5, "StreamSet", p. 12.
* XTCE 1.1 schema: the same, ``StreamRef`` (line 1679),
  ``encodedStreamRef`` and ``decodedStreamRef`` (lines 1791 and 1792).
* 660.1-G-2: not addressed; 4.3.6, "STREAMSET", p. 4-156, shows a stream
  with a ``ServiceRef``, nothing on streams that connect.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 84 in the manual
<tcs-xtce.html#reading-undefined-84>`__.

.. _undefined 87:

Undefined 87: The repeats of a segment entry with an order
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A segment entry's ``order`` attribute says which part of the value,
container or stream the segment is, and its ``RepeatEntry`` repeats the
entry. Nothing says which parts the repeats of an entry with an ``order``
are: each a part of its own, numbered up from the ``order``, or all the
same part, which then holds them one after another, nor whether the
other entries' orders leave room for them.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterSegmentRefEntryType`` (line 629), its
  annotation (line 631), "if this is not the case the order of this
  parameter segment may be supplied with the order attribute where the
  first segment order="0"", and its ``order`` (line 636); the same for
  ``ContainerSegmentRefEntryType`` (lines 506, 508 and 513) and
  ``StreamSegmentEntryType`` (lines 754, 756 and 761);
  ``SequenceEntryType`` (line 672), its ``RepeatEntry`` (line 682);
  ``RepeatType`` (line 5549), "how an Entry is identically repeated".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterSegmentRefEntryType`` (line 592),
  ``SequenceEntryType`` (line 635), ``RepeatEntry`` (line 645),
  ``RepeatType`` (line 5194).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, ``ParameterSegmentRefEntryType`` (line 478),
  ``SequenceEntryType`` (line 356), ``RepeatEntry`` (line 385),
  ``RepeatType`` (line 2913).
* 660.1-G-2: 4.3.4.8.6, "ContainerSegmentRefEntry", p. 4-143, and
  4.3.4.8.7, "StreamSegmentRefEntry", p. 4-144: the ``order`` attribute
  "is optional and is used to mark the order of the segments"; 4.3.4.8.4,
  "ParameterSegmentRefEntry", p. 4-141, says nothing of it;
  4.3.4.8.10.3, "RepeatEntry", pp. 4-147 and 4-148, nothing of segments.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 87 in the manual
<tcs-xtce.html#reading-undefined-87>`__.

.. _undefined 85:

Undefined 85: An algorithm's input decoded after the algorithm runs
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The ``InputSet`` of an algorithm that works on the bytes of a packet or a
stream may name a parameter: a ``Checksum``'s ``InputAlgorithm``, a
type's or a container's ``FromBinaryTransformAlgorithm`` and
``ToBinaryTransformAlgorithm``, an ``AutoInvert``'s ``InvertAlgorithm``
and a ``CustomStream``'s ``DecodingAlgorithm``. Such an algorithm runs
at a set point: a transform as the bytes it transforms are decoded, and
a stream's algorithms before the packets the stream carries are. A
``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` is such an
input too: the calibrator runs as the value it calibrates is decoded. A
parameter decoded after that point, later in the packet or in a packet
the stream carries, has no value yet when the algorithm runs, and
nothing says what the input is then: an earlier packet's value, none, or
a refusal.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.3, "InputAlgorithm",
  p. 11: "These inputs may be named Parameter Instances or constants",
  nothing on when they are read.
* XTCE 1.3 schema: ``InputAlgorithmType`` (line 2586), its ``InputSet``
  (line 2593): "the list of parameters that should be made available as
  input arguments to the algorithm"; used by ``ChecksumType``'s
  ``InputAlgorithm`` (line 2493), the ``FromBinaryTransformAlgorithm``
  and ``ToBinaryTransformAlgorithm`` of a parameter type's encoding
  (lines 3868 and 3873) and of a container (lines 3907 and 3912), an
  ``AutoInvert``'s ``InvertAlgorithm`` (line 2937), and a
  ``CustomStream``'s ``DecodingAlgorithm`` (line 2950), with nothing on
  an input decoded after the algorithm runs; ``MathOperationCalibratorType``
  (line 2849), its ``ParameterInstanceRefOperand`` (lines 2874 and 2876),
  "the last received/assigned value of any Parameter", with nothing on
  one decoded after the value calibrated.
* XTCE 1.2 specification: the same, 6.1.2.6.3, "InputAlgorithm", p. 11.
* XTCE 1.2 schema: the same, ``InputAlgorithmType`` (line 2451), its
  ``InputSet`` (line 2458); ``InputAlgorithm`` (line 2383), transforms
  (lines 3707 and 3712), ``InvertAlgorithm`` (line 2794),
  ``DecodingAlgorithm`` (line 2807).
* XTCE 1.1 specification: the same, 7.1.2.6.3, "InputAlgorithm", p. 13.
* XTCE 1.1 schema: the same, ``InputAlgorithmType`` (line 1484), its
  ``InputSet`` (line 1491); transforms (lines 2290 and 2295),
  ``DecodingAlgorithm`` (line 1785), ``InvertAlgorithm`` (line 1850).
* 660.1-G-2: not addressed; 3.4.3.5, pp. 3-13 to 3-15, 4.3.2.2.5.8.2,
  p. 4-37, and 4.3.2.4.5.3.3, p. 4-90, describe the inputs, not when
  they are read.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 85 in the manual
<tcs-xtce.html#reading-undefined-85>`__.

.. _undefined 86:

Undefined 86: A SpaceSystem named by its own name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A reference to a SpaceSystem, such as a ``spaceSystemAtRisk`` or a
``scopeToSpaceSystem``, may be its name alone, an unqualified reference,
which is looked up as an item of the SpaceSystem it is in, then of each
SpaceSystem "in the SpaceSystem tree above it". A SpaceSystem is an item
of the one it is in, so a SpaceSystem other than the root is found by its
name from inside itself or below it. Nothing says whether the
SpaceSystems searched count themselves as nodes of the tree: if they do,
the root SpaceSystem ``T`` is found as ``T`` from inside itself or below
it; if not, only ``/T`` names it, as no SpaceSystem has it as an item.
Under a reading that searches the local SpaceSystem alone
(`contradictory 29`_), the same question asks whether that SpaceSystem
is found by its own name. It asks it of a relative path's first step
too: inside the root ``T``, whether ``T/P`` names ``/T/P``.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that "The '/' is used as the SpaceSystem
  separator".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358), its
  annotation (line 5360): "The unqualified form refers to an item in the
  SpaceSystem the reference is used in"; ``spaceSystemAtRisk`` (line
  2120) and ``scopeToSpaceSystem`` (line 2232), of that type.
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (lines 5011 and
  5013); ``spaceSystemAtRisk`` (line 2056), ``scopeToSpaceSystem`` (line
  2168).
* XTCE 1.1 specification: not addressed; 7.1, p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (lines 2759 and 2761), "in
  progressively higher SpaceSystems"; ``spaceSystemAtRisk`` (line
  1402), ``scopeToSpaceSystem`` (line 1069).
* 660.1-G-2: 3.3.1, "General", a), p. 3-2: "Unqualified NameReferences
  refer first to an item in the local SpaceSystem. If the name does not
  exist, then all SpaceSystems in the SpaceSystem tree above it will be
  searched to find a match."; 4.4.5.3.3.2, "spaceSystemAtRisk
  Attribute", p. 4-172: "the NameReference of the SpaceSystem within the
  document that will be affected by this command"; 4.4.5.3.5.2,
  "scopeToSpaceSystem Attribute", p. 4-173: "It is given as a
  NameReference."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 86 in the manual
<tcs-xtce.html#reading-undefined-86>`__.

.. _undefined 88:

Undefined 88: A checksum field as an algorithm's input
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The ``InputSet`` of a ``Checksum``'s ``InputAlgorithm``, or of a type's
or a container's ``FromBinaryTransformAlgorithm`` and
``ToBinaryTransformAlgorithm``, may name a checksum field of the packet:
the parameter a ``Checksum``, ``CRC``, ``Parity`` or ``XOR`` puts its
check in. Decoding has the field's value, as received, when the
algorithm runs; encoding computes it only once the packet is written,
after the algorithm has run. Nothing says whether the input is the
checksum received or the one about to be computed, nor what it is when
encoding.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.3, "InputAlgorithm",
  p. 11: "These inputs may be named Parameter Instances or constants",
  nothing on a checksum field.
* XTCE 1.3 schema: ``InputAlgorithmType`` (line 2586), its ``InputSet``
  (line 2593): "the list of parameters that should be made available as
  input arguments to the algorithm"; ``ChecksumType``'s
  ``InputAlgorithm`` (lines 2493 and 2495), "Assumed to return the
  computed checksum", and its ``parameterRef`` (lines 2541 and 2543),
  "the parameter that contains the value of this computed checksum ...
  verify (telemetry) or create (telecommand)"; the transforms of a
  parameter type's encoding (lines 3868 and 3873) and of a container
  (lines 3907 and 3912), with nothing on a checksum field as an input.
* XTCE 1.2 specification: the same, 6.1.2.6.3, "InputAlgorithm", p. 11.
* XTCE 1.2 schema: the same, ``InputAlgorithmType`` (line 2451), its
  ``InputSet`` (line 2458); ``ChecksumType`` (line 2378), its
  ``InputAlgorithm`` (lines 2383 and 2385), "Assumed to return the
  computed checksum", without a ``parameterRef``; transforms (lines 3707
  and 3712).
* XTCE 1.1 specification: the same, 7.1.2.6.3, "InputAlgorithm", p. 13.
* XTCE 1.1 schema: the same, ``InputAlgorithmType`` (line 1484), its
  ``InputSet`` (line 1491); transforms (lines 2290 and 2295).
* 660.1-G-2: not addressed; 9.3.2.2, "The Parameters", p. 9-6: "The
  CheckSum is calculated by the system and inserted into the
  EntryList", nothing on it as an input.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 88 in the manual
<tcs-xtce.html#reading-undefined-88>`__.

.. _undefined 89:

Undefined 89: A context's run of alarm samples while another context applies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Under one reading of `contradictory 83`_, each alarm definition, the
``DefaultAlarm`` and each ``ContextAlarm``, counts only the samples it
judges, against its own ``minViolations`` and ``minConformance``. A
definition judges a sample only while its context applies: a
``ContextAlarm`` while its ``ContextMatch`` selects it, the
``DefaultAlarm`` while no ``ContextAlarm`` is selected. Nothing says
what becomes of a definition's run of successive samples while another
definition judges them: whether it pauses, keeping its count and going
on from it when its context applies again, or starts again from zero
each time its context applies again. The two differ only where an alarm
has more than one definition and one of them has ``minViolations`` or
``minConformance`` above 1; where a definition's counts are all 1, its
run is never longer than one sample.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), ``minViolations`` (line
  5817), annotation (line 5819): "The number of successive instances
  that meet the alarm conditions for the alarm to trigger. The default
  is 1."; ``minConformance`` (line 5822), annotation (line 5824): "the
  number of successive instances that do not meet the alarm conditions
  to leave the alarm state"; ``NumericContextAlarmListType`` (line
  1021), annotation (line 1023): "Process the contexts in list order.";
  ``NumericContextAlarmType`` (line 6199), annotation (line 6201): "that
  when evaluates to true, enables the use of this alarm definition";
  nothing on a run while another context applies.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmType`` (line 5419),
  ``minViolations`` (line 5439), ``minConformance`` (line 5444),
  ``NumericContextAlarmListType`` (line 984),
  ``NumericContextAlarmType`` (line 5781).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``AlarmType`` (line 3010), ``minViolations`` (line
  3026): "Number of successive instances that meet the alarm conditions
  for the Alarm to trigger."; no ``minConformance``;
  ``NumericContextAlarmType`` (line 3089), annotation (line 3091):
  "Context alarms are applied when the ContextMatch is true."
* 660.1-G-2: not addressed; 4.3.2.3.3.1, "minViolations", p. 4-49: "The
  minViolations attribute is simply the number of successive violations
  that must occur before the Parameter is in the alarm state.";
  4.3.2.3.4, "ContextAlarmList", p. 4-53: "Finally if none of them are
  active or in the alarm state, the default alarm should be considered
  next.", nothing on a run while another context applies.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 89 in the manual
<tcs-xtce.html#reading-undefined-89>`__.

.. _undefined 90:

Undefined 90: What a negative ``instance`` refers to
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ParameterInstanceRef``'s ``instance`` counts from instance 0, which
is itself read two ways (`contradictory 28`_). The schema says only that
"a negative value for count is backward in time", and the Element
Description that negative instances "reference recorded values in the
past". Nothing says what a recorded value is: an earlier value of the
parameter in the same packet, which is all a codec has while it decodes
one, or one received before, in an earlier packet, which needs the
parameter's past values kept. Nor does anything say where the count
starts: -1 may be the value before the latest one decoded, or the value
before instance 0, which differ where instance 0 is the first value in
the packet. Nor does anything say what it is while a
container is being identified, before the packet's values are known. A
positive ``instance``, "forward in time", is a value yet to come; the
Element Description says it "can be specified ... but this is not
recommended". OpenC3 COSMOS 7.6.0 doesn't read ``instance`` at all.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (line 1033), its
  annotation (line 1035): "A positive value for instance is forward in
  time, a negative value for count is backward in time"; ``instance``
  (line 1039).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 996 and 998), ``instance`` (line 1002).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 674 and 676), ``instance`` (line 680).
* 660.1-G-2: 3.4.4, "ParameterInstanceReferences", p. 3-18: "Negative
  instances reference recorded values in the past (back in time)" and
  "Positive instances can be specified (representing recorded values
  forward in time), but this is not recommended."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 90 in the manual
<tcs-xtce.html#reading-undefined-90>`__.

.. _undefined 91:

Undefined 91: A relative path not found from its own SpaceSystem
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A relative path, a reference with a ``/`` that doesn't start with one,
such as ``Bus/Voltage``, is a path of SpaceSystem names from the
SpaceSystem the reference is in. Where it names nothing from there,
nothing normative says whether it is looked for from each enclosing
SpaceSystem in turn, as the Element Description and the XTCE 1.1 schema
have an unqualified name looked for (`contradictory 29`_). The schemas
say only that the path's characters have a meaning similar to a file
system's, and that every reference must name something. The Element
Description says "a qualified NameReference refers to an item
specifically pointed to by the path", which reads as the path from the
reference's own SpaceSystem alone; but it is an informative report, and
says too that its rules "differ in some aspects to file paths". Yamcs
looks for such a path from each enclosing SpaceSystem in turn, nearest
first, up to the top of the tree. The readings differ only on a path
that names nothing from its own SpaceSystem and something from one that
encloses it. A path that starts with ``.`` or ``..`` is not in question:
its first step names the SpaceSystem the reference is in or the one
above it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that the '/' "is used as the SpaceSystem
  separator (Unix and HTTP style)".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358) and
  ``ExpandedNameReferenceWithPathType`` (line 5366), their annotations
  (lines 5360 and 5368): "The path portion is similar to the directory
  path used in file system names and the path characters have similar
  meaning (e.g., SimpleSat/Bus/EPDS/BatteryOne/Voltage). There are three
  overall forms for name references:  absolute path, relative path and
  just the name." and "All name references must resolve to a named item
  (i.e. no dangling name references)."; nothing on where a relative path
  is looked for from.
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (line 5011), its
  annotation (line 5013), with "It is illegal for a name reference to
  point to no item" for the last.
* XTCE 1.1 specification: not addressed; 7.1, "The Root Object - The
  SpaceSystem", p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (line 2759), its annotation
  (line 2761): "The use of an unqualified name will search for an item in
  the current SpaceSystem first, then if none is found, in progressively
  higher SpaceSystems."; nothing on a relative path.
* 660.1-G-2: 3.3.1, "General", p. 3-2: "The rules governing
  NameReferences are as follows and differ in some aspects to file
  paths", and "If a NameReference consists of the name of the item and a
  path, it is a qualified NameReference; a qualified NameReference refers
  to an item specifically pointed to by the path. The path is formed
  using SpaceSystem names and some optional reserved special characters.
  The path form may be relative or absolute."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 91 in the manual
<tcs-xtce.html#reading-undefined-91>`__.

.. _undefined 100:

Undefined 100: An algorithm's output as a raw or an engineering value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter whose type has a calibrator has two values: the raw value,
which its encoding holds, and the engineering value the calibrator makes
of it. An enumerated parameter has two as well: the raw value, an
integer, and the label that lists it. An algorithm's inputs say which
they take, by ``useCalibratedValue``. Its outputs say nothing of the
kind: nothing says whether the value an algorithm computes for an output
parameter is that parameter's raw value, which its calibrator then makes
the engineering value, or its engineering value itself. The two readings
give different values wherever the output parameter's type has a
calibrator, and, where the output is made a value of an enumerated type
(`undefined 48`_), give a label under the one and nothing under the
other, as no number is a label. Where the raw and engineering values
are the same, as for a type without a calibrator, they agree.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.4,
  "InputOutputAlgorithm", p. 11, says only that an algorithm's outputs
  are named parameter references.
* XTCE 1.3 schema: ``OutputParameterRefType`` (line 2719), which names
  the parameter an algorithm updates and has no attribute saying which
  of its values; ``TriggeredMathOperationType``'s ``outputParameterRef``
  (line 2753), likewise; against them, ``ParameterInstanceRefType``'s
  ``useCalibratedValue`` (line 1040), which an input
  (``InputParameterInstanceRefType``, line 2637) has; the
  ``DefaultCalibrator`` of ``IntegerDataEncodingType`` and
  ``FloatDataEncodingType`` (lines 4146 and 4053), whose annotations
  have a calibrator take the raw value to the engineering value; and
  ``ValueEnumerationType``'s ``value`` (line 5683), annotated as the raw
  value a label is associated with.
* XTCE 1.2 specification: not addressed; 6.1.2.6.4, p. 11, as in 1.3.
* XTCE 1.2 schema: the same: ``OutputParameterRefType`` (line 2576),
  ``TriggeredMathOperationType``'s ``outputParameterRef`` (line 2610),
  ``ParameterInstanceRefType``'s ``useCalibratedValue`` (line 1003),
  ``InputParameterInstanceRefType`` (line 2502), the
  ``DefaultCalibrator``\ s (lines 3910 and 3817), and
  ``ValueEnumerationType``'s ``value`` (line 5323).
* XTCE 1.1 specification: not addressed; 7.1.2.6.4,
  "InputOutputAlgorithm", p. 13, as in 1.3.
* XTCE 1.1 schema: ``InputOutputAlgorithmType``'s ``OutputParameterRef``
  (line 1532) and ``MathAlgorithmType``'s ``outputParameterRef`` (line
  1623), neither saying which value; ``ParameterInstanceRefType``'s
  ``useCalibratedValue`` (line 681); the ``DefaultCalibrator``\ s (lines
  2175 and 2210), without annotations; and ``ValueEnumerationType``'s
  ``value`` (line 2969), not said to be raw or engineering.
* 660.1-G-2: not addressed; 5.11, "Defining Pseudo-Parameters", pp.
  5-30 and 5-31, whose example writes an algorithm's result to a float
  parameter whose type has no encoding, and so no calibrator.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 100 in the manual
<tcs-xtce.html#reading-undefined-100>`__.

.. _undefined 101:

Undefined 101: The first name of an absolute path
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A reference may be an absolute path, one that starts with ``/``, such
as ``/Sat/Bus/Voltage``, and XTCE says paths work "Unix-like", but
nothing says where an absolute path starts. Its first name may be the
name of the root SpaceSystem, the document's top element, so that
``/Sat/Bus/Voltage`` is ``Voltage`` in ``Bus`` within the root ``Sat``;
or ``/`` may itself stand for the root, as ``/`` is the top directory in
a Unix file system, so that the first name is that of a SpaceSystem
within the root, and the same path is ``Voltage`` in ``Bus`` within
``Sat`` within the root. Every absolute path that names something under
one reading names something else, or nothing, under the other. The
examples in the schema's annotations are relative paths, and the
Element Description has none that starts with ``/``.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5: the '/' "is used as the SpaceSystem separator
  (Unix and HTTP style)".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358), its
  annotation (line 5360): paths have "similar meaning" to file system
  paths, with "three overall forms for name references:  absolute path,
  relative path and just the name"; nothing on where an absolute path
  starts.
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (line 5011), its
  annotation (line 5013).
* XTCE 1.1 specification: not addressed; 7.1, p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (line 2759), its annotation
  (line 2761): "a Unix 'like' name referencing mechanism across the
  SpaceSystem Tree (e.g., SimpleSat/Bus/EPDS/BatteryOne/Voltage)"; no
  absolute path.
* 660.1-G-2: 3.3.1, "General", p. 3-2: "The path form may be relative or
  absolute."; 3.3.3.1, "General", p. 3-3: "'/', '.', and '..' are used to
  navigate through the hierarchy"; nothing on where an absolute path
  starts.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 101 in the manual
<tcs-xtce.html#reading-undefined-101>`__.

.. _undefined 103:

Undefined 103: Two inputs of one ``InputSet`` with one name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm's ``InputSet`` lists what the algorithm is given:
parameters, each by an ``InputParameterInstanceRef`` with an optional
``inputName``; in a command, arguments, each by an
``InputArgumentInstanceRef``, which has no name of its own; and
``Constant``\ s, each with a ``constantName``. Nothing says that the
names of one ``InputSet``'s inputs must differ, nor what an input
without an ``inputName`` is called. An implementation that hands an
algorithm its inputs by name must call such an input something, and the
name of what it reads, the last part of its reference, is the natural
choice; then ``A/Temp`` and ``B/Temp``, or a parameter and an argument
both called ``Temp``, have one name, as may a ``Constant`` and either.
The schema has no constraint that would refuse two inputs of one name,
and an algorithm given two can't tell which is which.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.3, "InputAlgorithm",
  p. 11, says only that the inputs "may be named Parameter Instances or
  constants".
* XTCE 1.3 schema: ``InputSetType`` (line 2647) and
  ``ArgumentInputSetType`` (line 1525), lists of inputs with no
  constraint on their names; ``InputParameterInstanceRefType`` (line
  2637), whose annotation calls ``inputName`` an optional "friendly"
  name; ``ConstantType`` (line 2547), whose ``constantName`` is the name
  the algorithm reads the value by; and ``ArgumentInstanceRefType``
  (line 1547), with no name attribute besides ``argumentRef``.
* XTCE 1.2 specification: the same, 6.1.2.6.3, "InputAlgorithm", p. 11.
* XTCE 1.2 schema: the same: ``InputSetType`` (line 2512),
  ``ArgumentInputSetType`` (line 1483),
  ``InputParameterInstanceRefType`` (line 2502), ``ConstantType`` (line
  2420) and ``ArgumentInstanceRefType`` (line 1500).
* XTCE 1.1 specification: not addressed; 7.1.2.6.3, "InputAlgorithm",
  p. 13, as in 1.3.
* XTCE 1.1 schema: ``InputAlgorithmType``'s ``InputSet`` (line 1491),
  whose ``ParameterInstanceRef`` has an optional ``inputName`` (line
  1501) and whose ``Constant`` has a ``constantName`` (line 1511); there
  are no argument inputs.
* 660.1-G-2: not addressed; 3.4.3.5, "CustomAlgorithm Element", p.
  3-14, says only that the element "includes a list of parameters and
  constants".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 103 in the manual
<tcs-xtce.html#reading-undefined-103>`__.

.. _undefined 119:

Undefined 119: What a false ``ValidityCondition`` does
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter's ``ValidityCondition`` must hold for the parameter to be
valid, and while it doesn't, the Element Description calls the values
invalid. Neither says what an invalid value does to anything else: to
its own alarm, which may still be evaluated or may have no level, and
be counted towards ``minViolations`` or not; or to the algorithms and
conditions that read it, which may use it as usual or see it as absent.

Seeing it as absent raises two more open points. One is where: in the
conditions evaluated once the packet is decoded (algorithms, alarm
contexts, other parameters' validity), and perhaps in a context
calibrator's match as well. The other is what an algorithm given an
absent input does: run without it, or not run. A reading that also
withholds the value from what shapes decoding (``IncludeCondition``,
``RestrictionCriteria``, dynamic sizes and repeat counts) is not
reasonable: the layout would then depend on a validity that may be
settled only by values later in the same packet, so the result would
depend on an order of evaluation that XTCE never defines.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterPropertiesType`` (line 1044), its
  ``ValidityCondition`` (line 1054), annotation (line 1056): "Optional
  condition that must be true for this Parameter to be valid."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``ParameterPropertiesType`` (line 1007),
  its ``ValidityCondition`` (line 1017).
* XTCE 1.1 specification: not addressed; its schema text, pp. 31 and
  32, reprints the element.
* XTCE 1.1 schema: ``ParameterPropertiesType`` (line 594), its
  ``ValidityCondition`` (line 604), with the same annotation.
* 660.1-G-2: 4.3.3.10, "ValidityCondition Element", p. 4-128: while the
  condition doesn't hold, the second parameter's values "are invalid",
  nothing on what follows.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 119 in the manual
<tcs-xtce.html#reading-undefined-119>`__.

.. _undefined 127:

Undefined 127: A ``CustomAlgorithm`` without a ``TriggerSet``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CustomAlgorithm``'s ``TriggerSet`` is optional, while a
``MathAlgorithm``'s ``MathOperation`` must have one. Triggers are what
start an algorithm, and nothing says when one without any runs: never,
unless something outside the document asks for it, or on each update of
one of its inputs, as though every input were a trigger. The two differ
wherever a packet holds an input of such an algorithm.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers are used to "fire" the algorithm, periodically or on
  a new parameter or container instance; nothing on an algorithm with
  none.
* XTCE 1.3 schema: ``InputOutputTriggerAlgorithmType`` (line 2615),
  whose ``TriggerSet`` is optional (line 2622);
  ``TriggeredMathOperationType`` (line 2747), whose ``TriggerSet`` is
  required (line 2751).
* XTCE 1.2 specification: 6.1.2.6.5, p. 11, the same.
* XTCE 1.2 schema: the same, lines 2480 and 2487, and 2604 and 2608.
* XTCE 1.1 specification: 7.1.2.6.5, p. 13, the same.
* XTCE 1.1 schema: ``InputOutputTriggerAlgorithmType`` (line 1552), its
  optional ``TriggerSet`` (line 1559); a ``MathAlgorithm``'s required
  one (line 1621).
* 660.1-G-2: 4.3.7.2, "CustomAlgorithm Element", p. 4-157, refers to
  3.4.3.5 only; the one example with a trigger, 5.11, "Defining
  Pseudo-Parameters", p. 5-31, gives a ``MathOperation`` an
  ``OnParameterUpdateTrigger``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 127 in the manual
<tcs-xtce.html#reading-undefined-127>`__.

.. _undefined 128:

Undefined 128: What a ``triggerRate`` does to a firing beyond it
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``TriggerSet``'s ``triggerRate`` is a maximum rate, by default once a
second, that keeps triggers from running an algorithm too often. Nothing
says what becomes of a trigger that fires sooner than the rate allows:
it may be dropped, or the algorithm may run once when the interval
ends, with the inputs as they are then. Its unit is less settled than
XTCE 1.3 makes it: XTCE 1.1 limits firing "to a 1/rate basis", which
reads as once in so many seconds.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``TriggerSetType`` (line 2757), its ``triggerRate``
  (lines 2783 and 2785), "a maximum rate that constrains how quickly
  this trigger may evaluate the algorithm", once a second by default, 0
  for no maximum.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2614, 2640 and 2642.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TriggerSetType`` (line 1632), whose annotation
  (line 1634) says triggers may "have a rate that limits their firing
  to a 1/rate basis"; ``triggerRate`` (line 1657), 1 by default.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

What tcs-xtce plans: `undefined 128 in the manual
<tcs-xtce.html#planned-undefined-128>`__.

.. _undefined 129:

Undefined 129: A parameter read before any value of it has come
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Several things read a parameter's value at a moment of their own, not
when a packet holding it arrives: an algorithm's inputs, when another
trigger runs it, a periodic trigger above all, which may fire before any
input has come; the condition of a ``TransmissionConstraint`` or of a
``ContextSignificance``, when a command is about to be sent; and the
time a ``TimeAssociation`` names, when a value is to be time-tagged.
Nothing says what they do when the parameter has had no value yet and
has no ``initialValue`` to start with (`undefined 37`_ makes that its
starting value where there is one). An algorithm or a condition may
not be evaluated until a value exists; a condition may be taken as
false or as true; or what reads it may wait for a value, a constraint
holding the command until one comes or its ``timeOut`` ends.
`undefined 34`_ is a different case: a value a packet leaves out.

A value withheld because its ``ValidityCondition`` doesn't hold, as
`undefined 119`_ allows, is a value that isn't there too: another
parameter's ``AlarmConditions`` or ``CustomAlarm``, or a custom
criterion, given one raises the same question.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``InputParameterInstanceRefType`` (line 2637), an
  input with no word on a value not yet received;
  ``TransmissionConstraintType`` (line 2365); ``ContextSignificanceType``
  (line 2175) and its ``ContextMatch`` (line 2180);
  ``TimeAssociationType`` (line 1273).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2502, 2298, 2111 and 2116, and 1236.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TimeAssociationType`` (line 654); the same for the
  rest.
* 660.1-G-2: 4.4.5.3.2, "TransmissionConstraintList Element", p.
  4-171: a constraint checks that a command may be sent "in the current
  operating mode", and its ``timeOut`` is how long it is valid;
  4.4.5.3.4, "ContextSignificanceList Element", p. 4-172; 4.3.3.12,
  "TimeAssociation Element", p. 4-130. None says what a value not yet
  received does.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 129 in the manual
<tcs-xtce.html#reading-undefined-129>`__.

.. _undefined 130:

Undefined 130: Algorithms whose outputs trigger each other in a loop
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm's output is a parameter, and an
``OnParameterUpdateTrigger`` on that parameter starts another
algorithm, whose output may start a third, and so on, back to the
first. Nothing forbids such a loop, and nothing says how often its
algorithms run: without a bound they never stop. Each may run at most
once for each update from outside the loop, or the loop may be taken as
wrong.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers fire on "a new parameter or container instance"; not
  addressed otherwise.
* XTCE 1.3 schema: ``OnParameterUpdateTriggerType`` (lines 2705 and
  2707); ``InputOutputTriggerAlgorithmType`` (line 2615) and its
  outputs; not addressed.
* XTCE 1.2 specification and schema: the same, not addressed.
* XTCE 1.1 specification and schema: the same, not addressed.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 130 in the manual
<tcs-xtce.html#reading-undefined-130>`__.

.. _undefined 131:

Undefined 131: A ``MathOperation`` that leaves more than one value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``MathOperation`` is postfix: its operands are pushed on a stack in
document order, and each operator pops its operands and pushes its
result. Nothing says what an operation that ends with more than one
value on the stack gives: it may be wrong, or the value on top may be
its result, the others left over. (One whose operator finds too few
operands, or that ends with none, has no result at all.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperationType`` (lines 5312 and 5314): operands
  "are pushed onto the stack from first to last", and operators pop
  them and push "the result back onto the stack"; nothing on what is
  left at the end.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 4981 and 4983.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 2714 and 2716.
* 660.1-G-2: 4.3.7.3, "MathAlgorithm Element", p. 4-158: postfix
  notation, its operators "documented in the annotation"; nothing on
  what is left.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 131 in the manual
<tcs-xtce.html#reading-undefined-131>`__.

Incomplete
==========

Bit layout
----------

.. _incomplete 6:

Incomplete 6: How many bits binary data that isn't whole bytes occupies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A binary encoding's ``SizeInBits`` is the "Number of bits this value
occupies on the stream", and an entry with no location "follows
contiguously from the last occupied bit of the previous entry". That is
said of the value's bits, but a binary value is whole bytes: its
``initialValue`` is ``hexBinary``. Where ``SizeInBits`` isn't a multiple
of 8, nothing says whether the bits that fill out the value's last byte
are occupied too; how the value's bits map to its bytes is itself open
(`undefined 5`_). The value may occupy exactly ``SizeInBits`` bits, the
next entry following at once; or the whole bytes that hold it,
``SizeInBits`` rounded up, the bits after its own being padding. The two
differ wherever anything follows the value in its packet, or anything
measures the packet's or a container's size over it; where the value ends
its packet, the packet is sent in the same whole bytes either way.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: "BinaryDataEncoding: specifies the bit order, the size in bits".
* XTCE 1.3 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (lines
  3863 and 3865): "Number of bits this value occupies on the stream being
  encoded/decoded"; ``LocationInContainerInBitsType`` (lines 585 and
  587): "zero (0) is the default which means it follows contiguously from
  the last occupied bit of the previous entry"; ``BinaryDataType``'s
  ``initialValue`` (lines 3363 and 3365), of type ``hexBinary``.
* XTCE 1.2 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: the same words.
* XTCE 1.2 schema: the same, ``SizeInBits`` (lines 3702 and 3704) and
  ``LocationInContainerInBitsType`` (lines 548 and 550).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BinaryDataEncodingType``'s ``SizeInBits`` (line
  2289), no annotation; ``LocationInContainerInBits`` (lines 361 and
  363): "If no LocationInContainer value is given, the entry is assumed
  to begin immediately after the previous entry."
* 660.1-G-2: not addressed; 4.3.2.4.5.3.2, "BinaryDataEncoding—SizeInBits
  Element", p. 4-90: "SizeInBits is used to specify the length using
  FixedValue, DynamicValue, or DiscreteLookup."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 6 in the manual
<tcs-xtce.html#reading-incomplete-6>`__.

Types and encodings
-------------------

.. _incomplete 1:

Incomplete 1: A binary ``initialValue`` whose size another value gives
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A binary type's ``initialValue`` is ``hexBinary``, whose "Extra bits are
truncated from the MSB (leftmost)": extra, that is, beyond the size of
the field. A binary encoding's ``SizeInBits`` is an
``IntegerValueType``, which may be a ``DynamicValue`` that another
parameter or argument gives. Then the field has no size of its own to
truncate to: the rule is given for a fixed size and not for one that
varies. Nothing says whether the value is truncated to the size that
other value has when the initial values are set, kept whole and the
other value set to match it, or refused.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: "BinaryDataEncoding: specifies the bit order, the size in bits".
* XTCE 1.3 schema: ``BinaryDataType``'s ``initialValue`` (lines 3363
  and 3365) and ``ArgumentBinaryDataType``'s (lines 3349 and 3351):
  "Extra bits are truncated from the MSB (leftmost)";
  ``BinaryDataEncodingType``'s ``SizeInBits`` (line 3863), an
  ``IntegerValueType``, whose ``DynamicValue`` (line 4933) another value
  gives.
* XTCE 1.2 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: the same words.
* XTCE 1.2 schema: ``BinaryDataType``'s ``initialValue`` (lines 3210 and
  3212) and ``ArgumentBinaryDataType``'s (lines 3196 and 3198), the same
  annotation.
* XTCE 1.1 specification: not addressed; Annex A, p. 57,
  ``BinaryDataType``'s ``initialValue``: "Extra bits are truncated from
  the MSB (leftmost)".
* XTCE 1.1 schema: ``BinaryDataType``'s ``initialValue`` (lines 1987
  and 1989), the same annotation; ``BinaryDataEncodingType``'s
  ``SizeInBits`` (line 2289), an ``IntegerValueType``.
* 660.1-G-2: not addressed; 4.3.3.4, "initialValue Attribute", p. 4-125:
  "Any supplied initialValue should be interpreted as a format
  compatible with the referenced ParameterType".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 1 in the manual
<tcs-xtce.html#reading-incomplete-1>`__.

.. _incomplete 2:

Incomplete 2: A binary ``initialValue`` shorter than its size
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The same annotation says what becomes of a binary ``initialValue``
longer than its field: "Extra bits are truncated from the MSB
(leftmost)". It says nothing of one shorter than its field, which may
be padded with zeros at the front, as a number would be, or at the end,
or refused.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BinaryDataType``'s ``initialValue`` (lines 3363
  and 3365) and ``ArgumentBinaryDataType``'s (lines 3349 and 3351):
  "Extra bits are truncated from the MSB (leftmost)", and nothing on a
  shorter value.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 3196, 3198, 3210 and 3212.
* XTCE 1.1 specification: not addressed; Annex A, p. 57, the same
  annotation.
* XTCE 1.1 schema: the same, lines 1987 and 1989.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 2 in the manual
<tcs-xtce.html#reading-incomplete-2>`__.

.. _incomplete 3:

Incomplete 3: A value of a type without a data encoding in a packet
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A type's data encoding is optional: the schema says it "is only necessary
when the type is telemetered in some form", and the Element Description
calls a parameter of such a type a session variable, supplied by the
processing system. Nothing says what a container or command that lays one
out holds: the rule is given for local values, and not for such an entry.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203), its annotation (line
  3205): "The encoding elements are optional because they describe the raw
  wire encoded form of the data type. Encoding is only necessary when the
  type is telemetered in some form. Local variables and derived typically
  do not require encoding"; ``ArgumentBaseDataType`` (line 3247), "Identical
  to BaseDataType".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BaseDataType`` (lines 3050 and 3052),
  ``ArgumentBaseDataType`` (line 3094).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BaseDataType`` (line 1919), whose encodings are
  optional, with no annotation on them.
* 660.1-G-2: 5.10, "Defining Session Variables", p. 5-30: "Session
  variables or parameters are parameters with a ParameterType that has no
  DataEncoding element ... The method of delivery is not specified in
  XTCE".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 3 in the manual
<tcs-xtce.html#reading-incomplete-3>`__.

.. _incomplete 4:

Incomplete 4: How long a day, a month and a year are
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A time's units, and the ``timeUnits`` of a time's alarm ranges, may be
``days``, ``months`` and ``years``, and a relative time's value, an
``xs:duration``, may count years, months and days. The schema says how
long none is: it warns of "ambiguity involving leap seconds and leap
days", and asks only that "the system should document how the leaps are
handled". A day may be 86,400 seconds, or 86,401 where it has a leap
second. A month may be a calendar month, whose length depends on the
date it is counted from, as XML Schema's own arithmetic on durations has
it; a mean month; or a fixed one, such as 30 days; likewise a year.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``TimeUnitsType`` (line 5626), its annotation (line
  5628): "It is best practice to avoid days, months, and years due to
  ambiguity involving leap seconds and leap days. If these are used, the
  system should document how the leaps are handled."; the time
  encoding's ``units`` (line 4024), ``TimeAlarmRangesType``'s
  ``timeUnits`` (line 6291), and a relative time's ``initialValue`` of
  type ``duration`` (lines 3701 and 3711).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``TimeUnitsType`` (line 5271), its annotation (line
  5273): "days, months, years have obvoius ambiguity and should be
  avoided"; ``units`` (line 3788).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TimeUnits`` (line 2945), its annotation (line 2947),
  as in 1.2; ``units`` (line 1968), and ``timeUnits`` (lines 3187 and
  3199); ``RelativeTimeType`` (lines 2907 and 2909): "nY represents the
  number of years, nM the number of months", without their length.
* 660.1-G-2: 4.3.2.4.8.2, "initialValue Attribute", p. 4-101: "The
  initialValue attribute is a string formatted to xsd:duration. (See
  javax.xml.datatype for an implementation of this type.)" and the
  example "P1Y2M3DT10H30M (1 year, 2 months, 3 days, 10 hours, and 30
  minutes)". ``javax.xml.datatype``'s ``Duration`` gives a length in
  seconds only from a start instant, as calendar arithmetic does.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 4 in the manual
<tcs-xtce.html#reading-incomplete-4>`__.

Differences between XTCE versions that bear on it: `1213-084
<xtce-version-differences.html#v1213-084>`__.

.. _incomplete 8:

Incomplete 8: Extrapolating a spline
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator with ``extrapolate`` true calibrates a raw value
outside its points, but what it gives there is only partly said. The
schema says the closest point and its interpolation "extend outside of
the range of the points", which reads as the end segment's line
extending at both ends; the Element Description says the values "after
the end points" are extrapolated, which may mean above the last point
only. Neither says whether a flat line from the end point would do
instead. Nor does either say what a value outside the points is when
``extrapolate`` is false.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), its
  ``extrapolate`` (line 2918), whose annotation (line 2920) says
  "Extrapolation allows the closest outside point and the associated
  interpolation to extend outside of the range of the points in the
  spline function".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``SplineCalibratorType`` (line
  2757), ``extrapolate`` (lines 2775 and 2777).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``extrapolate`` (line 1590) of the ``SplineCalibrator``
  in ``CalibratorType``, without annotation.
* 660.1-G-2: 4.3.2.2.6.2.5, "extrapolate Attribute", p. 4-41: "the
  values after the end points of the specified spline will be
  extrapolated".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 8 in the manual
<tcs-xtce.html#reading-incomplete-8>`__.

Differences between XTCE versions that bear on it: `1112-179
<xtce-version-differences.html#v1112-179>`__.

.. _incomplete 11:

Incomplete 11: Showing a value as text by its ``NumberFormat``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An integer or float type's ``ToString`` gives a ``NumberFormat`` that
says how its value is shown as text: the number base, the least and most
digits of the integer part and of the fraction, prefixes and suffixes for
negative and positive values, thousands grouping and notation. Each
attribute is described, with a default, but two cases that every
implementation reaches are not:

* A value with more fraction digits than ``maximumFractionDigits``
  allows. The digits beyond have to be dropped, and nothing says how:
  rounded to the nearest, with ties to even or upwards, or cut off. The
  readings differ wherever such a value is shown, by one in the last
  digit kept: 2.5 with no fraction digits is 2 rounded half to even, 3
  rounded half up and 2 cut off.
* A negative value in a ``numberBase`` of ``Hexadecimal``, ``Octal`` or
  ``Binary``. The negative prefix and suffix are described for every
  base, so the value's magnitude may be shown between them, as in base
  10; but a negative value in those bases is commonly shown as its two's
  complement, at the size of the value's encoding. -1 in an 8-bit
  integer is ``-1`` the first way and ``FF`` the second.

The 1.1 schema calls the ``NumberFormat`` "Java style" (line 2767), which
points at Java's ``DecimalFormat`` without making it normative; that
class rounds half to even by default and has no number base.

Further points of ``NumberFormat`` that XTCE leaves open are issues of
their own: `undefined 124`_ (its characters), `undefined 125`_ (its
notations), `undefined 126`_ (zero's prefix and suffix), `ambiguous
103`_ (a fraction with no ``maximumFractionDigits``), `incomplete 13`_
(more integer digits than ``maximumIntegerDigits``), `incomplete 14`_ (a
``minimumIntegerDigits`` of 0), and, under a reading of this one,
`incomplete 15`_ and `incomplete 16`_ (a two's complement's prefixes and
size).

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 6, names "string conversion 'ToString' specifications" only.
* XTCE 1.3 schema: ``ToStringType`` (line 4427); ``NumberFormatType``
  (line 5389), its ``maximumFractionDigits`` (line 5403), which says
  only that, absent, "all requires digits are used to fully characterize
  the value", and its ``negativeSuffix`` and ``negativePrefix`` (lines
  5418 and 5428), described alike for every base; ``RadixType`` (line
  5510).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``ToStringType`` (line 4158),
  ``NumberFormatType`` (line 5034), ``maximumFractionDigits`` (line
  5048), ``RadixType`` (line 5155).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element of ``ToString`` (line
  2784), its attributes without annotation, the ``ToString`` described
  as "a Java style NumberFormat" (line 2767).
* 660.1-G-2: 4.3.2.4.4.6, "ToString Element", p. 4-86, which says only
  that it is used to print an integer; the inheritance table in
  4.3.2.2.3.3,
  p. 4-19, says a derived type's ``ToString`` overrides its base's.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 11 in the manual
<tcs-xtce.html#reading-incomplete-11>`__.

.. _incomplete 13:

Incomplete 13: More integer digits than ``maximumIntegerDigits``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat``'s ``maximumIntegerDigits`` is the upper bound of the
integer digits shown, but nothing says what a value with more shows: all
of them, its last digits alone (as Java's ``DecimalFormat`` does, which
drops the others), or an error.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``maximumIntegerDigits`` (line
  5413), an upper bound with no word on a value beyond it.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (line 5058).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's
  ``maximumIntegerDigits`` (line 2790), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 13 in the manual
<tcs-xtce.html#reading-incomplete-13>`__.

.. _incomplete 14:

Incomplete 14: A ``minimumIntegerDigits`` of 0
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat``'s ``minimumIntegerDigits`` may be 0, but nothing says
what a value whose integer part is zero then shows: ``0.5`` or ``.5``,
and ``0`` or nothing at all for zero itself.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``minimumIntegerDigits`` (line
  5408), a ``NonNegativeLongType``, 1 by default.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (line 5053).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's
  ``minimumIntegerDigits`` (line 2789), a ``nonNegativeInteger``,
  without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 14 in the manual
<tcs-xtce.html#reading-incomplete-14>`__.

.. _incomplete 15:

Incomplete 15: The prefix and suffix of a two's complement value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Under a reading of `incomplete 11`_ that shows a negative value in a
hexadecimal, octal or binary ``numberBase`` as its two's complement, its
digits already carry its sign; nothing says whether the
``negativePrefix`` (``-`` unless given) and ``negativeSuffix`` show
around them as well, or the positive ones, or none; nor whether a
positive value in such a format still takes the positive ones.

Locations: those of `incomplete 11`_, whose ``negativePrefix`` and
``negativeSuffix`` are described alike for every base.

tcs-xtce's reading: `incomplete 15 in the manual
<tcs-xtce.html#reading-incomplete-15>`__.

.. _incomplete 16:

Incomplete 16: The size of a two's complement without an integer encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Under a reading of `incomplete 11`_ that shows a negative value in
another base as its two's complement, a type held in an integer encoding
without a calibrator takes it at the encoding's size. Nothing gives the
size for a type whose value is calibrated, a float type, or a number
held as text: the type's own ``sizeInBits``, the encoding's, or none.

Locations: those of `incomplete 11`_; the integer and float types'
``sizeInBits`` (XTCE 1.3 schema, ``IntegerDataType`` and
``FloatDataType``).

tcs-xtce's reading: `incomplete 16 in the manual
<tcs-xtce.html#reading-incomplete-16>`__.

Containers and streams
----------------------

.. _incomplete 7:

Incomplete 7: Encoding a container whose ``RestrictionCriteria`` fixes values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A derived container's ``RestrictionCriteria``, such as an APID compared
with ``==``, say which packets are that container when decoding. The
Element Description says what they mean when a command is encoded: they
are assertions, and the system finds the values that make them true.
Nothing says the same of a telemetry container that is encoded, nor
whether a value the program gives that differs from the one fixed is
refused or replaced, nor whether the program must give each such value.

Locations:

* XTCE 1.3 specification: 6.1.2.3.1, "BaseContainer", p. 9: the
  criteria identify a container from its base ("a constraint to identify
  a SequenceContainer subtype"); 6.1.3.2.3, "CommandContainer", p. 15:
  as for sequence containers, they "constrain the values of one or more
  entries from the parent Container". Neither says how a container is
  encoded.
* XTCE 1.3 schema: ``BaseContainerType``'s ``RestrictionCriteria`` (line
  447), its annotation (line 449): "the conditions that must evaluate to
  true in order for this container to be an extension of the parent
  container".
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.3.1, p. 9, and 6.1.3.2.3,
  p. 15.
* XTCE 1.2 schema: the same, ``BaseContainerType``'s
  ``RestrictionCriteria`` (lines 410 and 412).
* XTCE 1.1 specification: the same, 7.1.2.3.1, "BaseContainer", p. 10,
  and 7.1.3.2.3, "CommandContainer", p. 16.
* XTCE 1.1 schema: the ``RestrictionCriteria`` of a ``BaseContainer``
  (lines 332 and 334, and 1286 and 1288): conditions that "must be true
  for this Container to be 'this' subContainer type".
* 660.1-G-2: 4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "In
  CommandMetaData, RestrictionCriteria are assertions. The system
  processes the expressions to determine which values will make the
  expressions true." Nothing of telemetry, or of a value given.
* 660.0-B-2: as XTCE 1.2, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open restriction-encode``, with the resolutions ``reject``
(encoding a container whose ``RestrictionCriteria``, its own or a
base's, fixes a value is refused), ``fill-missing`` (the encoder sets
each fixed value not given, and refuses one given that differs) and
``must-give`` (every fixed value must be given, and one that differs is
refused). tcs-xtce does as ``fill-missing`` would now. See `Not
implemented in the manual <tcs-xtce.html#planned-incomplete-7>`__.

.. _incomplete 21:

Incomplete 21: Where a message's ``MatchCriteria`` find their values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Message`` picks out its container by its ``MatchCriteria``, which
XTCE 1.3 says compare "elements in a container", and the Element
Description says identify "the items of interest in a BaseContainer",
while a message's container's base "should be ignored". Where messages
told apart by one parameter have different containers, each laying the
parameter out itself, nothing says where the criteria find it: in each
message's own container, decoding the packet by each in turn, or at one
place in a base container all their containers share.

Locations:

* XTCE 1.3 specification: 6.1.2.4, "MessageSet", p. 10: messages are
  "an alternative method of uniquely identifying containers within a
  Service", their criteria comparing "elements in a container".
* XTCE 1.3 schema: ``MessageType`` (line 766), its ``MatchCriteria``
  (line 770) and ``ContainerRef`` (line 771).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.4, p. 10.
* XTCE 1.2 schema: ``MessageType`` (line 729), the same.
* XTCE 1.1 specification: 7.1.2.4, "MessageSet", p. 11, the same.
* XTCE 1.1 schema: ``Message`` (line 236), the same.
* 660.1-G-2: 4.3.5, "MessageSet", p. 4-155, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 20, and through Annex A, the XTCE 1.2
  schema.

Related: `contradictory 60`_, whether a message's container keeps its
base's entries, and `undefined 24`_, which of several matches wins.

tcs-xtce's reading: `incomplete 21 in the manual
<tcs-xtce.html#reading-incomplete-21>`__.

Documents
---------

.. _incomplete 5:

Incomplete 5: XInclude
~~~~~~~~~~~~~~~~~~~~~~

The Element Description says XTCE 1.2 added XInclude: "Xinclude is
supported", the schema imports ``xml.xsd`` "for supporting xinclude",
and SpaceSystem has the ``xml:base`` attribute, also "for xinclude
support". The XTCE 1.3 schema says "The XInclude facility is also
available at the SpaceSystem element for managing the size of XTCE
documents". Neither says which of XInclude 1.0's features apply: an
include of XML only (``parse="xml"``) or of text too; an ``xpointer``
that picks out a part of a document; a ``fallback`` for a resource that
can't be had; URLs as well as files. Nor do the schema's content models
admit an ``xi:include`` anywhere, so a document that has one is not
schema-valid as written; it is valid only once its includes are put in
place, and ``xml:base``, which XInclude puts on what it includes, is
allowed only on a SpaceSystem.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: the import of ``xml.xsd`` (line 30); SpaceSystem's
  ``xml:base`` (line 151); ``SystemTypeType``'s ``assetComponent``
  annotation (line 172): "The XInclude facility is also available at
  the SpaceSystem element for managing the size of XTCE documents, in
  addition to the internal organization."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the import of ``xml.xsd`` (line 30); SpaceSystem's
  ``xml:base`` (line 141).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: 2.3.2, "Changes from XTCE 1.1 to XTCE 1.2", p. 2-3:
  "Xinclude is supported."; 4.2.4, "Import XML.XSD", p. 4-3: "the
  next element after schema is an import element for the XML.XSD that
  is used for supporting xinclude"; 4.2.5, "XML:BASE Attribute", p.
  4-3: "XML:BASE ATTRIBUTE is also used for xinclude support."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.
* XML Inclusions (XInclude) Version 1.0 (Second Edition), W3C
  Recommendation, 15 November 2006: what an ``xi:include`` is (3.1),
  its fallback (3.2), inclusion loops (4.2.7) and the base URI fixup
  that adds ``xml:base`` (4.5.5).

tcs-xtce's reading: `incomplete 5 in the manual
<tcs-xtce.html#reading-incomplete-5>`__.

Alarms, algorithms and names
----------------------------

.. _incomplete 17:

Incomplete 17: When an alarm that reads another parameter is evaluated again
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An alarm's ``AlarmConditions``, and a ``ContextAlarm``'s
``ContextMatch``, may compare other parameters than the one the alarm is
of. XTCE says when a ``CustomAlarm`` is evaluated, on changes to its own
parameter, but not when these are. Such an alarm may be evaluated when
its own parameter is updated, with the latest value of each other one;
also whenever one of the others is updated; or only with values that
come in one packet with its own. The readings differ where another
parameter it reads comes in a packet without the alarm's own.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType``'s ``CustomAlarm`` (lines 5811 and
  5813): it "Will trigger on changes to the containing Parameter";
  its ``AlarmConditions`` (lines 5806 and 5808), and
  ``ContextMatchType`` (line 4712), without a word on when.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 5432 and 5434, 5427, and 4438.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the ``CustomAlarm`` (line 3022), the same;
  ``AlarmConditions`` (line 3015).
* 660.1-G-2: 4.3.2.3.3.3, "AlarmConditions", p. 4-49, and 4.3.2.3.4,
  "ContextAlarmList", p. 4-53: the conditions and contexts are
  expressions evaluated to find the level or the active definition;
  nothing on when.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 17 in the manual
<tcs-xtce.html#reading-incomplete-17>`__.

.. _incomplete 18:

Incomplete 18: A change alarm before enough samples exist
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A change alarm judges a sample by how much the value changed since the
sample ``spanOfInterestInSamples`` before it. The first samples a
monitor sees have no such sample before them. The schema says the alarm
requires the span "to have passed before it is to trigger", so that it
raises nothing then, but not what the alarm reports for those samples:
that the value is normal, or that it has no alarm level at all, as it
hasn't been judged. The two differ for every change alarm, on its first
samples.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920): "The alarm also requires the spanOfInterest in
  both samples and seconds to have passed before it is to trigger";
  ``TimeAlarmType``'s ``ChangePerSecondAlarmRanges`` (line 6279), whose
  annotation says nothing of it.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ChangeAlarmRangesType``
  (lines 5524 and 5526).
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", p.
  4-61, which says which samples are used, not what comes before them.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 18 in the manual
<tcs-xtce.html#reading-incomplete-18>`__.

.. _incomplete 19:

Incomplete 19: A sample between those a change alarm judges
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description reads ``spanOfInterestInSamples`` as choosing
which samples a change alarm uses: with a span of two, "every other
sample is used in the calculation". Read so (`contradictory 88`_), an
alarm judges only one sample in every span, against the one a span
before it. Neither the Element Description nor the schema says what the
alarm reports for the samples between those judged: that the value is
normal, that it has no alarm level at all, as it hasn't been judged, or
that it keeps the level last reported, as nothing new is known. The
three differ for every such alarm whose span is above 1.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), whose
  annotation (line 5920) takes the change over the span, and says
  nothing of samples left out.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ChangeAlarmRangesType`` (lines 5524 and
  5526).
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", p.
  4-61, which says which samples are used, not what the others are
  given.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 19 in the manual
<tcs-xtce.html#reading-incomplete-19>`__.

Ambiguous
=========

Bit layout
----------

.. _ambiguous 1:

Ambiguous 1: What ``bitOrder`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Every data encoding has a ``bitOrder``, ``mostSignificantBitFirst`` or
``leastSignificantBitFirst``, but XTCE says only that it "Describes the bit
ordering of the encoded value". That could be the order in which the
value's bits are sent, or the order in which they are numbered within each
octet (the layout of C bit fields). The Element Description settles it as
the first: it says which bit "is the first bit in the stream". It doesn't
say whether that applies to the whole value or to each octet of it (see
`ambiguous 2`_).

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: each encoding
  "specifies the bit order", without saying what that is.
* XTCE 1.3 schema: ``DataEncodingType``'s ``bitOrder`` (line 3987), its
  annotation (line 3989): "Describes the bit ordering of the encoded
  value."; ``BitOrderType`` (lines 3821 and 3823): "most significant bit
  first and least significant bit first".
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7, as XTCE 1.3.
* XTCE 1.2 schema: ``DataEncodingType``'s ``bitOrder`` (line 3759) has no
  annotation; ``BitOrderType`` (lines 3660 and 3662) as XTCE 1.3.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8: "specifies the
  bit order"; A.2, "Schema Text", p. 60, reprints the 1.1 schema's
  attribute.
* XTCE 1.1 schema: ``DataEncodingType``'s ``bitOrder`` (line 2159), an
  anonymous enumeration with no annotation.
* 660.1-G-2: 4.3.2.2.5.2, "bitOrder Attribute", p. 4-24: "whether the Most
  Significant Bit (MSB) or Least Significant Bit (LSB) is the first bit in
  the stream".
* 660.0-B-2: as XTCE 1.2, p. 17.

tcs-xtce's reading: `ambiguous 1 in the manual
<tcs-xtce.html#reading-ambiguous-1>`__.

.. _ambiguous 2:

Ambiguous 2: ``bitOrder`` and ``byteOrder`` together
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's example of a byte order list is a 24-bit value
with ``bitOrder="leastSignificantBitFirst"``, its most significant byte
sent first. It says both "Within each byte in this construction, the bits
are ordered from low-bit first to high-bit" and "The bit ordering applies
to the entire construction". The second could also mean that the bit order
reverses the whole value, bytes included. Nothing else says how the two
attributes combine.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: an integer
  encoding "specifies the bit order" and "The byte order in the case of
  multi byte integers can also be specified", nothing on how they combine.
* XTCE 1.3 schema: ``DataEncodingType``'s ``bitOrder`` (lines 3987 and
  3989) and ``byteOrder`` (line 3992), whose annotation (line 3994) is
  "Describes the endianness of the encoded value."; ``ByteOrderArbitraryType``
  (lines 4618 and 4620) describes byte lists only.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7, as XTCE 1.3.
* XTCE 1.2 schema: ``DataEncodingType``'s ``bitOrder`` (line 3759) and
  ``byteOrder`` (line 3760), neither annotated; ``ByteOrderArbitraryType``
  (lines 4344 and 4346) as XTCE 1.3.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8, as XTCE 1.3;
  A.2, "Schema Text", p. 60, reprints the 1.1 schema's two.
* XTCE 1.1 schema: ``DataEncodingType``'s ``ByteOrderList`` element (lines
  2153 and 2155): "First byte in list is the first in the stream", and
  ``bitOrder`` (line 2159); nothing on how they combine.
* 660.1-G-2: 4.3.2.2.5.4, "ByteOrder Attribute", p. 4-25: the example,
  ``bitOrder="leastSignificantBitFirst" sizeInBits="24"``; p. 4-26: "Within
  each byte in this construction, the bits are ordered from low-bit first
  to high-bit." and "The bit ordering applies to the entire construction."
* 660.0-B-2: as XTCE 1.2, p. 17.

tcs-xtce's reading: `ambiguous 2 in the manual
<tcs-xtce.html#reading-ambiguous-2>`__.

.. _ambiguous 3:

Ambiguous 3: ``FixedValueEntry`` values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FixedValueEntry``'s ``binaryValue`` is ``xs:hexBinary``, a whole number
of octets, but its ``sizeInBits`` may be any size. The value "should be in
network byte order", and "If the value is larger, the most significant
unnecessary bits are dropped", but for a size that isn't a whole number of
octets nothing says which bits of the hexadecimal value those are: the high
bits of the value read as a big-endian number (``A5`` in 4 bits is ``5``),
or the bits after the first ``sizeInBits`` written (``A5`` in 4 bits is
``A``). Nor is it said how a value shorter than its size is filled.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentFixedValueEntryType`` (line 333), its
  ``binaryValue`` (line 344), annotation (line 346): "should have sufficient
  bit length to accomodate the size in bits", "the most significant
  unnecessary bits are dropped" and "should be in network byte order";
  ``sizeInBits`` (line 349).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ArgumentFixedValueEntryType``'s
  ``binaryValue`` (lines 296, 307 and 309); ``sizeInBits`` (line 312).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 44,
  reprints the 1.1 schema's element.
* XTCE 1.1 schema: not addressed; ``CommandContainerEntryListType``'s
  ``FixedValueEntry`` (line 1263) has ``binaryValue`` (line 1267) and an
  optional ``sizeInBits`` (line 1268), with no annotation.
* 660.1-G-2: 4.4.5.2.4.5, "FixedValueEntry Element", p. 4-167: the example
  ``binaryValue="5A" sizeInBits="7"``, whose value fits in 7 bits, so it
  doesn't show which bits are dropped.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 3 in the manual
<tcs-xtce.html#reading-ambiguous-3>`__.

Differences between XTCE versions that bear on it: `1112-495
<xtce-version-differences.html#v1112-495>`__, `1112-497
<xtce-version-differences.html#v1112-497>`__.

.. _ambiguous 4:

Ambiguous 4: Array and aggregate layout
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Of arrays, "The last dimension is assumed to be the least significant",
which gives the order of the elements but not that they follow one another
with no padding. Of aggregates, the members "are assued to be added
sequentially" into the container; in XTCE 1.2 and 1.3 the aggregate types'
annotations add that they are "ordered and contiguous" and "Members are
contiguous", but only in annotations, and nothing says it of array
elements. The Element Description says entries of a container are packed,
but not elements or members.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DimensionListType`` (line 3447), its annotation (line
  3449): "The last dimension is assumed to be the least significant";
  ``MemberListType`` (line 3687), annotation (line 3689): "the members are
  assued to be added sequentially (in the order listed here) into the
  Container"; ``AggregateDataType`` (line 3163), annotation (line 3165):
  "The data members are ordered and contiguous in the MemberList element
  (packed)", likewise ``AggregateParameterType`` (line 877) and
  ``AggregateArgumentType`` (line 1335); ``AggregateDataType``'s
  ``MemberList`` (line 3172): "Members are contiguous."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``DimensionListType`` (lines 3294 and 3296),
  ``MemberListType`` (lines 3534 and 3536), ``AggregateDataType`` (lines
  3020, 3022 and 3029), ``AggregateParameterType`` (line 840).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 30 and 56,
  reprints the 1.1 schema's two annotations.
* XTCE 1.1 schema: ``ArrayParameterRefEntryType``'s ``DimensionList`` (lines
  544 and 546) and ``AggregateDataType``'s ``MemberList`` (lines 1885 and
  1887), the same words; nothing on contiguity.
* 660.1-G-2: 4.3.4.8.9.1, "General" (of ``ArrayParameterRefEntry``), p.
  4-146: "The last dimension is assumed to be the least significant";
  4.3.2.4.11.2, "MemberList/Member Elements", p. 4-110, and 4.3.2.5.4.2,
  "AggregateParameterType", p. 4-121: nothing on padding. Its packing is of
  container entries: 4.3.4.8.2, "EntryList Entry Pattern", p. 4-141:
  "'packed' together based on their bit widths"; 4.3.4.8.10.2.2,
  "referenceLocation Attribute", p. 4-148: "placed 'back to back' without
  gap".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 4 in the manual
<tcs-xtce.html#reading-ambiguous-4>`__.

Why no option: the XTCE 1.2 and 1.3 schemas call an aggregate's members
contiguous and packed (XTCE 1.3 schema, ``AggregateDataType``, lines 3165 and
3172), and no document gives a size to pad array elements by, so packing is the
only layout that can be computed from what XTCE says.

Types and encodings
-------------------

.. _ambiguous 5:

Ambiguous 5: ``ThisParameterOperand`` in a calibrator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In a ``MathOperationCalibrator``, ``ThisParameterOperand`` is "the
calibrator's value only. If the raw value is needed, specify it explicitly
using ParameterInstanceRefOperand." A calibrator computes the calibrated
value from the raw one, so reading "the calibrator's value" as the
calibrated value is circular, and the raw value, the calibrator's input,
is said to need another operand. In XTCE 1.3 the same operand in a
``ParameterToSet``'s ``Derivation`` is "the calibrated/engineering value
only"; algorithms (``MathOperationType``) inherit the calibrator's wording.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperationCalibratorType`` (line 2849), its
  ``ThisParameterOperand`` (line 2864), annotation (line 2866): "It is the
  calibrator's value only.  If the raw value is needed, specify it
  explicitly using ParameterInstanceRefOperand."; ``MathOperationType``
  (line 5312) extends it; ``ArgumentMathOperationType`` (line 5277), used
  by ``ParameterToSetType``'s ``Derivation`` (line 2261), its
  ``ThisParameterOperand`` (line 5290), annotation (line 5292): "It is the
  calibrated/engineering value only."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``MathOperationCalibratorType`` (lines 2706, 2721 and
  2723), as XTCE 1.3; ``MathOperationType`` (line 4981) extends it; there
  is no ``ArgumentMathOperationType``.
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 69,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``MathOperationCalibrator`` (line 1598) is a
  ``MathOperationType`` (line 2714), whose ``ThisParameterOperand`` (lines
  2724 and 2726) is "Use the value of this parameter in the calculation",
  without saying raw or calibrated.
* 660.1-G-2: not addressed; 4.3.2.2.6.4, "MathOperationCalibrator", p.
  4-44, and 4.3.7.3, "MathAlgorithm Element", p. 4-158, don't mention the
  operand.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 5 in the manual
<tcs-xtce.html#reading-ambiguous-5>`__.

Differences between XTCE versions that bear on it: `1112-071
<xtce-version-differences.html#v1112-071>`__, `1112-072
<xtce-version-differences.html#v1112-072>`__, `1213-105
<xtce-version-differences.html#v1213-105>`__.

.. _ambiguous 6:

Ambiguous 6: Spline orders above 1
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A spline calibrator's ``order`` above 1 is described three ways: "Order 2
would be quadratic and in this special case, 3 points would be required"
(``SplineCalibratorType``), "Order 2 is quadratic fit and requires at least
3 points" (``SplinePointType``), and "two: a quadratic spline" in the
Element Description. A least-squares fit, a spline and interpolation
through neighbouring points give different values between the points.
Nor is it said which segments a point's own ``order`` covers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SplineCalibratorType`` (line 2900), its ``order``
  (line 2913), annotation (line 2915): "Order 2 would be quadratic and in
  this special case, 3 points would be required, etc."; ``SplinePointType``
  (line 5591), its ``order`` (line 5595), annotation (line 5597): "Order 2
  is quadratic fit and requires at least 3 points (unusual case)" and "may
  be used to override the interpolation order for this point".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``SplineCalibratorType`` (lines
  2757, 2770 and 2772) and ``SplinePointType`` (lines 5236, 5240 and 5242).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 50 and
  73, reprints the 1.1 schema's elements.
* XTCE 1.1 schema: ``SplineCalibrator``'s ``order`` (line 1589) and
  ``SplinePointType``'s (lines 2937 and 2941) are ``positiveInteger``,
  default 1, unannotated; ``SplinePointType``'s annotation (line 2939): "a
  curve may be drawn to interpolate raw to calibrated values".
* 660.1-G-2: 4.3.2.2.6.2.4, "order Attribute", p. 4-41: "two: a quadratic
  spline;" and "three: a cubic spline;"; 4.3.2.2.6.2.6.2,
  "SplinePoint--order Attribute", p. 4-42: "The order for each point can
  also be set here."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 6 in the manual
<tcs-xtce.html#reading-ambiguous-6>`__.

Differences between XTCE versions that bear on it: `1112-180
<xtce-version-differences.html#v1112-180>`__, `1112-181
<xtce-version-differences.html#v1112-181>`__, `1112-187
<xtce-version-differences.html#v1112-187>`__.

.. _ambiguous 7:

Ambiguous 7: An array's ``StartingIndex``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

"For partial entries of an array, the starting and ending index for each
dimension, OR the Size must be specified. Indexes are zero based."
(``DimensionType``). There is no ``Size`` element. Since XTCE 1.2 an
array type's own dimensions use the same ``DimensionType``, so they may
start at an index other than 0: the array could then be ``EndingIndex`` +
1 long with its first elements absent, or ``EndingIndex`` -
``StartingIndex`` + 1 long, indexed from ``StartingIndex``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DimensionType`` (line 3421), its annotation (line
  3423): "OR the Size must be specified.  Indexes are zero based.";
  ``StartingIndex`` (line 3426), "zero based index" (line 3428);
  ``EndingIndex`` (line 3431); the same in ``ArgumentDimensionType`` (lines
  3434 to 3444); used by ``ArrayParameterType``'s ``DimensionList`` (line
  890). No ``Size`` element exists.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``DimensionType`` (lines 3268, 3270, 3273,
  3275 and 3278), ``ArrayParameterType``'s ``DimensionList`` (line 853).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 30,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: the same annotation on ``ArrayParameterRefEntryType``'s
  ``Dimension`` (lines 550 and 552), with an appinfo (line 553): "For an
  ArrayParameterType of size N, their should be N Dimensions";
  ``StartingIndex`` (lines 558 and 560). Dimensions are given only where
  the array is used, not in its type.
* 660.1-G-2: 4.3.2.4.10.3, "DimensionList Element", p. 4-107: an entry's
  list "may only be used to subset the DimensionList specified here in the
  ParameterType"; 4.3.4.8.9.1, "General", p. 4-146: "the dimension from
  zero to three (four items)"; 4.3.2.5.4.1, "ArrayParameterType", p. 4-120:
  an array from 0. None starts elsewhere.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 7 in the manual
<tcs-xtce.html#reading-ambiguous-7>`__.

.. _ambiguous 8:

Ambiguous 8: Boolean values written in a document
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A comparison's or assignment's value is written "compliant with the XML
schema (xs) type specified for each XTCE type", "boolean=xs:boolean", that
is ``true``, ``false``, ``1`` or ``0``. But a boolean type names its values
with ``oneStringValue`` and ``zeroStringValue``, ``True`` and ``False`` by
default, which ``xs:boolean`` doesn't allow, and its initial value "must
match either the oneStringValue or the zeroStringValue". Which form a
value written in a document takes is left open.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: "boolean=xs:boolean" in the annotations of
  ``ComparisonType``'s ``value`` (lines 4695 and 4697),
  ``ArgumentAssignmentType``'s ``argumentValue`` (lines 1362 and 1364) and
  ``ParameterToSetType``'s ``NewValue`` (lines 2266 and 2268);
  ``BooleanDataType`` (line 3396): ``oneStringValue`` (line 3408) and
  ``zeroStringValue`` (line 3413), defaults ``True`` and ``False``, and
  ``initialValue``'s appinfo (line 3404): "Initial value must match either
  the oneStringValue or the zeroStringValue"; the same in
  ``ArgumentBooleanDataType`` (lines 3371, 3379, 3383 and 3388).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonType`` (lines 4421 and 4423),
  ``ArgumentAssignmentType`` (lines 1325 and 1327), ``ParameterToSetType``
  (lines 2202 and 2204), ``BooleanDataType`` (lines 3243, 3251, 3255 and
  3260).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", Figure 7.3, p. 8:
  "-oneStringValue=True"; A.2, "Schema Text", p. 58, reprints the 1.1
  schema's attributes.
* XTCE 1.1 schema: ``BooleanDataType`` (line 1995): the initial-value
  appinfo (line 2004), ``oneStringValue`` (line 2007) and
  ``zeroStringValue`` (line 2008); ``ComparisonType`` (lines 2397 and 2399)
  says the value "needs to be converted to a type matching the Parameter",
  with no rule for booleans.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", p. 3-9: "For Boolean,
  xsd:boolean is used"; 4.3.2.4.7.2, "oneStringValue Attribute", p. 4-98:
  "default is 'true'", where the schema's default is ``True``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 8 in the manual
<tcs-xtce.html#reading-ambiguous-8>`__.

Differences between XTCE versions that bear on it: `1112-469
<xtce-version-differences.html#v1112-469>`__, `1112-529
<xtce-version-differences.html#v1112-529>`__.

.. _ambiguous 22:

Ambiguous 22: A boolean's engineering value
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A boolean's raw values are 0 and 1, but its engineering value can be read
two ways. The Element Description, saying how a comparison's value is
written, gives a boolean's as an ``xs:boolean``, true or false. The
schema calls ``oneStringValue`` the enumeration string that represents
the 1 value, and the Element Description says it is the string
associated with 1, which reads as the value being that text, as an
enumeration's value is its label. The type is "a simplified form of the
EnumeratedDataType", in the schema's words. `Ambiguous 8`_ is about how a
boolean value is written in a document; this is about what the value is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BooleanDataType`` (line 3396), its annotation (line
  3398): "This type is a simplified form of the EnumeratedDataType"; its
  ``oneStringValue`` (lines 3408 and 3410) and ``ArgumentBooleanDataType``'s
  (lines 3383 and 3385): "Enumeration string representing the 1 value".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``BooleanDataType`` (line 3243),
  ``oneStringValue`` (lines 3255 and 3257); ``ArgumentBooleanDataType``
  (line 3218), ``oneStringValue`` (lines 3230 and 3232).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``BooleanDataType`` (line 1995), "Contains a boolean
  value", and ``oneStringValue`` (line 2007), without annotation.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", pp. 3-8 and 3-9: "For Boolean,
  xsd:boolean is used"; 4.3.2.4.7.2, "oneStringValue Attribute", p. 4-98:
  it sets "the string associated with value '1'".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 22 in the manual
<tcs-xtce.html#reading-ambiguous-22>`__.

.. _ambiguous 18:

Ambiguous 18: How the JSON ``initialValue`` of an array of several dimensions is laid out
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An array type's ``initialValue`` "may be multi-dimension, in which case
the sequence matches the sequence of the Dimension elements in the
DimensionList". That fits JSON arrays inside arrays, the first dimension
outermost, and as well one JSON array of every element, the dimensions
in their order. Yamcs reads arrays inside arrays.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayDataTypeType``'s ``initialValue`` (lines 3195
  and 3197): "It may be multi-dimension, in which case the sequence
  matches the sequence of the Dimension elements in the DimensionList."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no ``initialValue`` on an array type.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 18 in the manual
<tcs-xtce.html#reading-ambiguous-18>`__.

.. _ambiguous 23:

Ambiguous 23: A calibrator's operand naming the calibrated value of its own parameter
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` may name
the parameter the calibrator calibrates. With ``useCalibratedValue``
false it names the raw value, the value being calibrated, as the schema
says the raw value is to be named. With ``useCalibratedValue`` true, its
default, it names the parameter's calibrated value, and the schema reads
two ways there. Instance 0, the default, is "the current value of the
parameter", which is the value the calibrator is computing: the value
would then depend on itself, a loop. The operand is "the last
received/assigned value of any Parameter", which, while the calibrator
runs, is the value it computed for the packet before, as a filter uses
its own last output.

Both readings are reasonable. The second would need each such
parameter's calibrated value kept from one packet to the next, which
tcs-xtce doesn't do for any value: its cost is too high, so it is
recorded here and not offered.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (line 1033), its
  annotation (line 1035): "a 0 value for count means use the current
  value of the parameter"; its ``useCalibratedValue`` (line 1040),
  ``default="true"``; ``MathOperationCalibratorType`` (line 2849), its
  ``ThisParameterOperand``'s annotation (line 2866): "If the raw value
  is needed, specify it explicitly using ParameterInstanceRefOperand";
  its ``ParameterInstanceRefOperand`` (line 2874), annotation (line
  2876): "the last received/assigned value of any Parameter".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterInstanceRefType`` (lines 996
  and 1003), ``ThisParameterOperand``'s annotation (line 2723) and
  ``ParameterInstanceRefOperand`` (lines 2731 and 2733).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ParameterInstanceRefType`` (lines 674 and 681),
  the same default; ``MathOperationType``'s
  ``ParameterInstanceRefOperand`` (line 2729) is "the value of another
  Parameter" (line 2731), so one naming its own parameter isn't
  foreseen.
* 660.1-G-2: not addressed; 4.3.2.2.6.4, "MathOperationCalibrator", p.
  4-44, refers to ``MathOperationType``; 3.4.4, p. 3-18, reads instance
  zero as "the last decommutated value of the named Parameter".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 23 in the manual
<tcs-xtce.html#reading-ambiguous-23>`__.

.. _ambiguous 25:

Ambiguous 25: What a float type's ``sizeInBits`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FloatParameterType`` or ``FloatArgumentType`` has a ``sizeInBits``
of its own, 32, 64 or 128, and 32 where the document leaves it out,
apart from its encoding's size. The schema calls it a hint about the
size of the engineering value an implementation holds, and asks a
tolerant one to hold every value the type can have: read so, the
encoding, or the calibrator, decides, and the size can be passed over.
The Element Description calls it the size the value is held in, which
should be at least what the encoding needs: read so, the size is real.
The readings differ wherever a written size is narrower than what the
type may have to hold. A 32-bit type with a 64-bit float encoding keeps
1e300 under the first, and can't hold it under the second; with a
32-bit integer encoding it keeps every integer under the first, and
under the second only those a 32-bit float holds exactly, up to 2 to
the 24th; a calibrator can give a value beyond any float narrower than
a double. The Element Description's own table gives the default 32 to
an integer encoding of any size.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 8: a type's
  attributes, ``sizeInBits`` among them, "provide hints on the
  precision required to store the data", and a ground system may hold
  values in larger formats of its own; nothing on a size narrower than
  the encoding.
* XTCE 1.3 schema: ``FloatDataType`` (line 3550), its ``sizeInBits``
  (line 3584), 32 by default, annotated as an "Optional hint" about
  "the engineering/calibrated data type to use internally", and as large
  as every value needs in "A tolerant implementation";
  ``ArgumentFloatDataType`` (line 3524), its ``sizeInBits`` (line 3542),
  the same; ``FloatSizeInBitsType`` (line 4132), 32, 64 or 128.
* XTCE 1.2 specification: 6.1.2.1, p. 8, as in 1.3.
* XTCE 1.2 schema: the same, ``FloatDataType`` (line 3397) and its
  ``sizeInBits`` (line 3431); ``ArgumentFloatDataType`` (line 3371) and
  its ``sizeInBits`` (line 3389); ``FloatSizeInBitsType`` (line 3896).
* XTCE 1.1 specification: not addressed; Figure 7.3, "ParameterTypeSet",
  p. 8, shows the attribute and its default, 32.
* XTCE 1.1 schema: ``FloatDataType`` (line 2035), its ``sizeInBits``
  (line 2053), 32, 64 or 128, 32 by default, without an annotation.
* 660.1-G-2: 4.3.2.4.6.3, "sizeInBits Attribute", p. 4-95: the size is
  the precision of a calibrator's output, and the destination "should
  match or exceed the precision needed by the encoding", so that with a
  32-bit encoding the type's size "should be at least 32 bits"; Table
  4-17, "Settings for Calibrated FloatParameterType", p. 4-119, pairs
  each float encoding with a size at least its precision; Table 4-18,
  "Settings for Calibrated FloatParameterType from Integer", p. 4-120,
  gives the default 32 to an integer encoding of any size.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 25 in the manual
<tcs-xtce.html#reading-ambiguous-25>`__.

.. _ambiguous 108:

Ambiguous 108: What a NUL is in UTF-16 and UTF-32
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where a fixed-size string ends at its first NUL, as the schema's
default ``TerminationChar`` would make it (`contradictory 73`_), the
documents give that NUL as one byte, ``00``. In US-ASCII, the ISO and
Windows single-byte sets and UTF-8 a zero byte is the NUL character, and
every reading agrees. In UTF-16 a character is two bytes or four, and in
UTF-32 four, and most characters have a zero byte in them: ``A`` is
``00 41`` in UTF-16BE. The one-byte ``00`` there can be read as a zero
byte wherever it falls, which would end ``A`` before it starts, or as
the NUL character, U+0000, which is a zero code unit: two zero bytes in
UTF-16 and four in UTF-32, starting where a code unit starts. The
documents say only that the terminator is "null (00)", and give no rule
for a character set whose characters are wider than a byte, though the
Element Description's own example of a ``TerminationChar`` is the two
bytes ``0000``.

It is ambiguous rather than incomplete: the documents do give one rule
for every character set, a terminator of ``00``, and the issue is
which of two things that rule means in a wider one. No other tool
surveyed reads a single zero byte as the end of a UTF-16 or UTF-32
string.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, names UTF-8 and UTF-16 and a termination character, and nothing
  of how the two combine.
* XTCE 1.3 schema: ``SizeInBitsType``'s ``TerminationChar`` (line
  4238), of type ``hexBinary`` with ``default="00"``, whose annotation
  calls ``00`` null, "the default"; the ``Variable`` size's
  ``TerminationChar``\ s (lines 4279 and 4321), the same;
  ``StringEncodingType`` (line 4386), which lists UTF-16, UTF-16LE,
  UTF-16BE, UTF-32, UTF-32LE and UTF-32BE (lines 4395 to 4420).
* XTCE 1.2 specification: not addressed; 6.1.2.1, p. 7, as in 1.3.
* XTCE 1.2 schema: the same: ``TerminationChar`` (lines 3985, 4019 and
  4053), and ``StringEncodingType`` (line 4117), its UTF-16 and UTF-32
  values at lines 4126 to 4151.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TerminationChar`` (line 2253), with no default; its
  annotation says such a string usually ends at a null character. Its
  encodings are UTF-8 and UTF-16 (lines 2274 and 2275).
* 660.1-G-2: 4.3.2.2.5.5.2, "encoding Attribute", p. 4-28, lists the
  UTF-16 and UTF-32 encodings; 4.3.2.2.5.5.5,
  "SizeInBits/TerminationChar Element", p. 4-29, whose example
  terminator is the two bytes ``0000``, with nothing said of its
  character set.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 108 in the manual
<tcs-xtce.html#reading-ambiguous-108>`__.

.. _ambiguous 103:

Ambiguous 103: The fraction digits without ``maximumFractionDigits``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where a ``NumberFormat`` has no ``maximumFractionDigits``, the schema
says there is no upper bound, "such that all requires digits are used to
fully characterize the value". A float held as a binary double has two
sets of digits that do so: its exact value, every digit of its binary
fraction (0.1 is 0.1000000000000000055511151231257827021181583404541015625),
and the fewest decimal digits that read back as the same double (0.1).
Either can be read as "all required digits". A value of a 32-bit float
has fewest digits of its own as well (0.1), apart from those of the
double that holds it (0.10000000149011612).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``maximumFractionDigits``
  (line 5403), its annotation quoted above (line 5405).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (line 5048).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's
  ``maximumFractionDigits`` (line 2788), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 103 in the manual
<tcs-xtce.html#reading-ambiguous-103>`__.

Containers and streams
----------------------

.. _ambiguous 9:

Ambiguous 9: A container's ``SizeInBits``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``BinaryEncoding``/``SizeInBits`` "is only needed to "force"
the bit length of the container to be a fixed value". The Element
Description says that if the size the entries give is "also specified in
the BinaryEncoding/SizeInBits element, then the two values should match",
and its Table 4-19 that a derived container "gets parent's content if
specified". None says whether a base container's size is that of its own
entries or of the whole packet, derived containers' entries included.
Where the base container is concrete, and so a packet itself, nor does
any say whether its own packet takes the size alone, or shares it with
the packets of the containers derived from it.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472), its
  annotation (line 474): "provide the size (when it can't be derived)";
  ``ContainerBinaryDataEncodingType`` (line 3892), its ``SizeInBits`` (line
  3902), annotation (line 3904): "This is only needed to "force" the bit
  length of the container to be a fixed value.  In most cases, the entry
  list would define the size of the container."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 435 and
  437), the same annotation, is a ``BinaryDataEncodingType``, whose
  required ``SizeInBits`` (lines 3702 and 3704) is "Number of bits this
  value occupies on the stream"; no "force".
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 25,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 312 and
  314), the same annotation; ``BinaryDataEncodingType``'s ``SizeInBits``
  (line 2289), unannotated.
* 660.1-G-2: 4.3.4.7, "BinaryEncoding Element", p. 4-137: "used to
  explicitly set the size of the container"; 4.3.4.8.2, "EntryList Entry
  Pattern", p. 4-141: "If also specified in the BinaryEncoding/SizeInBits
  element, then the two values should match."; 4.3.4.9.5.2, "Inheritance
  Rules", Table 4-19, "Container Inheritance Rules", p. 4-153: the row
  "BinaryEncoding/SizeInContainer", "otherwise, child gets parent's content
  if specified". Also 9.3.2.5, "MetaCommand", p. 9-7: the example's
  ``PWHTMRPacket`` has a ``SizeInBits`` of 32, its own entries' alone,
  without the header it extends.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 9 in the manual
<tcs-xtce.html#reading-ambiguous-9>`__.

.. _ambiguous 10:

Ambiguous 10: The Check state
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The sync strategy's state machine: "Should a sync marker be missed in the
'Lock' state, the state machine will transition into the 'Check' state,
if the next sync marker is where it's expected within a specified number
of frames, then the state machine will transition back to the 'Lock'
state". That reads as one good marker within ``checkToLockGoodFrames``
frames; the attribute's name reads as that many good frames. Nor is it
said whether the marker found in Search counts towards
``verifyToLockGoodFrames``, or what a miss in Verify does.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SyncStrategyType`` (line 3074), its annotation (line
  3076): "Then it goes into the 'Verify' state until a specified number of
  successive good sync markers are found" and "if the next sync marker is
  where it's expected within a specified number of frames";
  ``verifyToLockGoodFrames`` (line 3081) and ``checkToLockGoodFrames``
  (line 3082), unannotated.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SyncStrategyType`` (lines 2931 and 2933),
  ``verifyToLockGoodFrames`` (line 2938), ``checkToLockGoodFrames`` (line
  2939).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 54 and
  55, reprints the 1.1 schema's annotation and attributes.
* XTCE 1.1 schema: the same, ``SyncStrategyType`` (lines 1839 and 1841),
  ``verifyToLockGoodFrames`` (line 1856), ``checkToLockGoodFrames`` (line
  1857).
* 660.1-G-2: not addressed; 4.3.6, "STREAMSET", p. 4-156, has only an
  example ``SyncStrategy``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 10 in the manual
<tcs-xtce.html#reading-ambiguous-10>`__.

.. _ambiguous 11:

Ambiguous 11: What ``reflectData`` reflects
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3, ``CRCType``'s ``reflectData`` is the "Endianness of the input
data, true=little, false=big", which reads as a byte order, while the same
type's annotation says ``reflectData`` and ``reflectRemainder`` "reverse
the bit order in the incoming data and/or the result", the usual meaning
in models of CRCs: the bits of each byte reflected. XTCE 1.2 has only the
second.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921):
  "reflectData and reflectRemainder may also be specified to reverse the
  bit order in the incoming data and/or the result."; ``reflectData``
  (line 3945), annotation (line 3947): "Endianness of the input data,
  true=little, false=big."; ``reflectRemainder`` (lines 3950 and 3952):
  "Endianness of the output data"; also a ``direction`` (line 3955) of
  ``BitOrderType``, "The direction to perform the CRC calculation."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its annotation (line 3737):
  "to reverse the bit order in the incoming data and/or the result";
  ``reflectData`` (line 3747) and ``reflectRemainder`` (line 3748),
  unannotated.
* XTCE 1.1 specification and schema: not addressed; the 1.1 schema's
  ``CRC`` (line 2525) has no reflection.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element", p.
  4-25: "Other CRC details may need to be stored in AncillaryData."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 11 in the manual
<tcs-xtce.html#reading-ambiguous-11>`__.

Why no option: reading ``reflectData`` as a byte order of the CRC's input would
need a word size to order the bytes within, and XTCE never gives one, so
reflecting the bits of each byte is the only reading that can be computed.
``reflectRemainder`` is a separate point, with its own option.

Differences between XTCE versions that bear on it: `1213-027
<xtce-version-differences.html#v1213-027>`__, `1213-028
<xtce-version-differences.html#v1213-028>`__.

.. _ambiguous 20:

Ambiguous 20: Which bits of a container a segment holds
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says of a ``ContainerSegmentRefEntry`` that "The
segment size is determined by reducing from the end of the referenced
container". That reads two ways: each segment holds the next bits of the
container from its start, and what is left at its end is the last, short
segment; or the segments are counted back from the container's end, so
that one holds its last bits and a short one, if any, its first. The
schema's annotation assumes "the first part of a container is first",
which says in what order segments come, not which bits of the container
a segment of a given ``order`` holds.

The two differ only in putting a container back together from its
segments, and there only when the segments add up to more than the
container, so that one of them holds fewer bits than its ``sizeInBits``:
the last by the first reading, the first by the second. Where they add
up to exactly its size, both give each segment the same bits.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerSegmentRefEntryType`` (line 506), its
  annotation (line 508): "An entry that is only a portion of a container
  indicating that the entire container must be assembled from other
  container segments. It is assumed that container segments happen
  sequentially in time, that is the first part of a container is
  first"; its ``sizeInBits`` (line 513).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ContainerSegmentRefEntryType`` (lines 469
  and 471).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 28 and
  29, reprints the annotation.
* XTCE 1.1 schema: the same, ``ContainerSegmentRefEntryType`` (lines 500
  and 502).
* 660.1-G-2: 4.3.4.8.6, "ContainerSegmentRefEntry", p. 4-143: "The
  segment size is determined by reducing from the end of the referenced
  container. If the referenced container's size underflows the specified
  segment, an error or warning should be produced."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 20 in the manual
<tcs-xtce.html#reading-ambiguous-20>`__.

.. _ambiguous 21:

Ambiguous 21: When a CRC's ``InitRemainder`` is applied
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 gives a CRC's ``InitRemainder`` as the value the shift register
holds before the CRC is computed, without saying which of the two usual
shift-register algorithms the register is in. In the direct algorithm,
the one table-driven code and the Rocksoft model of CRCs use (Ross N.
Williams, "A Painless Guide to CRC Error Detection Algorithms", 1993),
each data bit is combined with the bit shifted out of the top of the
register. In the augmented algorithm, which follows long division, the
data is shifted through the register, followed by ``width`` zero bits.
From zero the two give the same CRC; from any other value they don't.
CRC-16 of polynomial ``1021`` over the ASCII ``123456789``, from
``InitRemainder`` ``FFFF``, is ``29B1`` by the direct algorithm and
``E5CC`` by the augmented one, which is what the direct algorithm gives
from ``1D0F``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its ``InitRemainder`` (line
  3929, ``default="00"``), annotation (line 3931): "the initial value to
  set in the shift register before computing the CRC".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its ``InitRemainder`` (line
  3743), without an annotation of its own; the type's annotation (lines
  3736 and 3737) says only that there may be "an initial remainder".
* XTCE 1.1 specification and schema: not addressed; the 1.1 schema's
  ``CRC`` (line 2525) has no ``InitRemainder``.
* 660.1-G-2: not addressed; 4.3.2.2.5.3, "ErrorDetectCorrect Element", p.
  4-25: "Other CRC details may need to be stored in AncillaryData."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open crc-init``, with the resolutions ``reject`` (a CRC
whose ``InitRemainder`` isn't zero is refused, as only there do the
readings differ), ``direct-register`` (the direct algorithm, the one
tcs-xtce uses now) and ``augmented-register`` (the augmented
algorithm). See `Not implemented in the manual
<tcs-xtce.html#planned-ambiguous-21>`__.

Differences between XTCE versions that bear on it: `1112-102
<xtce-version-differences.html#v1112-102>`__, `1213-032
<xtce-version-differences.html#v1213-032>`__.

.. _ambiguous 24:

Ambiguous 24: Which container a packet is when its base isn't abstract
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A sequence container that isn't abstract is one a packet can be, and so
is a container derived from it. Where the derived container's
``RestrictionCriteria`` hold for a packet, the packet fits both: it
holds the base's entries, and the derived container's too. The documents
say an abstract container is never itself a packet, and describe a
concrete one as extending containers that are "probably abstract", but
say nothing of which container a packet is when a base that isn't
abstract and a container derived from it both fit: the derived one, the
base, or both at once.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType`` (line 641), its annotation
  (line 643): "Sequence containers may be marked as "abstract", when
  this occurs an instance of it cannot itself be created"; its
  ``abstract`` (line 659), default ``false``; nothing on a base that
  isn't abstract.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SequenceContainerType`` (line 604), its
  ``abstract`` (line 622).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 25,
  reprints the annotation: "Parent sequence containers may be marked as
  "abstract"".
* XTCE 1.1 schema: ``SequenceContainerType``'s ``abstract`` (line 351),
  without a default.
* 660.1-G-2: 4.3.4.3, "abstract Attribute", p. 4-134; 4.3.4.9.5.2,
  "Inheritance Rules", p. 4-152: "Abstract containers do not create
  concrete instances or new entities themselves"; 5.2.4, "The Concrete
  Container", p. 5-2: concrete containers "extend other containers
  (which are probably abstract)"; none says which container a packet is
  when its base isn't abstract.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 24 in the manual
<tcs-xtce.html#reading-ambiguous-24>`__.

.. _ambiguous 107:

Ambiguous 107: Values for the copies of a repeated entry
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An entry with a ``RepeatEntry`` appears in the packet as many times as
its ``Count`` says, whether that is fixed or another value gives it, in
telemetry and in commands alike. Whoever encodes such a packet has to
give the copies their values, and the documents can be read two ways:
the copies are values of their own, one for each copy, or they are one
value repeated, the same in every copy. The schema says the same entry
is "reported more than once" and that the ``RepeatType`` describes how
an entry is "identically repeated", which reads as one value written
again as readily as one layout used again; it also says the copies are
not to be taken as an array. The Green Book calls them super-sampled
values, samples taken over time, which suggests a value for each copy,
but it is not normative. Decoding gives each copy the bits it holds
under either reading; only encoding differs.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 682 and
  684): "the same entry is reported more than once in the container and
  has the same physical meaning. This should not be construed to be
  equivalent to arrays"; ``ArgumentSequenceEntryType``'s (lines 719 and
  721), the same; ``RepeatType`` (lines 5549 and 5551): "how an Entry is
  identically repeated"; ``ArgumentRepeatType`` (line 5566).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same ``RepeatEntry`` annotations (lines 645 and
  647, 682 and 684); ``RepeatType`` (lines 5194 and 5196), which gives
  only a count of repeated structures.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 385 and
  387), which says only that the entry repeats itself; ``RepeatType``
  (lines 2913 and 2915).
* 660.1-G-2: 4.3.4.8.10, "EntryList", p. 4-140, and 4.3.4.8.10.3.1,
  "General" (of "RepeatEntry"), p. 4-148, describe a repeated entry as a
  super-sampled or super-commutated parameter, its copies "samples of
  the same memory location over time"; 5.3.3, "RepeatEntry", p. 5-7,
  says the same of a parameter or container. None says what an encoder
  is given for the copies.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 107 in the manual
<tcs-xtce.html#reading-ambiguous-107>`__.

.. _ambiguous 109:

Ambiguous 109: What ``reflectRemainder`` does to a CRC's remainder
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3, ``CRCType``'s annotation says ``reflectRemainder`` reverses
the bit order of the result, while the attribute's own annotation calls
it the "Endianness of the output data". Reversing the remainder's bits,
as the usual model of CRCs does, and putting its bytes in the other
order give different checksums on every CRC of 2 bits or more: on one
byte, a byte order changes nothing, while reflecting it changes its
bits. A remainder that isn't a whole number of bytes has no byte order.
The same point for ``reflectData`` is `ambiguous 11`_, where a byte
order can't be computed; here it can. XTCE 1.2 has only the bit reading.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921):
  "reflectData and reflectRemainder may also be specified to reverse the
  bit order in the incoming data and/or the result."; ``FinalXOR``
  (line 3934), added "to the final shift register value before output";
  ``reflectRemainder`` (line 3950), annotation (line 3952): "Endianness
  of the output data, true=little, false=big."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its annotation (line 3737):
  "to reverse the bit order in the incoming data and/or the result";
  ``reflectRemainder`` (line 3748), unannotated.
* XTCE 1.1 specification and schema: not addressed; the 1.1 schema's
  ``CRC`` (line 2525) has no reflection.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 109 in the manual
<tcs-xtce.html#reading-ambiguous-109>`__.

.. _ambiguous 114:

Ambiguous 114: What ``badFramesToAutoInvert`` counts
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A fixed frame stream's ``AutoInvert`` inverts the incoming bits when the
sync pattern isn't found. Its annotation speaks of searching "for some
number of bits", while its attribute ``badFramesToAutoInvert`` counts
frames: frames' worth of bits searched without finding the pattern, or
frames found bad, such as failed attempts to verify a pattern found,
which invert the stream after different stretches of data. Nor does
anything say whether losing the lock later undoes the inversion.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AutoInvertType`` (line 2932), its annotation (line
  2934) and ``badFramesToAutoInvert`` (line 2939), default 1024; a
  ``SyncStrategy``'s ``AutoInvert`` (line 3079).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``AutoInvertType`` (line 2789) and
  ``badFramesToAutoInvert`` (line 2796), the same.
* XTCE 1.1 specification: not addressed outside the reprinted schema.
* XTCE 1.1 schema: ``AutoInvert`` (line 1844), the same annotation, and
  ``badFramesToAutoInvert`` (line 1852).
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `ambiguous 10`_, the Check state, and `undefined 29`_, a
stream's other settings.

tcs-xtce's reading: `ambiguous 114 in the manual
<tcs-xtce.html#reading-ambiguous-114>`__.

Commands
--------

.. _ambiguous 12:

Ambiguous 12: Which names share a namespace
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The two ``ParameterSet``\ s are "built independently but from a single
namespace", and the schema's ``containerNameKey`` makes names unique
across the ``ContainerSet`` and the ``CommandContainerSet``, but neither
specification nor schema says whether a ``MetaCommand``'s own
``CommandContainer`` name is in that namespace, so a reference to a
container name may find either. The Element Description settles it: it
lists "TelemetryMetaData/ContainerSet, CommandMetaData/CommandContainerSet,
and MetaCommand/CommandContainer" as sharing one namespace per
SpaceSystem. The schema doesn't contradict that, as its key checks only
some of the names the namespace holds and nowhere allows two of one name;
but its annotation of ``MetaCommandType`` calls a meta-command's
``CommandContainer`` private, "not visible to other containers", which
bears on what a reference may name (`contradictory 23`_), not on which
names may be the same. Followed as the Element Description gives it, the
issue is resolved.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15: "Each MetaCommand may have one CommandContainer", nothing on its
  name.
* XTCE 1.3 schema: ``SpaceSystem``'s ``containerNameKey`` (line 81), its
  selector (line 85) joins ``xtce:TelemetryMetaData/xtce:ContainerSet/*``
  and ``xtce:CommandMetaData/xtce:CommandContainerSet/*``;
  ``ParameterSetType`` (line 5492), its annotation (line 5494): "so that
  each may be built independently but from a single namespace";
  ``MetaCommandType`` (line 2037), its annotation (line 2039): "A
  MetaCommand's CommandContainer is private except as referred to in
  BaseMetaCommand".
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.3, p. 15.
* XTCE 1.2 schema: the same, ``containerNameKey`` (lines 81 and 85),
  ``ParameterSetType`` (lines 5137 and 5139), ``MetaCommandType`` (lines
  1973 and 1975).
* XTCE 1.1 specification: A.2, "Schema Text", p. 21, reprints the 1.1
  schema's ``containerNameKey``; p. 71: "each may be built independently",
  nothing on a namespace.
* XTCE 1.1 schema: ``containerNameKey`` (line 82), its selector (line 86):
  ``xtce:TelemetryMetaData/ContainerSet/*`` and
  ``xtce:CommandMetaData/ContainerSet/*``; ``ParameterSetType`` (lines 2838
  and 2840): "each may be built independently".
* 660.1-G-2: 3.3.1, "GENERAL", p. 3-2: "Per SpaceSystem, many
  NameReferences share a common namespace that is enforced by the 'keys'";
  3.3.2, "SHARED NameReference NAMESPACES", p. 3-2: "The following share
  namespaces", including "TelemetryMetaData/ContainerSet,
  CommandMetaData/CommandContainerSet, and MetaCommand/CommandContainer."
* 660.0-B-2: as XTCE 1.2, p. 25, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 12 in the manual
<tcs-xtce.html#reading-ambiguous-12>`__.

.. _ambiguous 19:

Ambiguous 19: Whether a block and a meta-command may share a name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The XTCE 1.2 and 1.3 schemas make the names of a SpaceSystem's
``MetaCommand``\ s unique, and those of its ``BlockMetaCommand``\ s,
with a key each, so a ``MetaCommand`` and a ``BlockMetaCommand`` may
share a name. But the annotation of ``MetaCommandSetType`` says
"Duplicates are invalid based on the name attribute of MetaCommand and
BlockMetaCommand", which may mean one set of names for both, and the
XTCE 1.1 schema's single key covers every element of the
``MetaCommandSet``. A step's ``metaCommandRef`` then may find either.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``metaCommandNameKey`` (line 53) and
  ``blockMetaCommandNameKey`` (line 99); ``MetaCommandSetType`` (lines
  1990 and 1992): "Duplicates are invalid based on the name attribute of
  MetaCommand and BlockMetaCommand."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 53, 99, 1926 and 1928.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``metaCommandNameKey`` (line 54), whose selector (line
  58) is ``xtce:MetaCommandData/MetaCommandSet/*``.
* 660.1-G-2: not addressed; 3.3.2, "SHARED NameReference NAMESPACES",
  p. 3-2, lists neither.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 19 in the manual
<tcs-xtce.html#reading-ambiguous-19>`__.

Differences between XTCE versions that bear on it: `1112-438
<xtce-version-differences.html#v1112-438>`__.

.. _ambiguous 110:

Ambiguous 110: Whether a ``BlockMetaCommand`` is one packet or one per step
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``BlockMetaCommand`` groups meta-commands into an ordered list of
steps, each with its argument values. The schema calls it "an ordered
grouping of MetaCommands" and a command "that includes more than one
atomic MetaCommand definition"; the Element Description says "Often,
block commands are sent as one unit." Neither says whether that unit is
one packet joining every step's packet, or the steps' own packets sent
one after another: a block of two steps is two packets under one
reading and one packet under the other.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BlockMetaCommandType`` (line 1780), its
  annotation (line 1782); ``MetaCommandSetType``'s ``BlockMetaCommand``
  (line 2009), its annotation (line 2011); ``MetaCommandStepListType``
  (line 2016).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BlockMetaCommandType`` (line 1721) and
  ``MetaCommandStepListType`` (line 1952).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BlockMetaCommand`` (line 156): "simply a list of
  individual MetaCommands".
* 660.1-G-2: 4.4.5.4.3, "BlockMetaCommand Element", p. 4-180, as
  quoted, with an example block.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 110 in the manual
<tcs-xtce.html#reading-ambiguous-110>`__.

Alarms, algorithms and names
----------------------------

.. _ambiguous 13:

Ambiguous 13: Inclusive bounds of alarm ranges
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

For ``rangeForm="outside"``, "each min, max pair are a range: (-inf, min)
or (-inf, min], and [max, inf) or (max, inf)", without saying which
attribute gives which: whether ``minInclusive`` puts the bound in the
alarm range or in the range inside it. The Element Description reads
``minInclusive="-5"`` and ``maxInclusive="5"`` as "the normal range is -5
< x < 5", so inclusive bounds are in alarm, and says "the 'min'
specification always implies that it 'points' towards -Infinity". Read as
the closed range [min, max], as ``FloatRangeType``'s "including itself"
suggests, a value at an inclusive bound is normal.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmRangesType`` (line 5758), its ``rangeForm``
  (line 5791), annotation (line 5793): "This means each min, max pair are a
  range: (-inf, min) or (-inf, min], and [max, inf) or (max, inf)";
  ``AlarmMultiRangesType`` (lines 5835 and 5837): "outside -- (-inf, min)
  or (-inf,min] and [max, +inf) or (max,+inf)"; ``FloatRangeType`` (line
  6106): ``minInclusive`` (lines 6111 and 6113), "Minimum decimal/real
  number value including itself."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``AlarmRangesType`` (line 5378), its ``rangeForm``
  (lines 5411 and 5413), gives only the order of the bands, without
  intervals; ``FloatRangeType`` (lines 5688 and 5693) as XTCE 1.3.
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 74,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``AlarmRangesType`` (lines 2998 and 3000): "The ranges
  given are valid for numbers lower than the min and higher than the max
  values"; ``FloatRangeType`` (line 3048), its attributes "borrowed from
  the W3C schema language" (line 3050).
* 660.1-G-2: 4.3.2.3.7.2.1, "rangeForm - Outside Alarms", p. 4-58: "the
  normal range is -5 < x < 5;", p. 4-59: "the warning range is -20 < x <=
  -5 and 5 <= x < 20;" and "In XTCE, the 'min' specification always
  implies that it 'points' towards -Infinity"; 4.3.2.3.8.1,
  "AlarmMultiRange--rangeForm", p. 4-64: for outside, "(-inf, min];",
  "(-inf, min);", "[max, inf);" and "(max, inf);".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 13 in the manual
<tcs-xtce.html#reading-ambiguous-13>`__.

Differences between XTCE versions that bear on it: `1213-159
<xtce-version-differences.html#v1213-159>`__, `1213-160
<xtce-version-differences.html#v1213-160>`__, `1213-161
<xtce-version-differences.html#v1213-161>`__.

.. _ambiguous 14:

Ambiguous 14: What ``disabled`` cuts short
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An alarm's ``disabled``: "When true, this leaves the alarm definition empty
for the parameter and also short circuits the remaining context matches
and the default so no alarm is active on the parameter". A disabled
context alarm may disable the parameter's alarm whether or not its match
holds, or only when it is the one chosen.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), its ``disabled`` (line
  5827), annotation (line 5829): "short circuits the remaining context
  matches and the default".
* XTCE 1.2 and 1.1 specifications: not addressed.
* XTCE 1.2 schema: not addressed; ``AlarmType`` (line 5419) has no
  ``disabled``.
* XTCE 1.1 schema: not addressed; ``AlarmType`` (line 3010) has no
  ``disabled``.
* 660.1-G-2: not addressed.
* 660.0-B-2: not addressed (the XTCE 1.2 schema has no ``disabled``).

tcs-xtce's reading: `ambiguous 14 in the manual
<tcs-xtce.html#reading-ambiguous-14>`__.

Differences between XTCE versions that bear on it: `1213-142
<xtce-version-differences.html#v1213-142>`__.

.. _ambiguous 15:

Ambiguous 15: Algorithms of one name defined in place
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm may be defined where it is used: a ``CustomAlgorithm`` in a
criterion, a ``CustomAlarm``'s ``InputAlgorithm``, a transform's or a
checksum's algorithm. The schema keeps the names of an ``AlgorithmSet``'s
algorithms unique in a SpaceSystem, but not those of algorithms defined in
place, so two of them, in one SpaceSystem, may have one name. Whether they
are then one algorithm, whose code is supplied once, or two that happen to
share a name, nothing says; nor whether one defined in place may share a
name with one of the ``AlgorithmSet``'s. The schema's note on algorithms
says that "the name of the algorithm may be a java class, a function in a
shared library, an external program or some other reference to an outside
algorithm": where the name is that reference, algorithms of one name are
one algorithm, the same code; but the note doesn't say that a name always
is one.

Locations:

* XTCE 1.3 specification: 6.1.2.6, "AlgorithmSet", p. 11: "An
  AlgorithmSet is an unordered collection of Algorithms"; nothing on
  algorithms defined in place, or on their names.
* XTCE 1.3 schema: ``algorithmNameKey`` (line 60), whose selector (line
  64) is ``AlgorithmSet/*`` alone; ``CustomAlgorithm`` in criteria (lines
  1913, 5270) and in an argument's criteria (line 1659), and
  ``CustomAlarmType``'s ``InputAlgorithm`` (line 4727), outside it; the
  annotation on algorithms (line 2471), "the name of the algorithm may be
  ... some other reference to an outside algorithm".
* XTCE 1.2 specification: 6.1.2.6, "AlgorithmSet", p. 11: the same.
* XTCE 1.2 schema: the same key (line 60), selector (line 64), and
  annotation (line 2361).
* XTCE 1.1 specification: 7.1.2.6, "AlgorithmSet", p. 12: the same; the
  schema's annotation on algorithms, which the specification reproduces,
  p. 47.
* XTCE 1.1 schema: the same key (line 61), selector (line 65), and
  annotation (line 1444).
* 660.1-G-2: 3.3.2, "Shared NameReference Namespaces", p. 3-2: the
  namespaces the schema's keys share, among which algorithms aren't;
  Annex B, "Keys", p. B-1: ``algorithmNameKey``, selecting
  ``AlgorithmSet/*`` alone. Nothing on algorithms defined in place.
* 660.0-B-2: 6.1.2.6, "AlgorithmSet", p. 21: XTCE 1.2's text.

tcs-xtce's reading: `ambiguous 15 in the manual
<tcs-xtce.html#reading-ambiguous-15>`__.

.. _ambiguous 16:

Ambiguous 16: Which SpaceSystems an algorithm's name spans
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Where algorithms of one name are one algorithm, the same code (see
`ambiguous 15`_), two SpaceSystems may each define an algorithm of that
name in place. If the name is the reference to the code outside the
document, as the schema's note on algorithms allows, the two are one
algorithm wherever they are: the name spans the mission. If the name is
a name within its SpaceSystem, as every other name in a document is, and
as the schema's key on the ``AlgorithmSet``'s names is, they are two
algorithms. Nothing says which.

Locations:

* XTCE 1.3 specification: 6.1.2.6, "AlgorithmSet", p. 11: nothing on
  algorithms defined in place, or on their names.
* XTCE 1.3 schema: ``algorithmNameKey`` (line 60), which keeps the
  ``AlgorithmSet``'s names unique within one SpaceSystem only; the
  annotation on algorithms (line 2471), "the name of the algorithm may be
  ... some other reference to an outside algorithm".
* XTCE 1.2 specification: as XTCE 1.3, p. 11.
* XTCE 1.2 schema: the same key (line 60) and annotation (line 2361).
* XTCE 1.1 specification: 7.1.2.6, "AlgorithmSet", p. 12; the schema's
  annotation, which the specification reproduces, p. 47.
* XTCE 1.1 schema: the same key (line 61) and annotation (line 1444).
* 660.1-G-2: 3.3.2, "Shared NameReference Namespaces", p. 3-2: names are
  unique within their SpaceSystem; Annex B, "Keys", p. B-1:
  ``algorithmNameKey``. Nothing on a name that refers outside the
  document.
* 660.0-B-2: 6.1.2.6, "AlgorithmSet", p. 21: XTCE 1.2's text.

tcs-xtce's reading: `ambiguous 16 in the manual
<tcs-xtce.html#reading-ambiguous-16>`__.

.. _ambiguous 17:

Ambiguous 17: Whether the name or an ``ExternalAlgorithmSet`` says which code an algorithm is
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm may have an ``ExternalAlgorithmSet``, each of whose
``ExternalAlgorithm`` elements has an ``implementationName`` and an
``algorithmLocation``: a "Set of references to external algorithms",
which "are usually unique to a ground system type", several "because
XTCE documents may be used across multiple ground systems". The
Element Description's example gives ``implementationName="Java"`` and
an ``algorithmLocation`` that is a URL of the code. The schema's note
on algorithms says the algorithm's name may be the reference to the
code, too. Where both are given and disagree -- one name with different
external algorithms, or one external algorithm under two names -- nothing
says which tells what code the algorithm is.

Locations:

* XTCE 1.3 specification: 6.1.2.6.2, "SimpleAlgorithm", p. 11: "Set of
  names to external algorithms (which be really be Java class files,
  DLLs, scripts, etc.)", "so one XTCE file can be used across multiple
  platforms".
* XTCE 1.3 schema: ``ExternalAlgorithmType`` (line 2574), its
  ``implementationName`` (line 2578) and ``algorithmLocation``;
  ``SimpleAlgorithmType``'s annotation (line 2736) and its
  ``ExternalAlgorithmSet`` (line 2742); the annotation on algorithms
  (line 2471).
* XTCE 1.2 specification: 6.1.2.6.2, "SimpleAlgorithm", p. 11: the same.
* XTCE 1.2 schema: ``ExternalAlgorithmType`` (line 2439),
  ``implementationName`` (line 2443); ``SimpleAlgorithmType``'s
  annotation (line 2593) and ``ExternalAlgorithmSet`` (line 2599); the
  annotation on algorithms (line 2361).
* XTCE 1.1 specification: 7.1.2.6.2, "SimpleAlgorithm", p. 12: "Set of
  names to external algorithms (Java class files, DLLs, scripts, etc.)";
  the schema's annotations, which it reproduces, pp. 47-48.
* XTCE 1.1 schema: ``SimpleAlgorithmType``'s annotation (line 1448), its
  ``ExternalAlgorithmSet`` (line 1465) and ``implementationName`` (line
  1473); the annotation on algorithms (line 1444).
* 660.1-G-2: 3.4.3.5, "CustomAlgorithm Element", p. 3-16: the example,
  an ``ExternalAlgorithm`` with ``implementationName="Java"`` and an
  ``algorithmLocation`` URL.
* 660.0-B-2: 6.1.2.6.2, "SimpleAlgorithm", p. 21: XTCE 1.2's text.

tcs-xtce's reading: `ambiguous 17 in the manual
<tcs-xtce.html#reading-ambiguous-17>`__.

.. _ambiguous 26:

Ambiguous 26: Whether the middle of an outside ``AlarmMultiRanges`` range is normal
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Range`` of an ``AlarmMultiRanges`` whose ``rangeForm`` is
``outside``, the schema's default for it, puts in alarm the values below
its minimum and above its maximum. The documents leave open what the
values between the two are. The schema's note on ``rangeForm`` describes
the outside form as a run of levels with normal in the middle, so those
values would be normal. Its note on ``AlarmMultiRanges`` says values in
no range are non-normal, and the outside form's range, as both that note
and the Element Description spell it out, is only the two stretches
beyond the bounds; so those values, where no other range covers them,
would be in no range, and not normal, at a level `undefined 43`_ leaves
open. The readings differ on every such value the type can have.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmMultiRangesType`` (lines 5835 and 5837) and its
  ``Range`` (lines 5842 and 5844): the outside form is the two stretches
  "(-inf, min) or (-inf,min] and [max, +inf) or (max,+inf)", and
  "Ranges within the value spectrum non-specified are non-normal";
  ``MultiRangeType`` (lines 6154 and 6156), "a 'barber pole'
  definition", and its ``rangeForm`` (lines 6160 and 6162), ``outside``
  by default, a run of levels from severe below through normal to severe
  above.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmMultiRangesType`` (lines 5452 and
  5454; ``Range``, lines 5459 and 5461), without the intervals;
  ``MultiRangeType`` (lines 5736 and 5738) and its ``rangeForm`` (lines
  5742 and 5744), the run of levels alone.
* XTCE 1.1 specification and schema: not addressed; there is no
  ``AlarmMultiRanges``.
* 660.1-G-2: 4.3.2.3.8.1, "AlarmMultiRange--rangeForm", p. 4-64: for
  outside, the ranges are the stretches below the minimum and above the
  maximum, and nothing is said of the values between them; 4.3.2.3.8,
  "MultiRange", p. 4-62: the most severe range gives the level.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 26 in the manual
<tcs-xtce.html#reading-ambiguous-26>`__.

.. _ambiguous 104:

Ambiguous 104: What counts as an update for an ``OnParameterUpdateTrigger``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``OnParameterUpdateTrigger`` runs its algorithm when its parameter
is updated "with a new value". That can be read as every value
received, a sample equal to the last one included, or as only a value
that differs from the last, which XTCE 1.1's wording, a parameter that
"upon change" starts the algorithm, favours. Nor is it said whether an
update made by an algorithm's output, or by a command's
``ParameterToSet``, counts as one.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers fire on "new parameter or container instance".
* XTCE 1.3 schema: ``OnParameterUpdateTriggerType`` (lines 2705 and
  2707), a trigger for when the parameter "is updated (processed) with
  a new value"; ``TriggerSetType``'s ``OnParameterUpdateTrigger``
  (line 2764), "when a Parameter update is received".
* XTCE 1.2 specification: 6.1.2.6.5, p. 11, the same.
* XTCE 1.2 schema: the same, lines 2562 and 2564.
* XTCE 1.1 specification: 7.1.2.6.5, p. 13, the same.
* XTCE 1.1 schema: ``TriggerSetType``'s ``OnParameterUpdateTrigger``
  (line 1639): a parameter that "upon change" starts the algorithm,
  "when it changes".
* 660.1-G-2: not addressed beyond the example in 5.11, p. 5-31.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 104 in the manual
<tcs-xtce.html#reading-ambiguous-104>`__.

.. _ambiguous 105:

Ambiguous 105: An ``OnContainerUpdateTrigger`` on a base container
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``OnContainerUpdateTrigger`` runs its algorithm when its container
is updated or received. Where that container is one others derive from,
abstract or not, a packet of a derived container is that container too,
by inheritance, or it isn't the one named. An abstract container is
never received itself, so read the second way a trigger on one never
fires. The Element Description answers the same question for a
Service's containers, where an abstract container stands for all those
derived from it and any other for itself alone; it says nothing of
triggers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``OnContainerUpdateTriggerType`` (lines 2677 and
  2679), a trigger for when the container "is updated (processed)",
  and its ``containerRef`` (lines 2684 and 2686), "the Container whose
  update/receipt triggers this algorithm".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2534 and 2536.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TriggerSetType``'s ``OnContainerUpdateTrigger``
  (line 1645), without an annotation.
* 660.1-G-2: 4.5.1, "General" (of the ServiceSet), p. 4-182: a
  Service's reference to an abstract container includes every container
  derived from it, and one to another container that container only.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 105 in the manual
<tcs-xtce.html#reading-ambiguous-105>`__.

.. _ambiguous 106:

Ambiguous 106: An algorithm's ``triggerContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CustomAlgorithm``'s ``triggerContainer`` names the "First telemetry
container from which the output parameter should be calculated", and
nothing more is said. It may be another trigger, a container the
algorithm's inputs must come from, or the first container to wait for
before the algorithm runs at all; each gives different outputs, and
none is plainly meant.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``InputOutputTriggerAlgorithmType``'s
  ``triggerContainer`` (lines 2624 and 2626).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2489 and 2491.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1561 and 1563.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 106 in the manual
<tcs-xtce.html#reading-ambiguous-106>`__.

Contradictory
=============

Bit layout
----------

.. _contradictory 1:

Contradictory 1: A character set's own byte order and ``byteOrder``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``UTF-16LE``, ``UTF-16BE``, ``UTF-32LE`` and ``UTF-32BE`` fix a byte order,
and a string's encoding also has a ``byteOrder``, which may give the other;
the Element Description says this "may conflict with the byteOrder
attribute which should elicit at least a warning". In XTCE 1.2 and 1.3
``byteOrder`` has a default, ``mostSignificantByteFirst``, so an encoding
without one has that byte order, and ``UTF-16LE`` or ``UTF-32LE`` without
one conflicts with it too. Likewise "With UTF-16, encoded bits must be
prepended with a Byte Order Mark", and the same of ``UTF-32``, whose mark
gives the order too and may differ from ``byteOrder``. Nothing says which
wins. XTCE 1.1 has no ``byteOrder`` attribute, and its ``encoding`` has
no character set with a byte order of its own, so the conflict can't
arise in it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet", p.
  7, names only "UTF-8 or UTF-16" (see `contradictory 4`_).
* XTCE 1.3 schema: ``StringEncodingType`` (line 4386): ``UTF-16`` (lines
  4395 and 4397): "encoded bits must be prepended with a Byte Order Mark.
  This mark indicates whether the data is encoded in big or little
  endian."; ``UTF-16LE`` (lines 4400 and 4402): "will always be represented
  as little endian"; likewise ``UTF-16BE`` (line 4405), ``UTF-32`` (line
  4410), ``UTF-32LE`` (line 4415) and ``UTF-32BE`` (line 4420);
  ``DataEncodingType``'s ``byteOrder`` (line 3992), with
  ``default="mostSignificantByteFirst"``, so an encoding without one has
  that order.
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``StringEncodingType`` (line 4117), ``UTF-16``
  (lines 4126 and 4128) to ``UTF-32BE`` (lines 4151 and 4153);
  ``byteOrder`` (line 3760), with the same default.
* XTCE 1.1 specification: not addressed; 7.1.2.1, "ParameterTypeSet", p.
  9: "UTF-8 or UTF-16".
* XTCE 1.1 schema: not addressed; ``StringDataEncodingType``'s
  ``encoding`` (line 2271) is ``UTF-8`` or ``UTF-16`` with no mention of
  a mark, and the byte order is the ``ByteOrderList`` element (line 2153),
  whose annotation (line 2155) says "If not included, it is assumed that
  the most significant byte is first, least significant byte last."; it
  has no ``byteOrder`` attribute.
* 660.1-G-2: 4.3.2.2.5.5.2, "encoding Attribute", p. 4-28: "Where the byte
  order is applicable, it may conflict with the byteOrder attribute which
  should elicit at least a warning in any implementation."; 4.3.2.4.2.7.2,
  "Encoding Attribute", p. 4-70: "some have byte order marks or other meta
  data that should be accounted for in the size."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 1 in the manual
<tcs-xtce.html#reading-contradictory-1>`__.

Differences between XTCE versions that bear on it: `1112-200
<xtce-version-differences.html#v1112-200>`__.

.. _contradictory 2:

Contradictory 2: A container's ``BinaryEncoding``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.1 and 1.2 a container's ``BinaryEncoding`` is a
``BinaryDataEncodingType``, with a bit order and a byte order. The Element
Description says "It has the same content as BinaryDataEncoding" and "The
Container/BinaryEncoding/@bitOrder and BinaryEncoding/ByteOrderList should
be ignored." XTCE 1.3 gives it a ``ContainerBinaryDataEncodingType``
without either, as the Element Description has it, but its annotation
still says it may "change byte order".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472), its
  annotation (line 474): "May be used to indicate error detection and
  correction, change byte order"; ``ContainerBinaryDataEncodingType`` (line
  3892) has ``ErrorDetectCorrect``, ``SizeInBits`` and the transform
  algorithms only, no ``bitOrder`` or ``byteOrder``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 435 and
  437), the same annotation, is a ``BinaryDataEncodingType`` (line 3695),
  which extends ``DataEncodingType``, with ``bitOrder`` (line 3759) and
  ``byteOrder`` (line 3760).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 25,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 312 and
  314), the same annotation, is a ``BinaryDataEncodingType`` (line 2282),
  with ``DataEncodingType``'s ``ByteOrderList`` (line 2153) and
  ``bitOrder`` (line 2159).
* 660.1-G-2: 4.3.4.7, "BinaryEncoding Element", p. 4-137: "It has the same
  content as BinaryDataEncoding."; its NOTE 1: "The
  Container/BinaryEncoding/@bitOrder and BinaryEncoding/ByteOrderList
  should be ignored."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 2 in the manual
<tcs-xtce.html#reading-contradictory-2>`__.

Differences between XTCE versions that bear on it: `1213-073
<xtce-version-differences.html#v1213-073>`__, `1213-074
<xtce-version-differences.html#v1213-074>`__.

.. _contradictory 3:

Contradictory 3: The form of a byte order list
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.1 has a ``ByteOrderList`` element of ``Byte`` elements, each with a
``byteSignificance``; XTCE 1.2 and 1.3 have instead a ``byteOrder``
attribute holding ``mostSignificantByteFirst``,
``leastSignificantByteFirst`` or a comma-separated list of significances.
The Element Description says the element "has been reworked in XTCE 1.2 to
be a text-based attribute", but its example, and its note on containers,
still use the element.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "The byte
  order in the case of multi byte integers can also be specified", without
  its form.
* XTCE 1.3 schema: ``DataEncodingType``'s ``byteOrder`` attribute (line
  3992) of ``ByteOrderType`` (line 4603), a union of
  ``ByteOrderCommonType`` (line 4609) and ``ByteOrderArbitraryType`` (line
  4618), a pattern of comma-separated numbers; no ``ByteOrderList``.
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``byteOrder`` (line 3760), ``ByteOrderType``
  (line 4329), ``ByteOrderCommonType`` (line 4335),
  ``ByteOrderArbitraryType`` (line 4344).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8, as XTCE 1.3;
  A.2, "Schema Text", p. 60, reprints the 1.1 schema's ``ByteOrderList``.
* XTCE 1.1 schema: ``DataEncodingType``'s ``ByteOrderList`` element (line
  2153) of ``ByteOrderType`` (line 2363), "An ordered list of bytes where
  the order of the bytes is in stream order".
* 660.1-G-2: 4.3.2.2.5.4, "ByteOrder Attribute", p. 4-25: "The
  ByteOrderList element has been reworked in XTCE 1.2 to be a text-based
  attribute.", then the example ``<xtce:ByteOrderList>`` with
  ``<xtce:Byte byteSignificance="2"/>`` (pp. 4-25 and 4-26); 4.3.4.7,
  "BinaryEncoding Element", p. 4-137: "BinaryEncoding/ByteOrderList".
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 3 in the manual
<tcs-xtce.html#reading-contradictory-3>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema has only the ``byteOrder`` attribute (line 3992), into
which the Element Description itself says the element was reworked (4.3.2.2.5.4,
p. 4-25); XTCE 1.1's ``ByteOrderList`` matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-089
<xtce-version-differences.html#v1112-089>`__, `1112-090
<xtce-version-differences.html#v1112-090>`__, `1112-091
<xtce-version-differences.html#v1112-091>`__, `1112-151
<xtce-version-differences.html#v1112-151>`__, `1112-152
<xtce-version-differences.html#v1112-152>`__, `1112-197
<xtce-version-differences.html#v1112-197>`__, `1112-203
<xtce-version-differences.html#v1112-203>`__, `1112-204
<xtce-version-differences.html#v1112-204>`__.

.. _contradictory 4:

Contradictory 4: The character sets
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text says a string encoding "specifies the bit order,
the encoding (UTF-8 or UTF-16)"; the XTCE 1.2 and 1.3 schemas have ten
character sets, which the Element Description lists, and the schema's own
annotation on them lists seven. XTCE 1.1's text and schema agree on two.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "StringEncoding: specifies the bit order, the encoding (UTF-8 or
  UTF-16)".
* XTCE 1.3 schema: ``StringEncodingType`` (line 4386), ten values (lines
  4391 to 4420), ``US-ASCII`` to ``UTF-32BE``; its annotation (line 4388)
  names seven, ending "UTF-16BE (Unicode Big Endian)".
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``StringEncodingType`` (lines 4117, 4119 and
  4122 to 4151).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9, the same
  words; A.2, "Schema Text", p. 61, reprints the 1.1 schema's two.
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``encoding`` (line 2271):
  ``UTF-8`` and ``UTF-16`` only (lines 2274 and 2275), agreeing with its
  text.
* 660.1-G-2: 4.3.2.2.5.5.2, "encoding Attribute", p. 4-28, and
  4.3.2.4.2.7.2, "Encoding Attribute", p. 4-70: the ten, from "US-ASCII;"
  to "UTF-32BE."
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 4 in the manual
<tcs-xtce.html#reading-contradictory-4>`__.

Why no option: the XTCE 1.3 schema's enumeration (lines 4391 to 4420) is the
list of values a document may hold, and the Element Description lists the same
ten (4.3.2.2.5.5.2, p. 4-28); the text's "(UTF-8 or UTF-16)" (6.1.2.1, p. 7) is
unchanged from XTCE 1.1, whose schema had only those two.

.. _contradictory 5:

Contradictory 5: A location example
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description puts a parameter "44 bits past the end of" a
16-bit one starting at 0 at bit 50, "50 = 44 + 16". By its own words, and
by the schemas' definition of ``previousEntry``, it starts at 60.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (line 585), its
  annotation (line 587): "Positive "previouEntry" values are offsets from
  the previous entry - zero (0) is the default which means it follows
  contiguously from the last occupied bit of the previous entry";
  ``referenceLocation`` (lines 591 and 593): "0 bits from the end of the
  previousEntry"; ``ReferenceLocationType`` (lines 828 and 830): "relative
  to the end of the previous entry (previousEntry)".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``LocationInContainerInBitsType`` (lines 548
  and 550), ``referenceLocation`` (lines 554 and 556),
  ``ReferenceLocationType`` (lines 791 and 793).
* XTCE 1.1 specification: A.2, "Schema Text", p. 26, reprints the 1.1
  schema's annotation.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``LocationInContainerInBits``,
  its ``referenceLocation`` (lines 368 and 370): "relative to the end of
  the previous entry (previousEntry)".
* 660.1-G-2: 5.3.2.2.2, "Example #1--PrevEntry", p. 5-4: "Parameter P2
  should be placed 44 bits past the end of P1. If P1 is 16-bits wide, then
  P2's address is 50"; Table 5-1, "PrevEntry Example": "50 = 44 + 16".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 5 in the manual
<tcs-xtce.html#reading-contradictory-5>`__.

Why no option: the example's own words and the schemas' ``previousEntry`` give
60; its 50 is a slip in the sum, as 44 plus 16 is 60.

.. _contradictory 50:

Contradictory 50: The order of an array's elements
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Every schema fixes the order of an array's elements: "The last dimension
is assumed to be the least significant - that is this dimension will
cycle through its combination before the next to last dimension
changes", which is row-major order. The Element Description quotes the
first half of that sentence, then says "It is up to the implementations
that exchange the data to designate whether the definitions refer to row
major order or column major order." A column-major layout agreed under
the Element Description puts elements where the schema doesn't. See also
`ambiguous 4`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DimensionListType`` (line 3447), its annotation
  (line 3449), as quoted.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``DimensionListType`` (lines 3294 and 3296).
* XTCE 1.1 specification: not addressed in its text; A.2, "Schema Text",
  p. 30, reprints the annotation.
* XTCE 1.1 schema: ``ArrayParameterRefEntryType``'s ``DimensionList``
  (lines 544 and 546), the same words.
* 660.1-G-2: 4.3.4.8.9.1, "General" (of ``ArrayParameterRefEntry``),
  p. 4-146: "It is up to the implementations that exchange the data to
  designate whether the definitions refer to row major order or column
  major order."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 50 in the manual
<tcs-xtce.html#reading-contradictory-50>`__.

Types and encodings
-------------------

.. _contradictory 6:

Contradictory 6: Float formats and sizes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema allows 16 bits "only valid in cases of IEEE754 and vendor
specific MILSTD_1750A variation", 80 "only valid in the case of
IEEE754_1985", and 128 "only valid in the case of IEEE754_1985 and
IEEE754", among six formats. The specification's text names only
"IEEE754_1985 or MILSTD_1750A". The Element Description lists all six
formats and sizes from 16 to 128, then says "Both IEEE-754 and MIL-1750A
are supported", other formats being binary, and "The sizeInBits attribute
supports sizes 32, 64, or 128 bits"; its Table 4-8 gives an 80-bit value
as 32 bits with ancillary data saying "interpret as 80". Nothing says
which 80-bit layout is meant, or which 64-bit DEC format. Some pairs of
format and size have no layout in any of the documents: a 16-bit
``MILSTD_1750A``, the schema's "vendor specific" variation, a 48-bit
``DEC``, a 64-bit ``TI``, a 40-bit ``IEEE754``, and the like. The
Element Description also says "Setting the value to 'non-32' is a
workaround for the MIL-1750A 48 bits", which could be read as describing
a 48-bit ``MILSTD_1750A`` value as a 64-bit field, though nothing says
where its 48 bits lie within the 64. The schema says ``IEEE754`` and
``IEEE754_1985`` are "allowed in this case and the interpretation is the
same" only at 32, 64 and 128 bits; at 16 bits and at 80, where the two
formats' standards differ, it says nothing of the kind.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "FloatDataEncoding: specifies the bit order, size in bits, the encoding
  (IEEE754_1985 or MILSTD_1750A)".
* XTCE 1.3 schema: ``FloatDataEncodingType`` (line 4046): ``encoding``
  (line 4064) of ``FloatEncodingType`` (line 4122), six formats;
  ``sizeInBits`` (lines 4069 and 4071): "Not every number of bits is valid
  for each encoding method."; ``FloatEncodingSizeInBitsType`` (line 4083):
  16 (lines 4085 and 4087), 32 (line 4090), 40 (line 4095, "TI"), 48
  (lines 4100 and 4102, "48 bit encoding size is only valid in the case of
  MILSTD_1750A"), 64 (line 4105, "IEEE754_1985, IEEE754, DEC, and IBM"), 80
  (lines 4110 and 4112) and 128 (lines 4115 and 4117). No layout is named
  for 80 bits or for ``DEC``. At 32, 64 and 128 bits alone (lines 4092,
  4107 and 4117): "The IEEE754 enumeration and the IEEE754_1985
  enumeration are allowed in this case and the interpretation is the
  same."
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``FloatDataEncodingType`` (line 3810),
  ``FloatEncodingSizeInBitsType`` (lines 3847 to 3881),
  ``FloatEncodingType`` (line 3886).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8, as XTCE 1.3;
  A.2, "Schema Text", p. 61, reprints the 1.1 schema's two formats.
* XTCE 1.1 schema: ``FloatDataEncodingType`` (line 2203): ``encoding``
  (line 2222), ``IEEE754_1985`` or ``MILSTD_1750A``, and ``sizeInBits``
  (line 2230), 32, 64 or 128, agreeing with its text.
* 660.1-G-2: 4.3.2.2.5.7.1, "General", pp. 4-33 and 4-34: six formats and
  "values are as follows: 16, 32, 40, 48, 64, 80, 128."; 4.3.2.2.5.7.2,
  "encoding Attribute", p. 4-36: "Both IEEE-754 and MIL-1750A are supported.
  If another floating-point format is needed, BinaryEncoding is used";
  4.3.2.2.5.7.3, "sizeInBits Attribute", p. 4-36: "The sizeInBits attribute
  supports sizes 32, 64, or 128 bits. Setting the value to 'non-32' is a
  workaround for the MIL-1750A 48 bits."; 4.3.2.5.2, "Uncalibrated
  ParameterTypes", Table 4-8, "Settings for Uncalibrated
  FloatParameterType", p. 4-113: a 128-bit float in 32 bits, ancillary data
  ``@name="IEEE754_1985_EXTENDED"``, "interpret as 80". Also 4.3.2.4.6.3,
  "sizeInBits Attribute", p. 4-95, gives a float type's ``sizeInBits`` "for
  extended, 80", which the type's ``FloatSizeInBitsType`` (XTCE 1.3 schema
  line 4132, XTCE 1.2 line 3896), of 32, 64 and 128, doesn't allow.
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 6 in the manual
<tcs-xtce.html#reading-contradictory-6>`__.

Differences between XTCE versions that bear on it: `1112-148
<xtce-version-differences.html#v1112-148>`__, `1112-150
<xtce-version-differences.html#v1112-150>`__.

.. _contradictory 7:

Contradictory 7: More than one size on a string
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets a string's ``SizeInBits`` hold a ``TerminationChar`` and a
``LeadingSize`` together: "If a LeadingSize is specified, then the
TerminationChar element does not have a functional meaning." In XTCE 1.3 a
``Variable`` string must have one of them and may have a ``DynamicValue``
too; in XTCE 1.2 it must have a ``DynamicValue`` or lookup and may have
either or both of them. The Element Description says "It is an error if
SizeInBits is set and both TerminationChar and LeadingSize are set", and
of a ``Variable`` string "It an error for more than one of these to be
set, even though the syntax allows it." The specification's text says
"either a termination character, or a leading size parameter".

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "the size in
  bits or variable size determined by either a termination character, or
  a leading size parameter".
* XTCE 1.3 schema: ``SizeInBitsType`` (line 4222): ``Fixed`` (line 4224),
  optional ``TerminationChar`` (line 4238) and ``LeadingSize`` (line
  4243), whose annotation (line 4245) says "If a LeadingSize is
  specified, then the TerminationChar element does not have a functional
  meaning."; ``VariableStringType`` (line 4292): an optional choice (line
  4297) of ``DynamicValue`` (line 4301) or ``DiscreteLookupList`` (line
  4306), then a required choice (line 4312) of ``LeadingSize`` (line 4316)
  or ``TerminationChar`` (line 4321).
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: ``SizeInBitsType`` (line 3969), the same:
  ``TerminationChar`` (line 3985), ``LeadingSize`` (lines 3990 and 3992);
  ``VariableStringType`` (line 4031): a required choice (line 4036) of
  ``DynamicValue`` (line 4037) or ``DiscreteLookupList`` (line 4042), then
  optional ``LeadingSize`` (lines 4048 and 4050) and ``TerminationChar``
  (line 4053).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9, as XTCE 1.3;
  A.2, "Schema Text", p. 61, reprints the 1.1 schema's choice.
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``SizeInBits`` (line 2249)
  is a choice of one of ``Fixed``, ``TerminationChar`` and
  ``LeadingSize``, agreeing with the Element Description.
* 660.1-G-2: 4.3.2.2.5.5.4, "SizeInBits/Fixed/FixedValue Element", p.
  4-28: "If no other elements are set, then this is the specific size of
  the string."; 4.3.2.2.5.5.6, "SizeInBits/LeadingSize Element", p. 4-29:
  "RECOMMENDATION - It is an error if SizeInBits is set and both
  TerminationChar and LeadingSize are set."; 4.3.2.2.5.5.7, "Variable", p.
  4-31: "It an error for more than one of these to be set, even though the
  syntax allows it."
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 7 in the manual
<tcs-xtce.html#reading-contradictory-7>`__.

Differences between XTCE versions that bear on it: `1213-053
<xtce-version-differences.html#v1213-053>`__.

.. _contradictory 73:

Contradictory 73: A fixed string with neither a terminator nor a size tag
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A string whose ``SizeInBits`` has only ``Fixed``, with no
``TerminationChar`` and no ``LeadingSize``, is the whole of its field to
the Element Description: "If no other elements are set, then this is the
specific size of the string." The schema's annotation on the optional
``TerminationChar`` says its value, null (``00``), "is the default", and
the element is declared with ``default="00"``, which reads as such a
string ending at its first zero byte within the field. (An XML Schema
default applies only to an element that is present and empty, so the
declaration alone doesn't settle it; the annotation does say it is the
default.)

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, says only "the size in bits or variable size determined by either
  a termination character, or a leading size parameter".
* XTCE 1.3 schema: ``SizeInBitsType`` (line 4222): ``TerminationChar``
  (line 4238), ``default="00" minOccurs="0"``, with the annotation "For C
  and most strings, this is null (00), which is the default."
* XTCE 1.2 specification: not addressed, as XTCE 1.3, p. 7.
* XTCE 1.2 schema: ``SizeInBitsType`` (line 3969): ``TerminationChar``
  (line 3985), the same.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``SizeInBits`` (line 2249) is a
  choice of ``Fixed``, ``TerminationChar`` (line 2253, with no default)
  and ``LeadingSize``, so a ``Fixed`` string has no terminator.
* 660.1-G-2: 4.3.2.2.5.5.4, "SizeInBits/Fixed/FixedValue Element", p.
  4-28: "If no other elements are set, then this is the specific size of
  the string."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 73 in the manual
<tcs-xtce.html#reading-contradictory-73>`__.

Differences between XTCE versions that bear on it: `1112-206
<xtce-version-differences.html#v1112-206>`__, `1213-053
<xtce-version-differences.html#v1213-053>`__.

.. _contradictory 8:

Contradictory 8: What ``SizeRangeInCharacters`` restricts
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``SizeRangeInCharacters``'s annotation: "The size in bits may be greater
than or equal to minInclusive. It may be less than or equal to
maxInclusive." ``StringDataType``'s: "the size range in character
restricts the character set". The Element Description: it "is used to clip
the character set", with bounds ``0x00`` and ``0x7F``, which its type's
``long`` bounds don't allow in XTCE 1.2 and 1.3. It may limit a length in
characters (as its name says), a length in bits, or the code points.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType`` (line 3742), its annotation (line
  3744): "And the size range in character restricts the character set.";
  its ``SizeRangeInCharacters`` (line 3749), annotation (line 3751): "The
  size in bits may be greater than or equal to minInclusive."; of
  ``IntegerRangeType`` (line 6132), whose ``minInclusive`` (line 6136) and
  ``maxInclusive`` (line 6141) are ``long``; ``ArgumentStringDataType``'s
  (line 3722) is unannotated.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StringDataType`` (lines 3585 and 3587),
  ``SizeRangeInCharacters`` (lines 3592 and 3594), ``IntegerRangeType``
  (lines 5714, 5718 and 5723).
* XTCE 1.1 specification: not addressed; 7.1.2.1, Figure 7.3, p. 8, and
  A.2, "Schema Text", p. 60, show the element only.
* XTCE 1.1 schema: ``StringDataType``'s ``SizeRangeInCharacters`` (line
  2124), unannotated; ``IntegerRangeType`` (line 3082) bounds are
  ``FixedIntegerValueType`` (line 2546), which allows hexadecimal such as
  ``0x7F``.
* 660.1-G-2: 4.3.2.4.2.8, "SizeRangeInCharacters", p. 4-71: "used to clip
  the character set. The values are given as integers in hex, binary, or
  octal representation.", with the example ``minInclusive="0x00"
  maxInclusive="0x7F"``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 8 in the manual
<tcs-xtce.html#reading-contradictory-8>`__.

Differences between XTCE versions that bear on it: `1112-725
<xtce-version-differences.html#v1112-725>`__.

.. _contradictory 9:

Contradictory 9: Inheriting a type through ``baseType``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a derived type inherits "all the attributes" of its
``baseType``, "any of which may be redefined", and says nothing of child
elements. The Element Description says only certain elements and
attributes may be overridden or inherited; that a ``DataEncoding``, apart
from its calibrators, can't be changed; that a ``ContextAlarmList`` and an
``AncillaryDataSet`` are prefixed to the parent's; that enumerations may
only be added; and that a child given its own ``sizeInBits``, ``signed``,
``validRangeAppliesToCalibrated``, ``oneStringValue`` or
``zeroStringValue`` still gets the parent's. Under the schema the child's
attribute wins; under the Element Description the parent's does.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203), its ``baseType``
  attribute (line 3238), annotation (line 3241): "will inherit all the
  attributes from the baseType any of which may be redefined in this type
  definition"; the same in ``ArgumentBaseDataType`` (lines 3247, 3282 and
  3285).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``BaseDataType`` (lines 3050, 3085
  and 3088) and ``ArgumentBaseDataType`` (lines 3094, 3129 and 3132).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 56, reprints the schema's annotation.
* XTCE 1.1 schema: the same annotation, ``BaseDataType`` (line 1919), its
  ``baseType`` attribute (lines 1940 and 1942); there is no
  ``ArgumentBaseDataType``.
* 660.1-G-2: 4.3.2.2.3.1, "General" (of "baseType Attribute"), pp. 4-17
  and 4-18: "Only certain elements and attributes may be overridden or
  inherited by the child" and "Empty or unspecified content does not
  override explicit content"; 4.3.2.2.3.2, "Common ParameterType
  Inheritance Rules", Table 4-1, p. 4-18: ``DataEncodings`` "cannot be
  overridden or changed by the child. The calibrator elements can be set
  or overridden by the child", and "If the parent has no DataEncoding,
  the child cannot specify a DataEncoding", ``AncillaryDataSet`` "Child's
  content prefixed to parent's content", ``ContextAlarmList`` "The
  child's content is prefixed to the parent's content"; 4.3.2.2.3.3.1,
  "General", Table
  4-2, p. 4-19: ``EnumerationList`` "The child may add enumerations that
  are prefixed to the parent's", and for ``sizeInBits``, ``signed``,
  ``validRangeAppliesToCalibrated``, ``oneStringValue`` and
  ``zeroStringValue`` "The child gets the parent's value even if it
  specifies a different value."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 9 in the manual
<tcs-xtce.html#reading-contradictory-9>`__.

Planned, and not yet implemented, beside ``--resolve-open
base-type-merge``, is ``--resolve-open derived-encoding``, for a data
encoding under ``base-type-merge:table-rules``, with the resolutions
``reject`` (a derived type whose data encoding differs from its base
type's, apart from its calibrators and transform algorithms, or that
gives one where its base type has none, is refused) and ``keep-base``
(the derived type's data encoding is ignored but for its calibrators and
transform algorithms: its base type's is used, and where the base type
has none, the derived type has none either). See `Not implemented in the
manual <tcs-xtce.html#not-implemented>`__.

.. _contradictory 10:

Contradictory 10: An enumeration's value written as a number
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a comparison's or assignment's value for an enumerated
type is a string "from EnumerationList", a label, and the Element
Description says so too and assigns a label in one example; but in
another it assigns the number ``1`` to an enumerated argument. A value
that is a number may be the enumeration's value or a label that happens
to be a number.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType``'s ``value`` attribute (lines 4695
  and 4697), ``ArgumentAssignmentType``'s ``argumentValue`` (lines 1362
  and 1364) and ``ParameterToSetType``'s ``NewValue`` (lines 2266 and
  2268): "enum=xs:string from EnumerationList"; ``ComparisonCheckType``'s
  ``Value`` (lines 4649 and 4651): "enum data type using label name".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``ComparisonType``'s ``value``
  (lines 4421 and 4423), ``ArgumentAssignmentType``'s ``argumentValue``
  (lines 1325 and 1327), ``ParameterToSetType``'s ``NewValue`` (lines
  2202 and 2204) and ``ComparisonCheckType``'s ``Value`` (lines 4375 and
  4377).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``ArgumentAssignment``'s
  ``argumentValue`` (line 965) and ``ComparisonType``'s ``value`` (line
  2404) have no annotation, and ``ComparisonCheckType``'s ``Value``
  (line 2391) says only "Value is assumed to be of the same type as the
  comparison Parameter".
* 660.1-G-2: 3.4.3.2.6, "value Attribute", p. 3-9: "for enumerations one
  of the valid labels for the ParameterType is specified"; 4.4.5.2.3.3,
  "ArgumentAssignmentList Element", p. 4-163: ``argumentValue="ON"``; but
  5.6.2, "MetaCommand/CommandContainer Inheritance", p. 5-21:
  ``argumentValue="1"`` (and p. 5-21 again, ``argumentValue="0"``) for the
  argument of type ``ONorOFFEnum``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 10 in the manual
<tcs-xtce.html#reading-contradictory-10>`__.

Differences between XTCE versions that bear on it: `1112-469
<xtce-version-differences.html#v1112-469>`__, `1112-529
<xtce-version-differences.html#v1112-529>`__.

.. _contradictory 11:

Contradictory 11: A value too large for what it is compared with
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

One annotation says a comparison's value is truncated to the bits of the
parameter it is compared with; others, in the same type and in the
condition's ``Value``, say a value outside the type's range is invalid.
A value such as ``300`` against an 8-bit parameter may be cut to ``44``
or refused.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (line 4684), its annotation (line
  4686): "The value is truncated to use the least significant bits that
  match the bit size of the Parameter being compared to"; its ``value``
  attribute (line 4697): "Supplied value must be within the ValidRange
  specified for the type"; ``ComparisonCheckType``'s ``Value`` (line
  4651): "Values must not exceed the characteristics for the data type or
  this is a validation error".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same three annotations, ``ComparisonType`` (lines
  4410 and 4412), its ``value`` (line 4423) and ``ComparisonCheckType``'s
  ``Value`` (line 4377).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 63, reprints the truncation annotation.
* XTCE 1.1 schema: only the truncation, ``ComparisonType`` (lines 2397
  and 2399); no annotation limits the value.
* 660.1-G-2: 9.3.2.5, "MetaCommand", p. 9-7, and Annex A, p. A-3, compare
  ``parameterRef="ID" value="256"``, where ``IDType`` (9.2.1.3, p. 9-2;
  Annex A, p. A-1) is an 8-bit unsigned integer; 3.4.3.2.6, "value
  Attribute", p. 3-8, says only that "the string may need to be converted to
  a different data type".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 11 in the manual
<tcs-xtce.html#reading-contradictory-11>`__.

.. _contradictory 12:

Contradictory 12: Whether a time type needs an encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema's annotation says a time type must have a data encoding even
when not telemetered, but its ``Encoding`` element is optional, and the
Element Description's example ``MissionTimeType`` has none. The Element
Description also says only integer and binary encodings are defined for
times, where the schema allows binary, float, integer and string.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseTimeDataType`` (line 3317), its annotation (line
  3319): "A data encoding must be set" and "if the time data type is not
  telemetered, it still must have a data encoding set"; its ``Encoding``
  element (line 3324) has ``minOccurs="0"``; ``EncodingType`` (line 3998)
  allows ``BinaryDataEncoding``, ``FloatDataEncoding``,
  ``IntegerDataEncoding`` and ``StringDataEncoding``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BaseTimeDataType`` (lines 3164 and 3166),
  ``Encoding`` (line 3171) and ``EncodingType`` (line 3762).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``BaseTimeDataType`` (line 1949)
  has no such annotation, and its ``Encoding`` (line 1957), in a
  ``sequence minOccurs="0"``, allows the same four encodings.
* 660.1-G-2: 4.3.2.4.8.4, "DataEncoding Elements" (of
  ``RelativeTimeParameterType``), p. 4-102: "IntegerDataEncoding is used.
  BinaryDataEncoding may be necessary for some cases. The other encodings
  are not defined."; 9.2.1.3, "The ParameterTypes", p. 9-3, and Annex A, p.
  A-1: ``AbsoluteTimeParameterType name="MissionTimeType"`` with a
  ``ReferenceTime`` and no ``Encoding``. Also 4.3.2.2.5.9, p. 4-37: "All the
  DataEncodings are optional".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 12 in the manual
<tcs-xtce.html#reading-contradictory-12>`__.

.. _contradictory 13:

Contradictory 13: A context with no calibrator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 says a context match may have an "empty context change", which replaces
the default with nothing, but a ``ContextCalibrator`` must have a
``Calibrator``; there is no way to write the empty change it describes for a
calibrator. The same annotation is on the ``ContextMatch`` of every
``ContextAlarm``, and there an empty change can be written, as an alarm's
content is all optional; that side is `contradictory 82`_'s.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContextMatchType`` (line 4712), its annotation (line
  4714): "It is also possible that a match can have an empty context
  change, in which case the default is replaced with nothing";
  ``ContextCalibratorType`` (line 4703) requires its ``Calibrator`` (line
  4709).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no contradiction; ``ContextMatchType``'s annotation
  (lines 4438 and 4440) is only "A MatchCriteriaType used for Context
  selection"; ``ContextCalibratorType`` (line 4429) requires its
  ``Calibrator`` (line 4435).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``ContextCalibratorType`` (line
  2421) has no such annotation and requires its ``Calibrator`` (line
  2427).
* 660.1-G-2: not addressed; 3.4.3.7, "ContextMatch Element", p. 3-16,
  says contexts "describe when alarms or calibrations are active",
  without an empty one.
* 660.0-B-2: not addressed (its Annex A's XTCE 1.2 schema lacks the
  sentence).

`Undefined 94`_ is near it: an encoding with no default, where no
context matches.

tcs-xtce's reading: `contradictory 13 in the manual
<tcs-xtce.html#reading-contradictory-13>`__.

Why no option: no valid document can give a context calibrator without its
``Calibrator`` (XTCE 1.3 schema, line 4709), so none can rely on an empty change
for a calibrator; the alarm side is `contradictory 82`_'s.

Differences between XTCE versions that bear on it: `1213-052
<xtce-version-differences.html#v1213-052>`__.

.. _contradictory 14:

Contradictory 14: ``ErrorDetectCorrect`` in a data encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description numbers the bits a parity covers from either end
of the item, and puts the parity at "length of item -1" for both, so with
``reference="end"`` the parity is the bit it also calls the first bit of
the item. The schema says only that bit positions start at zero (XTCE 1.1
and 1.2) or that the bits "may start at the beginning or the end of the
container" (XTCE 1.3). And XTCE 1.3's schema deprecates the element in a
data encoding, while the specification's text still lists error
detection among each encoding's properties.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: each of the
  four encodings comes "along with error detection (CRC or Parity
  checks)".
* XTCE 1.3 schema: ``DataEncodingType`` (line 3976), its
  ``ErrorDetectCorrect`` (line 3981), annotation (line 3983):
  "DEPRECATED: Use the ErrorDetectCorrect element in the container
  elements instead."; ``ContainerBinaryDataEncodingType``'s
  ``ErrorDetectCorrect`` (line 3897); ``ParityType`` (line 4197), its
  ``reference`` annotation (line 4213): "may start at the beginning or the
  end of the container".
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7, as XTCE 1.3.
* XTCE 1.2 schema: ``DataEncodingType`` (line 3752), its
  ``ErrorDetectCorrect`` (line 3757), not deprecated; ``ParityType``
  (lines 3961 and 3963): "Bit position starts with 'zero'".
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", pp. 8 and 9, as
  XTCE 1.3; A.2 "Schema Text", p. 65, reprints ``ErrorDetectCorrectType``.
* XTCE 1.1 schema: ``DataEncodingType`` (line 2147), its
  ``ErrorDetectCorrect`` (line 2152), not deprecated;
  ``ErrorDetectCorrectType`` (line 2496), its ``Parity`` (lines 2501 and
  2503): "Bit position starts with 'zero'".
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25: for
  ``Reference=start``, "offset=0: the first bit in the stream of the
  item" and "length of item -1: parity location"; for ``Reference=end``,
  "offset=length of item -1: the first bit in the stream of the item" and
  "length of item -1: parity location".
* 660.0-B-2: as XTCE 1.2, p. 17.

tcs-xtce's reading: `contradictory 14 in the manual
<tcs-xtce.html#reading-contradictory-14>`__.

Differences between XTCE versions that bear on it: `1213-041
<xtce-version-differences.html#v1213-041>`__.

.. _contradictory 36:

Contradictory 36: Table 4-6's title says unsigned, its rows signed
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Table 4-6 has the same title as Table 4-5,
"Settings for Uncalibrated Unsigned IntegerParameterType", but every row
of it is signed, with ``twosComplement``, ``onesComplement`` or
``signedMagnitude`` encodings, as in Table 4-15, "Settings for Calibrated
Signed IntegerParameterTypes". Its example ``SignedLongType`` gives its
``IntegerDataEncoding`` only a ``sizeInBits``, and the schema's default
``encoding`` is ``unsigned``: the type is signed (``signed`` defaults to
true) but the raw value the example describes is unsigned, which neither
the title nor the rows mean. Table 4-6 is also where signed sizes start
at 2 bits (`undefined 21`_).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  4157), its annotation (line 4159): "with the default being
  "unsigned""; ``IntegerDataType``'s ``signed`` (line 3662),
  ``default="true"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``encoding`` (lines 3921 and 3923) and
  ``signed`` (line 3509).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 59:
  ``IntegerDataType``'s ``signed``, ``default="true"``; its
  ``IntegerDataEncodingType`` (p. 60) is cut off at the page break,
  without the ``encoding`` attribute.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  2187), ``default="unsigned"``, without an annotation;
  ``IntegerDataType``'s ``signed`` (line 2084), ``default="true"``.
* 660.1-G-2: 4.3.2.5.2, Uncalibrated ParameterTypes, p. 4-111, Table
  4-5: "Settings for Uncalibrated Unsigned IntegerParameterType"; p.
  4-112, Table 4-6, the same title, rows "signed (use default)" with
  "twosComplement onesComplement signedMagnitude", and the example
  ``<xtce:IntegerParameterType name="SignedLongType">`` with
  ``<xtce:IntegerDataEncoding sizeInBits="32"/>``; 4.3.2.5.3, Calibrated
  ParameterTypes, p. 4-117, Table 4-15: "Settings for Calibrated Signed
  IntegerParameterTypes".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 36 in the manual
<tcs-xtce.html#reading-contradictory-36>`__.

Why no option: the schema's default ``encoding``, ``unsigned`` (XTCE 1.3 schema,
line 4157), decides the example, which gives none; the table's title is a copy
of Table 4-5's.

.. _contradictory 37:

Contradictory 37: Table 4-1's ``@initialValue`` row
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Table 4-1, of what a type derived through
``baseType`` inherits, gives the row for ``@initialValue`` the rule "The
child overrides parent's shortDescription if supplied", where the row
above says ``@shortDescription`` is "Not inherited by child". Read as
being about ``initialValue``, the row agrees with the schema, under which
a type inherits all its base type's attributes and may redefine any of
them; read as written, it contradicts the row above and says nothing of
``initialValue``. See also `contradictory 9`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType``'s ``baseType`` (line 3238), its
  annotation (line 3241): "will inherit all the attributes from the
  baseType any of which may be redefined in this type definition"; the
  same for ``ArgumentBaseDataType`` (line 3282).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``BaseDataType``'s ``baseType``
  (line 3085) and ``ArgumentBaseDataType``'s (line 3129).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 56, ``baseType``:
  "will inherit all the attributes from the baseType any of which may be
  redefined in this type definition."
* XTCE 1.1 schema: the same annotation, ``BaseDataType``'s ``baseType``
  (lines 1940 and 1942).
* 660.1-G-2: 4.3.2.2.3.2, Common ParameterType Inheritance Rules, p.
  4-18, Table 4-1: "@shortDescription Not inherited by child." and
  "@initialValue The child overrides parent's shortDescription if
  supplied; otherwise, the child gets the parent's content if it is
  present."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 37 in the manual
<tcs-xtce.html#reading-contradictory-37>`__.

Why no option: the row's rule is a copy of the row above it; read as being about
``initialValue``, it agrees with the schema, under which a derived type inherits
every attribute of its base type and may redefine any of them (XTCE 1.3 schema,
line 3241).

.. _contradictory 39:

Contradictory 39: The default ``oneStringValue`` and ``zeroStringValue``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description gives a boolean type's ``oneStringValue`` the
default ``true`` and its ``zeroStringValue`` the default ``false``; every
version of the schema gives ``True`` and ``False``. A string boolean
encoded with the defaults is written differently under the two.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BooleanDataType``'s ``oneStringValue`` and
  ``zeroStringValue`` (lines 3408 and 3413), ``default="True"`` and
  ``default="False"``; the same in ``ArgumentBooleanDataType`` (lines
  3383 and 3388).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BooleanDataType`` (lines 3255 and 3260)
  and ``ArgumentBooleanDataType`` (lines 3230 and 3235).
* XTCE 1.1 specification: 7.1.2.1, ParameterTypeSet, p. 8, Figure 7.3:
  "-oneStringValue=True" and "-zeroStringValue= False"; Annex A.2, Schema
  Text, p. 58: ``default="True"`` and ``default="False"``.
* XTCE 1.1 schema: ``BooleanDataType`` (lines 2007 and 2008),
  ``default="True"`` and ``default="False"``.
* 660.1-G-2: 4.3.2.4.7.2, oneStringValue Attribute, p. 4-98: "the string
  associated with value '1' (default is 'true')"; 4.3.2.4.7.3,
  zeroStringValue Attribute, p. 4-98: "(default is 'false')".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 39 in the manual
<tcs-xtce.html#reading-contradictory-39>`__.

Differences between XTCE versions that bear on it: `1112-301
<xtce-version-differences.html#v1112-301>`__, `1112-302
<xtce-version-differences.html#v1112-302>`__.

.. _contradictory 40:

Contradictory 40: What an ``Epoch`` may be
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says an ``Epoch`` "is a union between xsd:date
and the string International Atomic Time", which is XTCE 1.1's
``EpochType``. XTCE 1.2 and 1.3 make it a union of a date, a date and
time, and the names ``TAI``, ``J2000``, ``UNIX`` and ``GPS``, a change
the Element Description itself lists among XTCE 1.2's ("Epoch time/date
data type updated"). Under its text, ``J2000``, ``UNIX``, ``GPS`` and a
date and time are not epochs. See also `undefined 15`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EpochType`` (line 4040), its annotation (line
  4042): "Epochs may be specified as an xs date where time is implied to
  be 00:00:00, xs dateTime, or string enumeration of common epochs", and
  ``<union memberTypes="date dateTime xtce:EpochTimeEnumsType"/>`` (line
  4044); ``EpochTimeEnumsType`` (line 4436); ``ReferenceTimeType``'s
  ``Epoch`` (line 5536), with the same annotation.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EpochType`` (lines 3804 to 3808),
  ``EpochTimeEnumsType`` (line 4167) and ``Epoch`` (line 5181).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 62, ``EpochType``:
  "Epochs may be specified as a date or TAI (which correlates to 1
  January 1958)".
* XTCE 1.1 schema: ``EpochType`` (line 2304), the same annotation (line
  2306), a union of ``date`` and the one name ``TAI`` (lines 2308 to
  2314); this is what the Element Description describes.
* 660.1-G-2: 4.3.2.4.8.6, ReferenceTime--Epoch Element, p. 4-102: "This
  schema type is a union between xsd:date and the string International
  Atomic Time (TAI, January 1, 1958)."; 2.3.1, General, p. 2-2, among
  XTCE 1.2's changes: "Epoch time/date data type updated."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 40 in the manual
<tcs-xtce.html#reading-contradictory-40>`__.

Why no option: the XTCE 1.3 schema's union (line 4044) decides for an XTCE 1.3
document; the Element Description describes XTCE 1.1's ``EpochType``, and its
own list of XTCE 1.2's changes says the type was updated (2.3.2, p. 2-2).

Differences between XTCE versions that bear on it: `1112-221
<xtce-version-differences.html#v1112-221>`__.

.. _contradictory 41:

Contradictory 41: Escapes in a string ``initialValue``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says a string type's ``initialValue`` "uses \\u
for Unicode escapes", and names no other escape; the schema says it "may
include C language style (\\n, \\t, \\", \\\\, etc.) escape sequences",
and names no ``\u``. C has had ``\u`` since C99, so the two meet only if
"C language style" means C99 or later and the Element Description's
``\u`` is C's (exactly four hexadecimal digits); neither says so. See
`undefined 23`_, on what "etc." covers.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType``'s ``initialValue`` (line 3755),
  its annotation (line 3757): "Initial values for string types, may
  include C language style (\\n, \\t, \\", \\\\, etc.) escape sequences.";
  the same in ``ArgumentStringDataType`` (lines 3724 and 3726).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``StringDataType`` (lines 3598
  and 3600) and ``ArgumentStringDataType`` (lines 3571 and 3573).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 60: the same
  annotation, for ``StringDataType``; and p. 39, in a parameter's
  ``initialValue`` annotation: "Initial values for string types, may
  include C language style (\\n, \\t, \\", \\\\, etc.) escape sequences."
* XTCE 1.1 schema: the same annotation, ``StringDataType``'s
  ``initialValue`` (lines 2126 and 2128).
* 660.1-G-2: 4.3.2.4.2.3, initialValue Attribute, p. 4-69: "The
  initialValue attribute uses \\u for Unicode escapes characters."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 41 in the manual
<tcs-xtce.html#reading-contradictory-41>`__.

.. _contradictory 42:

Contradictory 42: Element Description examples the schema refuses
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE says a document "must validate with the schema", but examples in
many places of the Element Description don't validate against the XTCE
1.3 or 1.2 schema. Those of 4.3.2.2.5.5.5, 4.3.2.2.5.5.6, 4.4.5.4.3,
4.3.2.3.5.3, 4.3.2.4.3.11.1, 4.3.2.4.2.8, 5.6.2 and 9.3.2.5 are valid
XTCE 1.1, whose schema has changed since; the other two are invalid in
every version. Each is
listed below with what refuses it:

* 4.3.2.2.3.3.2: a derived string type with an empty
  ``StringDataEncoding``, meant to inherit its base type's ("Empty or
  unspecified content does not override explicit content",
  4.3.2.2.3.1); the schema requires a ``SizeInBits`` or ``Variable``
  (XTCE 1.1: a ``SizeInBits``).
* 4.3.2.2.5.5.5: a ``SizeInBits`` holding only a ``TerminationChar``; the
  schema requires its ``Fixed``.
* 4.3.2.2.5.5.6: a ``SizeInBits`` holding only a ``LeadingSize``; the
  schema requires its ``Fixed``.
* 5.6.2 and 9.3.2.5: a ``FixedValueEntry`` with a ``binaryValue`` but no
  ``sizeInBits``, which the schema requires.
* 4.3.4.9.4: a ``NextContainer`` inside a ``ComparisonList``, which
  holds only ``Comparison`` elements (`contradictory 18`_).
* 4.4.5.4.3: a ``MetaCommandStep`` with an ``ArgumentList`` of
  ``Argument`` elements with ``name`` and ``value``; the schema has an
  ``ArgumentAssignmentList``.
* 4.3.2.3.5.3 and 4.3.2.4.3.11.1: an ``EnumerationAlarm`` with an
  ``enumerationValue``; the schema requires ``enumerationLabel``.
* 4.3.2.4.2.8: ``SizeRangeInCharacters`` with the bounds ``0x00`` and
  ``0x7F``, which ``long`` doesn't allow (see also `contradictory 8`_).

Others are invalid in every version of the schema, some not even well-formed
XML:

* 3.4.3.5: an ``algorithmLocation`` without quotation marks.
* 4.3.2.4.2.9.4: a ``StringParameterType`` with ``name=""``, which the XTCE
  1.2 and 1.3 ``NameType`` refuses (XTCE 1.1's allows it).
* 4.3.2.5.2, Table 4-12: ``<xtce: RelativeTimeParameterType`` with a space,
  a type closed by another's end tag, an end tag without its ``>``, and two
  types and two parameters of one name, which the schema's keys refuse.
* 4.3.2.5.3, Table 4-18: a self-closed ``IntegerDataEncoding`` followed by
  its ``DefaultCalibrator``, ended by ``</xtce:IntegerDataEncoding/>``.
* 4.3.2.5.4.1: ``BVArray`` closed by ``<xtce:ArrayParameterType>``.
* 5.4.2.3.2: ``containerRef=" MyTimeStampHeader "``, with spaces, which XTCE
  1.3's ``NameReferenceWithPathType`` refuses and no XTCE 1.2 name can
  match.
* 5.8.4: an ``xtce:EntryList>`` without its ``<``.

Locations:

* XTCE 1.3 specification: 6.3, The Schema, p. 16: "Any XML document
  compliant with this specification must validate with the schema".
* XTCE 1.3 schema:

  * ``StringDataEncodingType`` (line 4360), a ``choice`` (line 4366) of
    ``SizeInBits`` and ``Variable`` with no ``minOccurs="0"``;
  * ``SizeInBitsType`` (line 4222), whose ``Fixed`` (line 4224) is
    required and ``TerminationChar`` (line 4238) optional;
  * ``ComparisonListType`` (line 4659), a sequence of ``Comparison``
    only; ``RestrictionCriteriaType``'s ``NextContainer`` (line 852);
  * ``MetaCommandStepType`` (line 2028), ``ArgumentAssignmentList``
    (line 2033);
  * ``EnumerationAlarmLevelType`` (line 6037), ``enumerationLabel``
    (line 6046), ``use="required"``;
  * ``StringDataType``'s ``SizeRangeInCharacters`` (line 3749), of
    ``IntegerRangeType`` (line 6132), whose ``minInclusive`` and
    ``maxInclusive`` are ``type="long"`` (line 6136 and after);
  * ``SizeInBitsType``'s ``LeadingSize`` (line 4243), optional, after
    the required ``Fixed`` (line 4224);
  * ``ArgumentFixedValueEntryType`` (line 333), the type of
    ``CommandContainerEntryListType``'s ``FixedValueEntry`` (line 1854),
    whose ``sizeInBits`` (line 349) is ``use="required"``.

* XTCE 1.2 specification: 6.3, The Schema, p. 16: the same sentence.
* XTCE 1.2 schema: the same, ``StringDataEncodingType`` (lines 4091 and
  4097), ``SizeInBitsType`` (lines 3969, 3971 and 3985),
  ``ComparisonListType`` (line 4385) and ``NextContainer`` (line 815),
  ``MetaCommandStepType`` (line 1964) with the element spelled
  ``ArgumentAssigmentList`` (line 1969), ``enumerationLabel`` (line
  5628), ``IntegerRangeType`` (lines 5714 and 5718) of ``long``,
  ``SizeInBitsType``'s ``LeadingSize`` (line 3990), and
  ``ArgumentFixedValueEntryType`` (line 296), the type of
  ``FixedValueEntry`` (line 1795), with ``sizeInBits`` (line 312)
  ``use="required"``.
* XTCE 1.1 specification: "The Schema", p. 18: "Any XML document
  compliant with this specification must validate with the schema";
  Annex A.2, Schema Text, reprints the 1.1 schema: ``ArgumentList``
  (p. 23), ``NextContainer`` (p. 26), ``enumerationValue`` and
  ``IntegerRangeType`` of ``xtce:FixedIntegerValueType`` (p. 76),
  ``FixedValueEntry`` (p. 44) and ``LeadingSize`` (p. 61).
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``SizeInBits`` (line
  2249) is required, a ``choice`` (line 2251) of ``Fixed``,
  ``TerminationChar`` (line 2253) and ``LeadingSize``, so it accepts
  4.3.2.2.5.5.5 and, as it also offers ``LeadingSize`` (line 2259)
  alone, 4.3.2.2.5.5.6, but not 4.3.2.2.3.3.2;
  ``CommandContainerEntryListType``'s ``FixedValueEntry`` (line 1263)
  has an optional ``sizeInBits`` (line 1268); ``MatchCriteriaType``'s
  ``ComparisonList`` (line 2692) holds only ``Comparison``, and
  ``NextContainer`` (line 340) is beside it; ``MetaCommandStep``'s
  ``ArgumentList`` (line 170) of ``Argument`` (line 173) with ``name``
  and ``value``; ``EnumerationAlarm``'s ``enumerationValue`` (line 3071);
  ``IntegerRangeType``'s ``minInclusive`` (line 3086) of
  ``FixedIntegerValueType`` (line 2546), which allows "0x" forms
  (``HexadecimalType``, line 2597). It accepts 4.4.5.4.3,
  4.3.2.3.5.3, 4.3.2.4.3.11.1, 4.3.2.4.2.8, 5.6.2 and 9.3.2.5.
* 660.1-G-2:

  * 4.3.2.2.3.3.2, StringParameterType Example, p. 4-20:
    ``<xtce:StringDataEncoding/>`` in ``PSU-B_MsgType``;
  * 4.3.2.2.5.5.5, SizeInBits/TerminationChar Element, p. 4-29:
    ``<xtce:SizeInBits>`` holding only
    ``<xtce:TerminationChar>0000</xtce:TerminationChar>``;
  * 4.3.2.2.5.5.6, SizeInBits/LeadingSize Element, p. 4-29:
    ``<xtce:SizeInBits>`` holding only ``<xtce:LeadingSize
    sizeInBitsOfSizeTag="17"/>``;
  * 5.6.2, MetaCommand/CommandContainer Inheritance, p. 5-20:
    ``<xtce:FixedValueEntry binaryValue="AA"/>``; 9.3.2.5, MetaCommand,
    p. 9-7: ``<xtce:FixedValueEntry binaryValue="1e"/>`` (the same
    example in 9.3.2.10, Full Example, p. A-3, has ``sizeInBits="8"``);
  * 4.3.4.9.4, NextContainer Element, p. 4-151:
    ``<xtce:NextContainer containerRef="Latch"/>`` inside
    ``<xtce:ComparisonList>``;
  * 4.4.5.4.3, BlockMetaCommand Element, pp. 4-180 and 4-181:
    ``<xtce:ArgumentList>`` with
    ``<xtce:Argument value="ON" name="ValveState"/>``;
  * 4.3.2.3.5.3, enumerationValue Attributes, p. 4-55:
    ``<xtce:EnumerationAlarm alarmLevel="warning"
    enumerationValue="NUM_RANGE_ERR"/>``; 4.3.2.4.3.11.1, General
    (EnumerationAlarm Element), p. 4-80: "The enumerationValue is a
    string." and ``enumerationValue="TRIPPED"``;
  * 4.3.2.4.2.8, SizeRangeInCharacters, p. 4-71: "The values are given
    as integers in hex, binary, or octal representation" and
    ``minInclusive="0x00" maxInclusive="0x7F"``.
  * 3.4.3.5, "CustomAlgorithm Element", p. 3-16; 4.3.2.4.2.9.4, p. 4-74;
    Table 4-12, pp. 4-114 and 4-115; Table 4-18, p. 4-120; 4.3.2.5.4.1, pp.
    4-120 and 4-121; 5.4.2.3.2, p. 5-12; 5.8.4, p. 5-29.

* 660.0-B-2: as XTCE 1.2, p. 26 (6.3, The Schema), and through Annex A,
  the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 42 in the manual
<tcs-xtce.html#reading-contradictory-42>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
so an example the schema refuses is invalid, with nothing to read; those valid
in XTCE 1.1 matter only for XTCE 1.1 documents.

.. _contradictory 47:

Contradictory 47: The names of the integer encodings
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text, in every version, names the integer encodings
``twosCompliment`` and ``onesCompliment``; so does the XTCE 1.1 schema,
but the XTCE 1.2 and 1.3 schemas name them ``twosComplement`` and
``onesComplement``. A document valid under one schema is invalid under
the other, and the XTCE 1.2 and 1.3 text names values its own schema
refuses. The Element Description uses the 1.2 and 1.3 schemas' names,
but its Tables 4-6 and 4-15 give ``signedMagnitude`` where every schema
has ``signMagnitude``, and its list of encodings (4.3.2.2.5.6.2) leaves
``signMagnitude`` out.

Locations:

* XTCE 1.3 specification: 6.1.2.1, ParameterTypeSet, p. 7:
  "IntegerDataEncoding: specifies the bit order, size in bits, the
  encoding (unsigned, signMagnitude, twosCompliment, onesCompliment, BCD,
  or packedBCD)."
* XTCE 1.3 schema: ``IntegerEncodingType`` (line 4175), with
  ``signMagnitude``, ``twosComplement`` and ``onesComplement`` (lines
  4178 to 4180).
* XTCE 1.2 specification: 6.1.2.1, ParameterTypeSet, p. 7: the same
  sentence.
* XTCE 1.2 schema: ``IntegerEncodingType`` (line 3939), with
  ``signMagnitude``, ``twosComplement`` and ``onesComplement`` (lines
  3942 to 3944).
* XTCE 1.1 specification: 7.1.2.1, ParameterTypeSet, p. 8: the same
  sentence; its Annex A.2 reprint of ``IntegerDataEncodingType`` (p. 60)
  is cut off before the ``encoding`` attribute.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  2187), with
  ``signMagnitude``, ``twosCompliment`` and ``onesCompliment`` (lines
  2191 to 2193).
* 660.1-G-2: 4.3.2.2.5.6.2, encoding Attribute, p. 4-33: "unsigned
  (default); twosComplement; onesComplement; Binary Coded Decimal (BCD);
  packedBCD", without ``signMagnitude``; 4.3.2.5.2, Uncalibrated
  ParameterTypes, p. 4-112, Table 4-6: "twosComplement onesComplement
  signedMagnitude"; 4.3.2.5.3, Calibrated ParameterTypes, p. 4-117, Table
  4-15: the same. Also 4.3.2.5.3, Table 4-18, p. 4-120: ``@encoding``
  "signed" in three rows, which no schema has.
* 660.0-B-2: as XTCE 1.2, p. 17 (6.1.2.1, ParameterTypeSet), and through
  Annex A, the XTCE 1.2 schema.

Refusal is the only choice for the spellings no schema has,
``signedMagnitude`` and ``signed``, and for XTCE 1.1's in a document of
a later version: no reading is reasonable, as taking one as a schema's
name would accept a document every schema of its version refuses.

tcs-xtce's reading: `contradictory 47 in the manual
<tcs-xtce.html#reading-contradictory-47>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema's enumeration (line 4175) has the names tcs-xtce reads;
the text's ``twosCompliment`` and the Element Description's ``signedMagnitude``
would make a document invalid, and XTCE 1.1's spellings matter only for XTCE 1.1
documents.

Differences between XTCE versions that bear on it: `1112-193
<xtce-version-differences.html#v1112-193>`__.

.. _contradictory 49:

Contradictory 49: Who maps an enumeration's values to labels
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says, of an enumerated type's ``initialValue``,
"The mapping of values to labels is defined by the implementation." But
the type's ``EnumerationList`` defines that mapping, as the schema and
the Element Description's own next sections say: each ``Enumeration``
gives a ``value`` (or range to ``maxValue``) and its ``label``. See also
`undefined 13`_, on values the list doesn't give.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EnumerationListType`` (line 3519), a sequence of
  ``Enumeration``; ``ValueEnumerationType`` (line 5679), its annotation
  (line 5681): "Describe a value and an associated string label";
  ``value`` (lines 5683 and 5685): "Numeric raw/uncalibrated value to
  associate with a string enumeration label."; ``maxValue`` (lines 5688
  and 5690): "the label maps to a range"; ``label`` (line 5693).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EnumerationListType`` (line 3366) and
  ``ValueEnumerationType`` (line 5319), with ``value``, ``maxValue`` and
  ``label`` (lines 5323, 5328 and 5333).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 58, the
  ``EnumerationList``'s ``Enumeration``; p. 74, ``ValueEnumerationType``:
  "Contains a value and an associated string label".
* XTCE 1.1 schema: ``EnumeratedDataType``'s ``EnumerationList`` (line
  2019); ``ValueEnumerationType`` (line 2965), with ``value`` and
  ``label``.
* 660.1-G-2: 4.3.2.4.3.3, initialValue Attribute, p. 4-77: "The
  intialValue attribute is set to one of the defined labels. The mapping
  of values to labels is defined by the implementation."; 4.3.2.4.3.6,
  EnumerationList/Enumeration Element, p. 4-78: "specifies the
  value/label pairs of the enumeration."; 4.3.2.4.3.7, Value Attribute,
  p. 4-78: "the integer value associated with the label."; 4.3.2.4.3.8,
  MaxValue Attribute, and 4.3.2.4.3.9, Label Attribute, p. 4-79.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 49 in the manual
<tcs-xtce.html#reading-contradictory-49>`__.

Why no option: the ``EnumerationList`` is the only mapping a document can give
(XTCE 1.3 schema, ``ValueEnumerationType``, lines 5679 to 5693; Element
Description, 4.3.2.4.3.6 to 4.3.2.4.3.9, pp. 4-78 and 4-79), and the sentence in
4.3.2.4.3.3 (p. 4-77) names no other.

.. _contradictory 51:

Contradictory 51: Which types may have a ``baseType``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says "The String, Enumerated, Binary, Integer,
Float, and Boolean ParameterTypes have a @baseType", and that types "may
only inherit from other ParameterTypes that have a baseType attribute",
which leaves out the time types. The XTCE 1.2 and 1.3 schemas give the
absolute and relative time types a ``baseType`` too: "Extend another
absolute or relative time type." Under the Element Description a time
type can't be derived; under the schema it can.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseTimeDataType`` (line 3317), its ``baseType``
  (line 3335) and annotation (line 3337); ``ArgumentBaseTimeDataType``
  (lines 3291 and 3309).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``BaseTimeDataType`` (line 3164), its ``baseType``
  (lines 3182 and 3184); ``ArgumentBaseTimeDataType`` (lines 3138 and
  3156).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``BaseTimeDataType`` (line 1949) has
  no ``baseType``, as the Element Description's list has it.
* 660.1-G-2: 4.3.2.2.3.1, "General" (of the ``baseType`` attribute),
  p. 4-17, as quoted, and its rules a) and b).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 51 in the manual
<tcs-xtce.html#reading-contradictory-51>`__.

Why no option: the XTCE 1.2 and 1.3 schemas give the time types a ``baseType``
on purpose, with an annotation saying what it is for (XTCE 1.3 schema,
``BaseTimeDataType``, line 3337), so tcs-xtce accepts one in an XTCE 1.3
document; XTCE 1.1's rule belongs to the reading of XTCE 1.1 and 1.2 documents.

.. _contradictory 52:

Contradictory 52: Calibrators as named and aliased items
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says the calibrators "are NameDescription types.
They can be optionally named, have aliases, or have AncillaryData." In
XTCE 1.2 and 1.3 each calibrator is a ``BaseCalibratorType``, which
"Supplies an optional non-reference-able name and short description":
it has a ``name``, a ``shortDescription`` and an ``AncillaryDataSet``,
but no ``AliasSet`` or ``LongDescription``, so a calibrator with
aliases is invalid. The Element Description describes XTCE 1.1, whose
``CalibratorType`` extends ``OptionalNameDescriptionType``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseCalibratorType`` (line 2791), its annotation
  (line 2793), its ``name`` (line 2802).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``BaseCalibratorType`` (line 2648), its annotation
  (line 2650), its ``name`` (line 2659).
* XTCE 1.1 specification: A.2, "Schema Text", p. 50, ``CalibratorType``.
* XTCE 1.1 schema: no contradiction; ``CalibratorType`` (line 1574)
  extends ``OptionalNameDescriptionType`` (line 2819), which has an
  ``AliasSet``.
* 660.1-G-2: 4.3.2.2.6.1, "General" (of the numeric calibrators), p.
  4-39, its note, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 52 in the manual
<tcs-xtce.html#reading-contradictory-52>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema's ``BaseCalibratorType`` (line 2791) has no
``AliasSet``; the Element Description describes XTCE 1.1's ``CalibratorType``,
which matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-160
<xtce-version-differences.html#v1112-160>`__, `1112-161
<xtce-version-differences.html#v1112-161>`__, `1112-163
<xtce-version-differences.html#v1112-163>`__.

.. _contradictory 53:

Contradictory 53: ``changeThreshold`` called a flag
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description calls an encoding's ``changeThreshold`` "A flag
to a real processing system on whether to collect or store this value if
it does not change enough." The schema makes it a number, "the minimum
change in value that is significant ... If the value is unspecified or
zero, any change is significant", a ``NonNegativeLongType`` on an
integer encoding and a ``double`` on a float one; a flag's value such as
``true`` is invalid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``changeThreshold``
  (line 4167); ``FloatDataEncodingType``'s (line 4075).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 3931 and 3839.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no ``changeThreshold``.
* 660.1-G-2: 4.3.2.2.5.6.4, "changeThreshold", p. 4-33, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 53 in the manual
<tcs-xtce.html#reading-contradictory-53>`__.

Why no option: tcs-xtce computes nothing from ``changeThreshold``, so none of
its output depends on the reading; the schema's types (XTCE 1.3 schema,
lines 4075 and 4167) decide only what a document may hold.

Differences between XTCE versions that bear on it: `1112-192
<xtce-version-differences.html#v1112-192>`__.

.. _contradictory 54:

Contradictory 54: What ``signed`` means, and its values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description ties an integer type's ``signed`` to its raw
encoding: "The signed attribute is set to 'unsigned' if encoding is
unsigned (default is 'signed')", and its Tables 4-5, 4-7, 4-14 and 4-16
give ``@signed`` "unsigned" for every unsigned or BCD encoding, even for
a calibrated type whose values may be negative. The schema makes
``signed`` a boolean about the engineering value: "Flag indicating if
the engineering/calibrated data type used should support signed
representation. This should not be confused with the encoding type for
the raw value. The default is true." Under the schema an unsigned count
calibrated to negative values needs ``signed="true"``; under the
Element Description it is unsigned. Nor are "unsigned" and "signed"
values of ``xs:boolean``.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 8, says only that type attributes "provide hints on the precision
  required to store the data".
* XTCE 1.3 schema: ``IntegerDataType``'s ``signed`` (line 3662), its
  annotation (line 3664); ``ArgumentIntegerDataType``'s (lines 3615 and
  3617); ``type="boolean" default="true"``.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.1, p. 8.
* XTCE 1.2 schema: the same, lines 3509 and 3511, and 3462 and 3464.
* XTCE 1.1 specification: A.2, "Schema Text", p. 59: a boolean, default
  true, without an annotation.
* XTCE 1.1 schema: ``IntegerDataType``'s ``signed`` (line 2084), a
  boolean, default true, without an annotation; only the form of the
  value conflicts.
* 660.1-G-2: 4.3.2.4.4.4, "signed Attribute", p. 4-86, as quoted; Table
  4-5, p. 4-111; Table 4-7, p. 4-112; Table 4-14, p. 4-116; Table 4-16,
  p. 4-118.
* 660.0-B-2: as XTCE 1.2, p. 18, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 54 in the manual
<tcs-xtce.html#reading-contradictory-54>`__.

Planned, and not yet implemented, is ``--resolve-open signed-encoding``,
with the resolutions ``reject`` (an integer type is refused where the
readings give it different values: where its ``signed`` disagrees with
its raw encoding under the Element Description's rule, such as
``signed="false"`` with ``twosComplement``, and a raw value with its top
bit set can occur, as only there do ``keep-raw`` and ``wrap`` differ),
``keep-raw`` (``signed`` is only a hint, and the value is the
encoding's: an 8-bit ``twosComplement`` ``FF`` is -1) and ``wrap`` (the
type's sign governs: the raw bits are read as unsigned for an unsigned
type and as two's complement for a signed one, so that the same ``FF``
is 255 for ``signed="false"``, and an ``unsigned`` encoding's ``FF`` is
-1 for ``signed="true"``). Its default will be ``keep-raw``, with
``reject`` and ``wrap`` selectable: an exception, approved by the user,
to the rule that the most restrictive reading is the default, as
``keep-raw`` is the schema's reading and what tcs-xtce does now. See
`Not implemented in the manual <tcs-xtce.html#not-implemented>`__.

.. _contradictory 55:

Contradictory 55: A ``UTF-16`` example without room for its mark
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says "With UTF-16, encoded bits must be prepended with a Byte
Order Mark", and the Element Description agrees that the mark "should be
accounted for in the size"; but its Table 4-4 example ``UTF16Type``
gives an ``encoding="UTF-16"`` string a fixed size of 176 bits,
"Length in bits is 11 characters, 16-bits per character", which leaves
no room for the 16-bit mark: the string holds 10 characters, or
overruns its size by 16 bits.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringEncodingType`` (line 4386), ``UTF-16`` (line
  4395), its annotation (line 4397).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StringEncodingType`` (line 4117),
  ``UTF-16`` (lines 4126 and 4128).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; its ``encoding`` (line 2271) has no
  rule on a mark.
* 660.1-G-2: 4.3.2.5.2, Table 4-4, p. 4-111, ``UTF16Type`` with
  ``<xtce:FixedValue>176</xtce:FixedValue>``; against 4.3.2.4.2.7.2,
  "Encoding Attribute", p. 4-70, its note.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 55 in the manual
<tcs-xtce.html#reading-contradictory-55>`__.

Why no option: the schema (XTCE 1.3 schema, line 4397) and the Element
Description's own note (4.3.2.4.2.7.2, p. 4-70) agree that the mark is part of
the string's size; only the example miscounts.

.. _contradictory 56:

Contradictory 56: A parameter without a ``dataSource``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says that without ``dataSource`` "the default
interpretation ... is that the Parameter is telemetered", and that "a
parameter is considered telemetered unless it is a session variable".
The XTCE 1.2 and 1.3 schemas give ``dataSource`` no default, and say
instead that "A parameter may be local, in which case its parameter type
would have no data encodings". The two also define "constant"
differently: the Element Description "an unchanging telemetered value",
the schema a value "used as a constant in the system (e.g. a vehicle
id)", apart from one that "will have values in telemetry".

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.2, "ParameterSet", p. 8,
  says nothing of data sources.
* XTCE 1.3 schema: ``ParameterType`` (line 1086), its annotation (line
  1088); ``dataSource`` (line 1070), without a default;
  ``TelemetryDataSourceType`` (line 1261), its annotation (line 1263).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterType`` (lines 1049 and 1051),
  ``dataSource`` (line 1033), ``TelemetryDataSourceType`` (lines 1224
  and 1226).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``dataSource`` (lines 635 and 637), the same
  "constant" and no default; nothing on local parameters, so only the
  meaning of "constant" conflicts.
* 660.1-G-2: 4.3.3.1, "General", p. 4-122, and 4.3.3.6, "dataSource
  Attribute", p. 4-127, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 56 in the manual
<tcs-xtce.html#reading-contradictory-56>`__.

Why no option: tcs-xtce ignores ``dataSource``, and a parameter in a packet
needs an encoding whatever its source, so none of its output depends on the
reading.

.. _contradictory 57:

Contradictory 57: Which way a command's calibrator runs
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema defines every calibrator as one that transforms "a source
data type raw/uncalibrated value (e.g. an integer count from a
spacecraft) to an engineering unit/calibrated value", for arguments as
for parameters. The Element Description says command calibrators "take
values that are already in their proper units and convert them to an
encoding for uplink": the same polynomial or spline maps engineering
values to raw ones. A tool must invert the curve to send a command under
the schema, and evaluate it directly under the Element Description, and
the two give different bits.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CalibratorType`` (line 2813), its annotation (line
  2815), as quoted; ``DefaultCalibrator`` (lines 4053 and 4055, and 4146
  and 4148).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``CalibratorType`` (lines 2670 and 2672),
  ``DefaultCalibrator`` (lines 3817 and 3819, and 3910).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``CalibratorType`` (lines 1574 and
  1576): "convert to and from bit compacted numerical data".
* 660.1-G-2: 4.4.2.1, "General" (of command parameter types), p. 4-160,
  its third bullet, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 57 in the manual
<tcs-xtce.html#reading-contradictory-57>`__.

.. _contradictory 77:

Contradictory 77: An aggregate member that is an array
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets a ``Member``'s ``typeRef`` name any type, an array type
included, but its annotation of ``MemberType`` says "References to an array
data type is currently not supported". The Element Description says the
opposite: "Further members can now point to ArrayParamaterTypes".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MemberType`` (line 3670), its annotation (line 3672):
  "References to an array data type is currently not supported", and its
  ``typeRef``, a ``NameReferenceType`` that may name any type.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``MemberType`` (lines 3517 and 3519).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``Member`` (line 1893): "The other
  DataType may be any other DataType".
* 660.1-G-2: 4.3.2.4.11.2, "MemberList/Member Elements", p. 4-110:
  "Further members can now point to ArrayParamaterTypes"; 5.9, "Array
  Parameters", p. 5-30: "a member of an Aggregate can refer to an
  ArrayParameterType in XTCE 1.2 now".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 77 in the manual
<tcs-xtce.html#reading-contradictory-77>`__.

Differences between XTCE versions that bear on it: `1112-226
<xtce-version-differences.html#v1112-226>`__.

.. _contradictory 81:

Contradictory 81: How an argument type's ``ValidRangeSet`` inherits
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IntegerArgumentType`` or ``FloatArgumentType`` with a ``baseType``
may give a ``ValidRangeSet`` where its base type has one too. The Green
Book says two things of it, in one paragraph:

* Its ranges replace the base type's: argument types inherit as
  parameter types do, and Table 4-2 has a parameter type's
  ``ValidRange`` override its base type's, unless it is empty.
* Its ranges come before the base type's: the same paragraph names the
  ``ValidRangeSet`` as a difference, "Child items are to be prefixed to
  any parent content".

The XTCE 1.1 schema suggests a third: an argument type's
``ValidRangeSet`` is "Used to further bound argument values inside the
ValidRange for the overall Data Type", so that its ranges are bounded by
the base type's, a value being valid only where it lies in both.

The three differ wherever both types have ranges: replaced, a value in
the base type's ranges and not in the derived type's is invalid;
prefixed, it is valid; bounded, a value in the derived type's ranges and
not in the base type's is invalid too.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``IntegerArgumentType`` (line 1974)
  and ``FloatArgumentType`` (line 1958) have a ``ValidRangeSet``, and
  ``ArgumentBaseDataType``'s ``baseType`` (line 3282) says only, of every
  type, that it "will inherit all the attributes from the baseType any of
  which may be redefined in this type definition".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the same, ``FloatArgumentType`` (line
  1894) and ``IntegerArgumentType`` (line 1910), and ``baseType`` (line
  1940).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: bounded, though not said for a ``baseType``:
  ``IntegerArgumentType`` (line 896) and ``FloatArgumentType`` (line
  918) have a ``ValidRangeSet`` whose annotation (lines 903 and 925)
  says it is "Used to further bound argument values inside the
  ValidRange for the overall Data Type".
* 660.1-G-2: replaced: 4.4.4.2, "ArgumentType Inheritance", p. 4-161:
  "ArgumentType inheritance behaves in a similar way to ParameterType
  inheritance (see 4.3.2.2.3)", whose Table 4-2, "Specific ParameterType
  Inheritance Rules", p. 4-19, for ``IntegerParameterType/ValidRange``
  and ``FloatParameterType/ValidRange``: "The child overrides the
  parent's if supplied; otherwise, ... An empty ValidRange cannot
  override one with content". Prefixed: the same 4.4.4.2, its second
  difference: "FloatArgumentType and IntegerArgument have a ValidRangeSet
  element. Child items are to be prefixed to any parent content, or the
  child gets the parent's content if it is not specified."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 81 in the manual
<tcs-xtce.html#reading-contradictory-81>`__.

Differences between XTCE versions that bear on it: `1112-319
<xtce-version-differences.html#v1112-319>`__, `1112-353
<xtce-version-differences.html#v1112-353>`__, `1112-367
<xtce-version-differences.html#v1112-367>`__.

.. _contradictory 86:

Contradictory 86: A polynomial's terms by place or by exponent
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``PolynomialCalibrator`` lists its ``Term`` elements, each with a
required ``coefficient`` and a required ``exponent``. The schemas'
annotation of the polynomial calibrator, in XTCE 1.1, 1.2 and 1.3, also
says which power each coefficient goes with by its place: the first with x to the
power 0, the second with x to the power 1, and so on. The two disagree
wherever the list isn't complete and in increasing order: a lone term of
exponent 1 is x times its coefficient by its exponent, and a constant by
its place; terms of exponents 0 and 2 give a square by their exponents,
and a line by their places; and terms out of order put their
coefficients on other powers.

Settled (the user, 2026-12-19): a term's power is its ``exponent``. The
annotation's sentence describes how a complete list in increasing order
is usually laid out, not a rule: read as a rule, it would make the
required ``exponent`` meaningless, as every term's power would be known
from its place alone. So no reading by place is offered, and a list with
powers missing, with gaps or out of order is read by exponent.

What no source says is what two or more terms of one exponent in one
polynomial mean: the annotation's reading has none, as each place has
its own power, and nothing else addresses it. Their coefficients may
add, as the terms of a written polynomial do, or the last may replace
the earlier ones, as a later setting replaces an earlier one. That part
is undefined, and ``--resolve-open polynomial-terms`` gives a choice of
readings: ``accumulate`` and ``override``.

Other implementations, as their code reads (checked 2026-12-19), all
take a term's power from its ``exponent``, none from its place, and
differ on terms of one exponent:

* Accumulate, every term counting: space_packet_parser 6.2.0, whose
  ``PolynomialCalibrator.calibrate`` (``calibrators.py``) sums each
  term's coefficient times x to the power of its exponent over every
  term; and tcs-xtce before ``polynomial-terms`` was added.
* Override, a later term replacing an earlier one: Yamcs 5.14.2, whose
  ``XtceStaxReader.readPolynomialCalibrator`` keeps the coefficients in
  a map keyed by exponent; and COSMOS (OpenC3) 7.6.0, whose XTCE parser
  (``packets/parsers/xtce_parser.rb``) stores each coefficient at its
  exponent's index of the conversion's coefficients, any powers between
  them left 0.

Locations:

* XTCE 1.3 specification: 6.2.2, "Polynomial", p. 16, calls it simply a
  polynomial expression, with an example; 6.3, "The Schema", p. 16,
  makes the schema normative.
* XTCE 1.3 schema: ``PolynomialCalibratorType`` (line 2883), its
  annotation (line 2885), which gives the powers by place, as described
  above; ``TermType`` (line 5611), whose ``exponent`` (line 5620) is a
  required non-negative integer.
* XTCE 1.2 specification: not addressed beyond the schema.
* XTCE 1.2 schema: the same, ``PolynomialCalibratorType`` (line 2740),
  its annotation (line 2742), and ``TermType`` (line 5256), its
  ``exponent`` (line 5265).
* XTCE 1.1 specification: 7.2.2, "Polynomial", p. 16, the same as 1.3's
  6.2.2; A.2, "Schema Text", p. 50, reprints the 1.1 schema's annotation
  below.
* XTCE 1.1 schema: the same: the ``PolynomialCalibrator`` element (line
  1593), its annotation (line 1595), gives the powers by place, as
  described above; ``PolynomialType`` (line 2871) is annotated only as a
  polynomial expression, with an example, and its ``Term`` (line 2876)
  has a required ``exponent`` (line 2882), a ``double`` there.
* 660.1-G-2: 4.3.2.2.6.3.1, "General" (of ``PolynomialCalibrator``),
  pp. 4-42 and 4-43: the polynomial is a series of terms, each with a
  coefficient and an exponent; 4.3.2.2.6.3.3.3, "exponent Attribute", p.
  4-44: an exponent is a non-negative integer, with an example of five
  terms of exponents 0 to 4, given in order.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Text to correct, for a committee proposal: the XTCE 1.2 schema's
annotation of ``PolynomialCalibratorType`` (line 2742), carried from
XTCE 1.1 (line 1595) and into XTCE 1.3 (line 2885), should give each
term's power by its ``exponent``, and say whether two terms may have
one exponent and, if so, what they mean.

tcs-xtce's reading: `contradictory 86 in the manual
<tcs-xtce.html#reading-contradictory-86>`__.

.. _contradictory 82:

Contradictory 82: Which of an alarm's contexts gives its level
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter type's alarm may have several ``ContextAlarm`` elements and a
``DefaultAlarm``. The Green Book says three things of which gives the
level:

* The first context whose ``ContextMatch`` holds: "The first context to
  evaluate to 'true' is used to indicate which alarm to process", and
  the schema has the contexts processed "in list order".
* All contexts whose ``ContextMatch`` holds: "they all must be evaluated
  to determine if they are active", which says nothing of how their
  levels combine.
* A context whose ``ContextMatch`` holds but that finds nothing wrong
  passes on to the next and the default: "if none of them are active or
  in the alarm state, the default alarm should be considered next".

They differ where two contexts' ``ContextMatch`` hold at once, and, for
the third, where a context's holds and its own alarm raises no level
while a later context's or the default's would.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: in list order: ``NumericContextAlarmListType`` (line
  1021), annotation (line 1023): "Process the contexts in list order.";
  the same of ``EnumerationContextAlarmListType`` (annotation, line 964),
  ``BinaryContextAlarmListType`` (line 5878),
  ``BooleanContextAlarmListType`` (line 5908),
  ``StringContextAlarmListType`` (line 6257) and
  ``TimeContextAlarmListType`` (line 6301).
* XTCE 1.3 schema, an empty context: ``ContextMatchType``'s annotation
  (line 4714) says a match may have an "empty context change", which replaces
  the default with nothing. Every ``ContextAlarm`` has a ``ContextMatch`` of
  that type, and an alarm's content is all optional (``AlarmType``'s choice,
  line 5805; ``NumericAlarmType``'s ranges, lines 6180 to 6190), so a
  ``ContextAlarm`` with only its ``ContextMatch`` is valid, and when it holds
  the default isn't used: this bears on ``context-alarms:fall-through``, which
  goes on to the default when a context raises no level.
* XTCE 1.2 schema: the same of ``EnumerationContextAlarmListType``
  (annotation, line 927), ``NumericContextAlarmListType`` (line 986),
  ``BinaryContextAlarmListType`` (line 5495) and
  ``StringContextAlarmListType`` (line 5839); its
  ``BooleanContextAlarmListType`` (line 5519) and
  ``TimeContextAlarmListType`` (line 5873) say nothing of it.
* XTCE 1.2 and 1.1 specifications: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: first: 4.3.2.3.2, DefaultAlarm and ContextAlarmList, p.
  4-46: "ContextAlarms are defined for certain contexts and take
  precedence over the DefaultAlarm. The first context to evaluate to
  'true' is used to indicate which alarm to process."; all: 4.3.2.3.4,
  ContextAlarmList, p. 4-53: "There can be any number of these since it
  is a list, and they all must be evaluated to determine if they are
  active."; passing on: the same, p. 4-53: "Finally if none of them are
  active or in the alarm state, the default alarm should be considered
  next.", and p. 4-54: "it is something like a chain of if-then-else
  statements".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 82 in the manual
<tcs-xtce.html#reading-contradictory-82>`__.

Differences between XTCE versions that bear on it: `1112-618
<xtce-version-differences.html#v1112-618>`__, `1112-655
<xtce-version-differences.html#v1112-655>`__, `1112-675
<xtce-version-differences.html#v1112-675>`__, `1112-717
<xtce-version-differences.html#v1112-717>`__, `1213-141
<xtce-version-differences.html#v1213-141>`__, `1213-148
<xtce-version-differences.html#v1213-148>`__, `1213-157
<xtce-version-differences.html#v1213-157>`__.

.. _contradictory 83:

Contradictory 83: Whether a run of alarm samples crosses a change of context
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``minViolations`` and ``minConformance`` are attributes of each alarm
definition, the ``DefaultAlarm`` and each ``ContextAlarm``: each counts
"successive instances" that meet its alarm conditions, or don't. Nothing
says whether a run of successive samples carries across a change of
context, when one sample is judged by one definition and the next by
another. The Green Book says two things:

* One count per parameter: "the number of successive violations that
  must occur before the Parameter is in the alarm state", the state
  being the parameter's, whichever definition judges each sample.
* A state per context: "if none of them are active or in the alarm
  state", each context alarm being in the alarm state or not of its
  own, so that each counts only the samples it judges.

They differ where an alarm has more than one definition (two or more
``ContextAlarm`` elements, or a ``ContextAlarm`` and a ``DefaultAlarm``)
and one of them has ``minViolations`` or ``minConformance`` above 1.
Under a state per context, what becomes of a context's run while another
context applies is `undefined 89`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), ``minViolations`` (line
  5817), annotation (line 5819): "The number of successive instances
  that meet the alarm conditions for the alarm to trigger. The default
  is 1."; ``minConformance`` (line 5822), annotation (line 5824): "the
  number of successive instances that do not meet the alarm conditions
  to leave the alarm state".
* XTCE 1.2 schema: the same, ``AlarmType`` (line 5419),
  ``minViolations`` (line 5439) and ``minConformance`` (line 5444).
* XTCE 1.2 and 1.1 specifications: not addressed.
* XTCE 1.1 schema: ``AlarmType`` (line 3010), ``minViolations`` (line
  3026): "Number of successive instances that meet the alarm conditions
  for the Alarm to trigger."; no ``minConformance``.
* 660.1-G-2: one count: 4.3.2.3.3.1, minViolations, p. 4-49: "The
  minViolations attribute is simply the number of successive violations
  that must occur before the Parameter is in the alarm state."; a state
  per context: 4.3.2.3.4, ContextAlarmList, p. 4-53: "Finally if none of
  them are active or in the alarm state, the default alarm should be
  considered next."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 83 in the manual
<tcs-xtce.html#reading-contradictory-83>`__.

Containers and streams
----------------------

.. _contradictory 15:

Contradictory 15: ``RepeatEntry`` ``Count``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3's schema says the count is the number of appearances, 1 being
no repetition, and must be positive. The Element Description says it is
the number of repeats after the first, so a count of 1 gives two entries,
and allows a count of 0. The readings give different bits for every
count. XTCE 1.1 and 1.2 say only "repeated X times, where X is the
Count", which fits either.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RepeatType`` (line 5549), its annotation (line
  5551): "A Count of 1 indicates no repetition"; its ``Count`` (lines 5554
  and 5556): "The value must be positive where 1 is the same as not
  specifying a RepeatEntry element at all." ``ArgumentRepeatType``'s
  ``Count`` (lines 5571 and 5573) still says "the count of repeated
  structures".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``RepeatType`` (lines 5194 and 5196): "Hold a
  structure that can be repeated X times, where X is the Count"; its
  ``Count`` (lines 5199 and 5201): "the count of repeated structures".
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 73, reprints ``RepeatType``.
* XTCE 1.1 schema: as XTCE 1.2, ``RepeatType`` (lines 2913 and 2915), its
  ``Count`` (lines 2918 and 2920).
* 660.1-G-2: 4.3.4.8.10.3.2, "Count Element", p. 4-148: "If the count is
  one, the entry repeats one time, resulting in two entries"; 5.3.3,
  "RepeatEntry", p. 5-8: "A RepeatEntry is defined as the original entry
  + (the original entry × repeat count). A RepeatEntry of '0' is the same
  as an entry without RepeatEntry".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 15 in the manual
<tcs-xtce.html#reading-contradictory-15>`__.

Differences between XTCE versions that bear on it: `1213-080
<xtce-version-differences.html#v1213-080>`__, `1213-081
<xtce-version-differences.html#v1213-081>`__.

.. _contradictory 16:

Contradictory 16: ``RepeatEntry`` ``Offset``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3's schema says the offset between repeats defaults to 0,
contiguous. The Element Description says an ``offsetSizeInBits`` gives
the offset and defaults to one; XTCE 1.2 and 1.3 have no such attribute.
XTCE 1.1 had one, on ``Offset``, with a default of 1, without saying what
it measures.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RepeatType`` (line 5549), its annotation (line
  5551): "The Offset default is 0 when not specified"; its ``Offset``
  (lines 5559 and 5561): "The default is 0, which is contiguous", and
  "Empty offset after the last repeat count is not implicitly reserved".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``RepeatType``'s ``Offset`` (line 5204), with no
  annotation or default.
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 73, reprints the ``offsetSizeInBits`` attribute.
* XTCE 1.1 schema: ``RepeatType``'s ``Offset`` (lines 2923 and 2925):
  "Indicates the distance between repeating entries", with
  ``offsetSizeInBits`` (line 2930) ``default="1"``.
* 660.1-G-2: 4.3.4.8.10.3.1, "General" (of "RepeatEntry"), p. 4-148: "The
  optional offsetSizeInBits specifies the offset between repeats
  (defaults to one)."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 16 in the manual
<tcs-xtce.html#reading-contradictory-16>`__.

Why no option: an XTCE 1.3 document's ``Offset`` has the default its schema
states, 0, with no space reserved after the last repeat (lines 5551 and 5561);
the ``offsetSizeInBits`` with a default of 1 that the Element Description
describes is XTCE 1.1's, and matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-410
<xtce-version-differences.html#v1112-410>`__, `1112-412
<xtce-version-differences.html#v1112-412>`__, `1213-082
<xtce-version-differences.html#v1213-082>`__.

.. _contradictory 17:

Contradictory 17: Criteria on a derived container's own entries
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text says a ``RestrictionCriteria`` constrains
entries "from the parent Container". The Element Description gives a
derived container whose criterion compares an entry of its own, which the
abstract parent doesn't have, and calls it legal. A criterion may compare
only the base's values, or the derived container's too.

Locations:

* XTCE 1.3 specification: 6.1.3.2.3, "CommandContainer", p. 15: "Just
  like SequenceContainers, the function of RestrictionCriteria is to
  constrain the values of one or more entries from the parent Container";
  6.1.2.3.1, "BaseContainer", p. 9: "used as a constraint to identify a
  SequenceContainer subtype from its BaseContainer".
* XTCE 1.3 schema: ``BaseContainerType``'s ``RestrictionCriteria``
  (lines 447 and 449): "the conditions that must evaluate to true in order
  for this container to be an extension of the parent container", without
  saying whose entries.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.3, p. 15, and 6.1.2.3.1,
  p. 9.
* XTCE 1.2 schema: the same, ``BaseContainerType``'s
  ``RestrictionCriteria`` (lines 410 and 412).
* XTCE 1.1 specification: 7.1.3.2.3, "CommandContainer", p. 16, and
  7.1.2.3.1, "BaseContainer", p. 10, with the same words.
* XTCE 1.1 schema: ``SequenceContainerType``'s ``RestrictionCriteria``
  (lines 332 and 334): "Given that this Container is the Base container
  type, RestrictionCriteria lists conditions that must be true for this
  Container to be 'this' subContainer type".
* 660.1-G-2: 4.3.4.9.3, "RestrictionCriteria Element", p. 4-151: "the
  following construction is legal, and ID is visible to the
  RestrictionCriteria comparisons", for a ``DerivedContainer`` whose own
  ``EntryList`` holds ``ID``. Also 4.3.4.9.5.3, p. 4-154: "they are not
  required by the specification to refer to parameters in the container
  being inherited"; Table 4-19, p. 4-153: "a child's restrictions apply to
  both its EntryList and any inherited entries".
* 660.0-B-2: as XTCE 1.2, pp. 25 and 19.

tcs-xtce's reading: `contradictory 17 in the manual
<tcs-xtce.html#reading-contradictory-17>`__.

.. _contradictory 18:

Contradictory 18: ``NextContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema puts ``NextContainer`` after the match criteria of a
``RestrictionCriteria``, whose annotation lists "a graph of containers"
among the constraints as if it were another choice; it is the container
"that must follow this container in the stream sequence". The Element
Description puts it inside a ``ComparisonList``, which the schema
doesn't allow, and says the container holding it "is not processed unless
the container specified ... is matched", without saying which comes
first. A ``CommandContainer``'s ``BaseContainer`` may hold one as well.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``RestrictionCriteriaType`` (line 845), its annotation
  (line 847): "Constraint conditions may be a comparison, a list of
  comparisons, a boolean expression, or a graph of containers that are
  instantiable"; it extends ``MatchCriteriaType`` (a choice, line 5250)
  with ``NextContainer`` (lines 852 and 854): "Reference to the named
  container that must follow this container in the stream sequence."
  ``CommandContainerType``'s ``BaseContainer`` (line 1881) is the same
  ``BaseContainerType`` (line 442), so a command's
  ``RestrictionCriteria`` may hold a ``NextContainer`` too.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``RestrictionCriteriaType`` (lines 808 and
  810), ``NextContainer`` (lines 815 and 817).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 26, reprints the annotation.
* XTCE 1.1 schema: ``SequenceContainerType``'s ``RestrictionCriteria``
  (lines 332 and 334): "May be a simple Comparison List, a Boolean
  Expression, and/or in a Graph of containers established by the
  NextContainer", the same extension with ``NextContainer`` (line 340),
  unannotated; likewise in ``CommandContainerType`` (lines 1286, 1288 and
  1294).
* 660.1-G-2: 4.3.4.9.4, "NextContainer Element", pp. 4-151 and 4-152:
  "The container that holds this NextContainer element ... is not
  processed unless the container specified in this element's containerRef
  attribute is matched", with an example putting ``NextContainer`` in a
  ``ComparisonList``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 18 in the manual
<tcs-xtce.html#reading-contradictory-18>`__.

Differences between XTCE versions that bear on it: `1112-387
<xtce-version-differences.html#v1112-387>`__, `1112-389
<xtce-version-differences.html#v1112-389>`__.

.. _contradictory 19:

Contradictory 19: ``IndirectParameterRefEntry``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In an entry list, the schema calls an ``IndirectParameterRefEntry`` a
previous, not last reported, value of a parameter. Its type's
annotation, and the Element Description, make it an entry whose
parameter is named by the value of a ``ParameterInstance``, for dwell
telemetry.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EntryListType``'s ``IndirectParameterRefEntry``
  (lines 560 and 562), and ``CommandContainerEntryListType``'s (lines 1834
  and 1836): "Specify a previous (not last reported) value of a Parmeter
  to be a part of this container layout definition."; but
  ``IndirectParameterRefEntryType`` (lines 572 and 574): "An entry whose
  name is given by the value of a ParamameterInstance.  This entry may be
  used to implement dwell telemetry streams."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EntryListType`` (lines 523 and 525),
  ``CommandContainerEntryListType`` (lines 1775 and 1777) and
  ``IndirectParameterRefEntryType`` (lines 535 and 537).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 29, reprints ``IndirectParameterRefEntryType``.
* XTCE 1.1 schema: no contradiction; ``EntryListType``'s
  ``IndirectParameterRefEntry`` (line 464) has no annotation, and
  ``IndirectParameterRefEntryType`` (lines 524 and 526) has the dwell
  annotation.
* 660.1-G-2: 4.3.4.8.8, "IndirectParameterRefEntry", pp. 4-144 and 4-145:
  it "reads a parameter instance that contains the name of the parameter
  to include in the container" and "may be used to implement telemetry
  streams".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 19 in the manual
<tcs-xtce.html#reading-contradictory-19>`__.

Why no option: the type's own annotation (XTCE 1.3 schema, line 574), its
``aliasNameSpace`` attribute (line 581), which has a use only when the
instance's value names a parameter, and the Element Description (4.3.4.8.8,
pp. 4-144 and 4-145) all make it a dwell entry; only the element's
one-line annotation (lines 562 and 1836) differs, and a previous value has no
meaning as bits being decoded.

Differences between XTCE versions that bear on it: `1112-422
<xtce-version-differences.html#v1112-422>`__, `1112-501
<xtce-version-differences.html#v1112-501>`__.

.. _contradictory 20:

Contradictory 20: Segment ``order``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The segment entries' annotations say the first segment has
``order="0"``, but ``order`` is a positive integer, at least 1; the
Element Description's example numbers from 0. Nor is it said whether the
first part is the most significant.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StreamSegmentEntryType`` (lines 754 and 756),
  ``ParameterSegmentRefEntryType`` (lines 629 and 631) and
  ``ContainerSegmentRefEntryType`` (lines 506 and 508): "the first segment
  order="0""; their ``order`` attributes (lines 761, 636 and 513) are
  ``PositiveLongType``, whose ``minInclusive`` is 1 (lines 6331 and 6336);
  likewise the ``Argument...Segment...`` types' ``order`` (lines 328, 387
  and 399).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StreamSegmentEntryType`` (lines 717, 719
  and 724), ``ParameterSegmentRefEntryType`` (lines 592, 594 and 599),
  ``ContainerSegmentRefEntryType`` (lines 469, 471 and 476),
  ``PositiveLongType`` (line 5898).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  pp. 28 and 29, reprints the annotations.
* XTCE 1.1 schema: the same annotations, with ``order`` a
  ``positiveInteger``: ``ParameterSegmentRefEntryType`` (lines 478, 480
  and 485), ``ContainerSegmentRefEntryType`` (lines 500, 502 and 507),
  ``StreamSegmentEntryType`` (lines 512, 514 and 519).
* 660.1-G-2: 4.3.4.8.7, "StreamSegmentRefEntry", p. 4-144:
  ``streamRef="VID_FRAME_22of1024" order="21"``, numbering from 0;
  4.3.4.8.6, "ContainerSegmentRefEntry", p. 4-144: "The optional order
  attribute can be used to mark the order of the segments", without a
  first value.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 20 in the manual
<tcs-xtce.html#reading-contradictory-20>`__.

Differences between XTCE versions that bear on it: `1112-418
<xtce-version-differences.html#v1112-418>`__, `1112-429
<xtce-version-differences.html#v1112-429>`__, `1112-492
<xtce-version-differences.html#v1112-492>`__, `1112-504
<xtce-version-differences.html#v1112-504>`__, `1112-505
<xtce-version-differences.html#v1112-505>`__.

.. _contradictory 21:

Contradictory 21: ``idlePattern``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a container's idle pattern fills its unallocated space.
The Element Description says it is the pattern of the whole container
when no telemetry is received, for CCSDS idle packets.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType``'s ``idlePattern`` (lines 664
  and 666): "The idle pattern is part of any unallocated space in the
  container.  This is uncommon."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SequenceContainerType``'s ``idlePattern``
  (lines 627 and 629).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 26, reprints the annotation.
* XTCE 1.1 schema: ``SequenceContainerType``'s annotation (lines 321 and
  323): "The idle pattern is part of any unallocated space in the
  Container"; ``idlePattern`` (line 352).
* 660.1-G-2: 4.3.4.4, "idlePattern Attribute", p. 4-135: "the expected
  container pattern when no telemetry is received. For CCSDS missions,
  this applies to special idle packets".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 21 in the manual
<tcs-xtce.html#reading-contradictory-21>`__.

Differences between XTCE versions that bear on it: `1112-382
<xtce-version-differences.html#v1112-382>`__, `1213-071
<xtce-version-differences.html#v1213-071>`__.

.. _contradictory 22:

Contradictory 22: Including an abstract container that others derive from
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says only that an abstract container is not instantiated. The
Element Description says a ``ContainerRefEntry`` to one includes the
derived containers whose criteria match, all of them as a union if more
than one does, and the abstract one itself if none does and it has
content; but its 5.5 says "the abstract container is always included".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType``'s ``abstract`` (lines 659
  and 661): "Abstract container definitions that are not instantiated,
  rather only used as bases to inherit from"; ``ContainerRefEntryType``
  (line 496) says nothing of abstract containers.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``abstract`` (lines 622 and 624),
  ``ContainerRefEntryType`` (line 459).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 26: "Parent sequence containers may be marked as "abstract"".
* XTCE 1.1 schema: ``SequenceContainerType``'s annotation (line 323), as
  the reprint; ``abstract`` (line 351) is unannotated.
* 660.1-G-2: 4.3.4.8.5.2, "Dynamic Container Matching", p. 4-143: "If no
  match occurs, and the original abstract container being referred to has
  content in its EntryList, then that container is treated as any other
  container and is included" and "If multiple derived containers of that
  abstract container match, all will be dynamically included as a union";
  5.5, "Dynamic Container Matching", p. 5-15: "If no child matches occur,
  the abstract container itself is inserted", "A union of two or more
  containers is defined as a block large enough to hold the largest
  EntryList among them ... one container overlays the other" and "The
  order of evaluation of the conditions in each derived child are
  defined by the implementer", and p. 5-16: "As stated in the rules, the
  abstract container is always included"; 6.2.5, "Pattern with Dynamic
  SecondaryHeader Matching", p. 6-3, which relies on it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 22 in the manual
<tcs-xtce.html#reading-contradictory-22>`__.

Differences between XTCE versions that bear on it: `1112-379
<xtce-version-differences.html#v1112-379>`__, `1112-381
<xtce-version-differences.html#v1112-381>`__.

.. _contradictory 43:

Contradictory 43: The stream example's sync pattern
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's stream example gives a ``SyncPattern`` of
``pattern="1ACFFC1D"``, the 32-bit CCSDS attached sync marker, with
``patternLengthInBits="8"``. The schema says to "truncate the pattern
from the left", which leaves the 8 bits ``1D``; the example surely means
the whole 32-bit marker, so either its length or the schema's rule is
not what was meant. The same example's ``frameLengthInBits="8196"`` is
not a whole number of octets (1024.5); 8192 was probably meant. The
schema doesn't require whole octets, so that is a likely slip rather
than an invalid value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SyncPatternType`` (line 3089): ``pattern`` (line
  3093), its annotation (line 3095): "CCSDS ASM for non-turbocoded frames
  = 1acffc1d"; ``patternLengthInBits`` (line 3105), its annotation (line
  3107): "truncate the pattern from the left".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``SyncPatternType`` (line 2946), ``pattern``
  (lines 2950 and 2952), ``patternLengthInBits`` (lines 2962 and 2964).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 52, ``SyncPattern``:
  "CCSDS ASM for non-turbocoded frames = 1acffc1d" and "truncate the
  pattern from the left".
* XTCE 1.1 schema: the same, inside ``FixedFrameStreamType``'s
  ``SyncPattern`` (line 1700): ``pattern`` (lines 1705 and 1707),
  ``patternLengthInBits`` (lines 1717 and 1719).
* 660.1-G-2: 4.3.6, StreamSet, p. 4-156:
  ``<xtce:SyncPattern pattern="1ACFFC1D" patternLengthInBits="8"/>``;
  and ``<xtce:FixedFrameStream name="CCSDS" frameLengthInBits="8196"
  pcmType="NRZM">``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 43 in the manual
<tcs-xtce.html#reading-contradictory-43>`__.

Why no option: the schema's rule (XTCE 1.3 schema, line 3107) is explicit, and
only the example's length disagrees with it.

.. _contradictory 44:

Contradictory 44: An ``IncludeCondition`` the 5.5 example doesn't have
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In the Element Description's dynamic container matching example, a note
says the ``MySecondaryHeader`` container "is only included if
SecondaryHeaderFlag is '1'", and the next note speaks of "the
IncludeCondition", as does its Figure 5-4 ("{SecHdrFlg == 1}"); but the
example's ``ContainerRefEntry`` to ``MySecondaryHeader`` has no
``IncludeCondition``. Only the derived containers' criteria test
``SecondaryHeaderFlag``, and under 5.5's own rule "the abstract
container is always included" (`contradictory 22`_). Nor has
``MyPacket1`` a ``BaseContainer``: it doesn't derive from the abstract
``Header``, which holds ``SecondaryHeaderFlag`` and ``ID``, and nothing
else in the example does, so the two values that ``TimeStamp1``'s and
``TimeStamp2``'s criteria test are never in ``MyPacket1``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; an entry's optional
  ``IncludeCondition`` is ``SequenceEntryType``'s (line 687).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``IncludeCondition`` (line 650).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``IncludeCondition`` (line 390).
* 660.1-G-2: 5.5, Dynamic Container Matching, p. 5-18: ``MyPacket1``'s
  ``<xtce:ContainerRefEntry containerRef="MySecondaryHeader"/>``, with no
  ``IncludeCondition`` and no ``BaseContainer``, and ``<xtce:SequenceContainer
  name="Header" abstract="true">`` with ``<xtce:ParameterRefEntry
  parameterRef="SecondaryHeaderFlag"/>`` and ``<xtce:ParameterRefEntry
  parameterRef="ID"/>``; p. 5-19, the criteria of ``TimeStamp1`` and
  ``TimeStamp2``, ``<xtce:Comparison parameterRef="SecondaryHeaderFlag"
  value="1"/>``, and Notes 1 and 2: "the MySecondaryHeader container is only
  included if SecondaryHeaderFlag is '1'." and "If the IncludeCondition is
  true (SecondaryHeaderFlag == '1'), then dynamic container matching can be
  processed."; p. 5-20, Figure 5-4, Dynamic Container Match Example:
  "{SecHdrFlg == 1}"; p. 5-16: "the abstract container is always included".
* 660.0-B-2: not addressed.

tcs-xtce's reading: `contradictory 44 in the manual
<tcs-xtce.html#reading-contradictory-44>`__.

.. _contradictory 45:

Contradictory 45: "Otherwise it is always included"
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.2 and 1.3 say an entry "will only be included in the sequence when
this condition is true, otherwise it is always included". Read as
written, the second clause undoes the first: an entry whose condition is
false is included anyway, which the same annotation's next sentence
contradicts ("When the include condition evaluates to false, it is as if
the entry does not exist"). XTCE 1.1's annotation has, in the place of
that clause, "If no IncludeCondition is given, then it is will be
included", which is presumably what "otherwise" was meant to say. The
Element Description has only the first reading: the entry is included
when its condition holds.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line
  687), its annotation (line 689): "This entry will only be included in
  the sequence when this condition is true, otherwise it is always
  included.  When the include condition evaluates to false, it is as if
  the entry does not exist"; the same annotation on
  ``ArgumentSequenceEntryType``'s ``IncludeCondition`` (lines 724 and
  726).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``SequenceEntryType``'s
  ``IncludeCondition`` (lines 650 and 652) and
  ``ArgumentSequenceEntryType``'s (lines 687 and 689).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 27,
  ``IncludeCondition``: "This entry will only be included in the sequence
  when this condition is true. If no IncludeCondition is given, then it
  is will be included."
* XTCE 1.1 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line
  390), its annotation (line 392): "If no IncludeCondition is given, then
  it is will be included."
* 660.1-G-2: 4.3.4.8.2, EntryList Entry Pattern, p. 4-141:
  "IncludeCondition allows for the optional inclusion of an item in the
  EntryList given some condition"; 4.3.4.8.10.4, IncludeCondition
  Element, p. 4-149: "The IncludeCondition conditionally includes the
  entry."; 5.3.4, IncludeCondition, p. 5-8: "the parameter CheckSum is
  included if the parameter instance of CSFlag (instance 0) is set to
  '1'."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 45 in the manual
<tcs-xtce.html#reading-contradictory-45>`__.

Why no option: read literally, the clause would make an ``IncludeCondition`` do
nothing, which the schema's next sentence (XTCE 1.3 schema, line 689), XTCE
1.1's annotation (XTCE 1.1 schema, line 392) and the Element Description
(4.3.4.8.10.4, p. 4-149; 5.3.4, p. 5-8) all deny.

Differences between XTCE versions that bear on it: `1112-405
<xtce-version-differences.html#v1112-405>`__.

.. _contradictory 48:

Contradictory 48: Slips in the Element Description
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Several places in the Element Description contradict the rest of it,
or the schema, in small ways:

* 4.3.4.8.5.2 says "Subsection 5.4.4 contains full explanation" of
  dynamic container matching, and 4.3.7.3 points to 5.4.4 for an
  example of a ``MathAlgorithm``; 5.4.4 is "CommandContainerSet
  Inheritance". The explanation is in 5.5, Dynamic Container Matching,
  and the example in 5.11, Defining Pseudo-Parameters.
* 4.3.2.3.4, on ``ContextAlarmList``, says "the final else is the
  DefaultCalibrator"; the section, and the paragraph before, are about
  the default alarm.
* 4.3.2.2.5.3, on ``Parity`` with ``reference="end"``, gives "offset=length
  of item -1" as both "the first bit in the stream of the item" and the
  "parity location"; the section then breaks off at "The Checksum...".
* Names the schema doesn't have: ``ArgumentStreamSegmentRefEntryType``
  (``ArgumentStreamSegmentEntryType``);
  ``FromBinaryTransformationAlgorithm`` and
  ``ToBinaryTransformationAlgorthm`` (``FromBinaryTransformAlgorithm`` and
  ``ToBinaryTransformAlgorithm``); ``CalibratorListType``
  (``ContextCalibratorListType``); ``EEE754_1985`` (``IEEE754_1985``);
  ``MultiRangeAlarm`` (``AlarmMultiRanges``); ``prevEntry``
  (``previousEntry``); ``persistance`` (``persistence``); ``ContainRef`` and
  ``@containRef``, XTCE 1.1's element (``ContainerRef`` and
  ``@containerRef``); ``StreamSegmentRefEntry`` (``StreamSegmentEntry``,
  which its own example uses); ``BinaryEncoding/SizeInContainer``
  (``SizeInBits``); ``commandReleased`` (``commandRelease``, which its own
  example uses); ``PercentageComplete`` (``PercentComplete``);
  ``ContextSignifanceLevel`` (``ContextSignificanceList``); and
  ``ParametersToSuspendAlarms`` and ``ParameterToSuspendAlarmsOnSet``
  (``ParametersToSuspendAlarmsOnSet``).
* 3.4.3.2.6 says "For BinaryType, '0x' and '0o' and '0b' are placed before
  the value"; only ``0b`` is ``BinaryType``'s.
* 4.3.2.2.5.6.2 lists an integer's encodings as unsigned,
  twosComplement, onesComplement, "Binary Coded Decimal (BCD)" and
  packedBCD, leaving out ``signMagnitude``, which every schema defines.
* 4.3.2.4.1 says "XTCE has ten ParameterTypes" and names nine, String twice,
  leaving out the two time types its 4.3.2.4.8 and 4.3.2.4.9 describe.
* 4.3.4.8.2 says "All the items in EntryList are 'RefEntry'-named items",
  but ``StreamSegmentEntry`` is among them.
* p. 4-175 says of the verifiers "Two have slight additions"; in XTCE 1.2
  and 1.3 three do, ``FailedVerifier`` having a ``ReturnParmRef``.
* 4.3.4.5's ``DefaultRateInStream`` example has ``minimumValue="1.5"
  maximumValue="0.5"``, a minimum rate above its maximum.
* 3.3.1 points to Annex B "for proper 'keys' enforced by the XTCE1.1
  standard"; Annex B says its keys "properly enforce XTCE1.2's @name
  uniqueness policy" and were "updated from XTCE 1.1's version, which in
  many cases were broken".
* 5.9 says an array type gives the size of its dimensions "for XTCE1.2"
  and that "This differs from XTCE 1.2, in which the size of each
  dimension is defined at the 'point of use'": the second is XTCE 1.1,
  as `contradictory 58`_ shows.
* 4.3.2.4.2.9.4's example restricts a string of a fixed 40 bits, five
  8-bit characters, to ``restrictionPattern="^REDALERT"``, which only a
  string of at least eight characters matches.

Locations:

* XTCE 1.3, 1.2 and 1.1 specifications: not addressed.
* XTCE 1.3, 1.2 and 1.1 schemas: not addressed, but for the names they
  give and ``signMagnitude``: ``IntegerEncodingType`` (XTCE 1.3, line
  4175, ``signMagnitude`` at line 4178; XTCE 1.2, line 3939, at line
  3942), and ``IntegerDataEncodingType``'s ``encoding`` (XTCE 1.1, line
  2187, at line 2191).
* 660.1-G-2:

  * 4.3.4.8.5.2, Dynamic Container Matching, p. 4-143: "Subsection 5.4.4
    contains full explanation of this concept.";
  * 4.3.7.3, MathAlgorithm Element, p. 4-158: "(For an example, see
    5.4.4.)";
  * 5.4.4, CommandContainerSet Inheritance, p. 5-15; 5.5, Dynamic
    Container Matching, p. 5-15: "Dynamic container matching is briefly
    described in 4.3.4.8.5.2."; 5.11, Defining Pseudo-Parameters, pp.
    5-30 and 5-31, whose example has ``<xtce:MathAlgorithm
    name="FahrenheitToCelsius">``;
  * 4.3.2.3.4, ContextAlarmList, p. 4-53: "Finally if none of them are
    active or in the alarm state, the default alarm should be considered
    next."; p. 4-54: "each ContextAlarm is an if-then, and the final else
    is the DefaultCalibrator.";
  * 4.3.2.2.5.3, ErrorDetectCorrect Element, p. 4-25: under
    "Reference=end", "offset=length of item -1: the first bit in the
    stream of the item;" and "length of item -1: parity location."; and
    "The Checksum..." at the end of the section.
  * 3.5, p. 3-22; Table 4-1, p. 4-18; 4.3.2.2.5.6.5 and 4.3.2.2.5.7.1, p.
    4-33; 4.3.2.3.7.1, p. 4-56; 4.3.4.8.10.2.2, p. 4-147; 4.3.3.8, p. 4-128;
    4.3.5, p. 4-156; 4.3.4.8.7, p. 4-144; Table 4-19, p. 4-153; 4.4.5.3.6.9,
    p. 4-177; p. 4-175; 4.4.5.3.1, p. 4-170, and Table 4-20, p. 4-165;
  * 3.4.3.2.6, p. 3-8; 4.3.2.4.1, p. 4-65; 4.3.4.8.2, p. 4-139; 4.3.4.5, p.
    4-135.
  * 4.3.2.2.5.6.2, encoding Attribute, p. 4-33: "Choose one of the
    following for the encoding attribute:", then a list of "unsigned
    (default)", "twosComplement", "onesComplement", "Binary Coded Decimal
    (BCD)" and "packedBCD".
  * 3.3.1, General, p. 3-2: "(See annex B for proper 'keys' enforced by
    the XTCE1.1 standard.)"; Annex B, Keys, p. B-1: "The following keys
    properly enforce XTCE1.2's @name uniqueness policy. These have been
    updated from XTCE 1.1's version, which in many cases were broken.";
    1.3 k), p. 1-1, calls them "XTCE 1.1 schema keys that have been
    fixed";
  * 5.9, Array Parameters, p. 5-29: "An ArrayParameterType defines the
    number of dimensions in an array, and for XTCE1.2, the size of
    dimension directly. This differs from XTCE 1.2, in which the size of
    each dimension is defined at the 'point of use' in a container.";
  * 4.3.2.4.2.9.4, defaultAlarmLevel Attribute, p. 4-74:
    ``restrictionPattern="^REDALERT"`` and
    ``<xtce:FixedValue>40</xtce:FixedValue>``.

* 660.0-B-2: not addressed.

tcs-xtce's reading: `contradictory 48 in the manual
<tcs-xtce.html#reading-contradictory-48>`__.

Why no option: the slips are editorial but one. Where a ``Parity`` with
``reference="end"`` sits matters only for a ``Parity`` in a data encoding, which
`contradictory 14`_'s refusal covers (``--resolve-open
encoding-parity:reject``); a container's ``Parity`` is held in the field its
``parameterRef`` names.

.. _contradictory 58:

Contradictory 58: Where an array's dimensions are sized
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says "For ArrayInstanceReferences, the size of
the dimension of an array parameter is set in the container. The array
parameter should be used in several containers, with each container
having the correct size for the dimensions", and 5.9 that in XTCE 1.2
"the size of each dimension is defined at the 'point of use'", where it
means XTCE 1.1 (a slip, listed in `contradictory 48`_). In XTCE
1.2 and 1.3 the sizes are in the type, whose ``DimensionList`` is
required, and an entry's ``DimensionList`` is "Only used for subsetting
an array. The array's maximum dimension sizes are set in the type",
with dimensions that "must be less than the ones in the type". The
Element Description describes XTCE 1.1, and its own 2.3.2 says XTCE 1.2
changed this.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayParameterType`` (line 883), its annotation
  (line 885) and required ``DimensionList`` (line 890);
  ``ArrayParameterRefEntryType`` (line 404), its annotations (lines 406
  and 412), its ``DimensionList`` (line 414) and annotation (line 416).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ArrayParameterType`` (lines 846 and 853),
  ``ArrayParameterRefEntryType`` (lines 367, 369, 375, 377 and 379).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``ArrayParameterType`` (line 873)
  has only ``numberOfDimensions``, and ``ArrayParameterRefEntryType``
  (line 537) the ``DimensionList`` (line 544).
* 660.1-G-2: 3.3.3.2, "ParameterInstanceReference Syntax Rules", p. 3-3,
  as quoted; 5.9, "Array Parameters", p. 5-29, as quoted; against 2.3.2,
  "Changes from XTCE 1.1 to XTCE 1.2", p. 2-2: "Now the array dimensions
  and their sizes are specified directly in the ArrayParameterType."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 58 in the manual
<tcs-xtce.html#reading-contradictory-58>`__.

Why no option: the XTCE 1.3 schema requires the type's ``DimensionList``
(line 890) and lets an entry's only take a subset of it (lines 414 and 416), and
the Element Description's own 2.3.2 (p. 2-2) lists the change; its description
is XTCE 1.1's, which matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-239
<xtce-version-differences.html#v1112-239>`__, `1112-240
<xtce-version-differences.html#v1112-240>`__, `1112-241
<xtce-version-differences.html#v1112-241>`__, `1112-395
<xtce-version-differences.html#v1112-395>`__, `1112-399
<xtce-version-differences.html#v1112-399>`__, `1112-401
<xtce-version-differences.html#v1112-401>`__, `1112-487
<xtce-version-differences.html#v1112-487>`__, `1112-613
<xtce-version-differences.html#v1112-613>`__.

.. _contradictory 59:

Contradictory 59: The form of a CRC's polynomial
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says the CRC gives "the polynomial itself (see
4.3.2.2.6.3, which reuses the same schema types)", a
``PolynomialCalibrator``'s list of ``Term`` elements of a
``coefficient`` and an ``exponent``. In XTCE 1.2 and 1.3 a CRC's
``Polynomial`` is ``hexBinary``: "The polynomial coefficients for the
CRC are defined as a truncated hex value". A CRC written with terms is
invalid; the Element Description describes XTCE 1.1, whose CRC
``Polynomial`` was a ``PolynomialType``.

Locations:

* XTCE 1.3 specification: not addressed; 6.2.2, "Polynomial", p. 16, is
  about the calibrator.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921),
  ``Polynomial`` (line 3924), ``hexBinary``.
* XTCE 1.2 specification: as XTCE 1.3, 6.2.2, p. 16.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its annotation (lines 3732
  to 3739), ``Polynomial`` (line 3742).
* XTCE 1.1 specification: A.2, "Schema Text", p. 66: "Legal values for
  coefficient's are 0 or 1."
* XTCE 1.1 schema: no contradiction; ``CRC`` (line 2525), ``Polynomial``
  of ``xtce:PolynomialType`` (line 2531).
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25, as
  quoted.
* 660.0-B-2: as XTCE 1.2, p. 26, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 59 in the manual
<tcs-xtce.html#reading-contradictory-59>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema's CRC ``Polynomial`` is ``hexBinary`` (line 3924); the
Element Description describes XTCE 1.1's form, which matters only for XTCE 1.1
documents.

Differences between XTCE versions that bear on it: `1112-094
<xtce-version-differences.html#v1112-094>`__, `1112-099
<xtce-version-differences.html#v1112-099>`__, `1112-103
<xtce-version-differences.html#v1112-103>`__, `1213-029
<xtce-version-differences.html#v1213-029>`__, `1213-033
<xtce-version-differences.html#v1213-033>`__.

.. _contradictory 60:

Contradictory 60: A message's container and its ``BaseContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a message's ``ContainerRef`` "should point to ROOT
container that will describe an entire packet/minor frame". The Element
Description lets it name any container: "It does not matter if the
container is abstract or has a BaseContainer; those items should be
ignored for Message." A message that names a derived container has its
base's entries under the schema's reading, as every derived container
does, and not under the Element Description's.

Locations:

* XTCE 1.3 specification: 6.1.2.4, "MessageSet", p. 10: "Messages are
  an alternative method of uniquely identifying containers within a
  Service".
* XTCE 1.3 schema: ``MessageType`` (line 766), its ``ContainerRef``
  (line 771) and annotation (line 773).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.4, p. 10.
* XTCE 1.2 schema: the same, ``MessageType`` (line 729), ``ContainerRef``
  (lines 734 and 736).
* XTCE 1.1 specification: 7.1.2.4, "MessageSet", p. 11, the same.
* XTCE 1.1 schema: ``Message`` (line 236), ``ContainRef`` (lines 242 and
  244), the same annotation.
* 660.1-G-2: 4.3.5, "MessageSet", p. 4-155, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 20, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 60 in the manual
<tcs-xtce.html#reading-contradictory-60>`__.

.. _contradictory 61:

Contradictory 61: The inheritance example's abstract packet
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says an abstract container is "not instantiated" and that "an
instance of it cannot itself be created", and the Element Description's
own rule is "Abstract containers do not create concrete instances"; yet
its inheritance example marks ``MyPacket1`` ``abstract="true"`` and says
the construction "constructs a packet with the three entries: ID,
Length, and Volt", and its Figure 4-91 draws ``MyPacket1`` as a plain
container. Read by the schema, the example makes no packet.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType`` (line 641), its annotation
  (line 643); ``abstract`` (lines 659 and 661).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 604 and 606, and 622 and 624.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``SequenceContainerType``'s annotation (line 323),
  ``abstract`` (line 351).
* 660.1-G-2: 4.3.4.9.5.2, "Inheritance Rules", p. 4-152, rule e);
  4.3.4.9.5.3, "Inheritance Example", pp. 4-153 and 4-154, and Figure
  4-91.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 61 in the manual
<tcs-xtce.html#reading-contradictory-61>`__.

.. _contradictory 79:

Contradictory 79: A condition on a value that comes later
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IncludeCondition`` or a criterion may name a value that comes after it
in the packet. The Element Description says an ``IncludeCondition``
"cannot refer 'forward'" past its entry, yet its own example there
compares a value that comes later; its ``RestrictionCriteria`` refer
"first ... to the entries in that container", which come after its base's,
and its example compares one. Nothing says how a decoder knows such a
value before reading it, or whether it uses an earlier value instead.
Instance 0 is "the current value" or "the first value in a container" in
the schema, and "the last decommutated value" in the Element Description.
A ``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` naming a
value that comes later is not a condition but an input with no value yet
when the calibrator runs: see `undefined 85`_.

A command argument's entry has an ``IncludeCondition`` too, of
``ArgumentMatchCriteriaType``, which may compare an argument whose entry
comes after it in the ``CommandContainer``: a ``Payload`` sent only when a
later ``Mode`` is 2, say. The schema doesn't forbid it, and the Element
Description's rule against referring forward speaks of parameter
instances, with a telemetry container as its example, and says nothing
of arguments. A program building the command gives every argument's value
before encoding starts, so it could test the condition against the value
given; a ground system decoding a received command, to show or check what
was sent, hasn't read the later argument where the condition is, and
nothing says how it would.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (lines 1033 and 1035): "a 0
  value for count means use the current value of the parameter or the first
  value in a container"; ``SequenceEntryType``'s ``IncludeCondition`` (line
  687); ``ArgumentSequenceEntryType``'s ``IncludeCondition`` (line 724), of
  ``ArgumentMatchCriteriaType`` (line 1639), whose comparisons may name an
  argument through ``ArgumentInstanceRefType`` (line 1547).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterInstanceRefType`` (lines 996 and
  998) and ``IncludeCondition`` (line 650).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 33, the same
  annotation of ``ParameterInstanceRefType``.
* XTCE 1.1 schema: the same, ``ParameterInstanceRefType`` (lines 674 and
  676) and ``IncludeCondition`` (line 390).
* 660.1-G-2: 3.4.4, "ParameterInstanceReferences", p. 3-18: "An instance
  of zero means the last decommutated value of the named Parameter";
  4.3.4.9.3, "RestrictionCriteria Element", p. 4-151: an example whose
  criteria compare ``ID``, an entry of the derived container itself; 5.3.5,
  "In Combination", p. 5-8: "IncludeCondition should be processed first".
  5.8.3, "In RestrictionCriteria", p. 5-29: "ParameterInstanceRefs that
  are unqualified in a container's RestrictionCriteria and have an instance
  of zero first refer to the entries in that container"; and 5.8.4, "In
  IncludeCondition", p. 5-29: "The instance cannot refer 'forward' in the
  container past the point in the EntryList in which the IncludeCondition
  has been defined", though its own example compares ``P2``, which comes
  later.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 79 in the manual
<tcs-xtce.html#reading-contradictory-79>`__.

Commands
--------

.. _contradictory 23:

Contradictory 23: Referring to a meta-command's ``CommandContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema calls a meta-command's ``CommandContainer`` private: other
containers can't see it and it "cannot be used in an entry list", except
through ``BaseMetaCommand``. The Element Description calls a
``ContainerRefEntry`` to one only "probably bad form", not invalid, and
says it is legal to extend one through a ``NameReference``. So it is open
whether another container may include or extend a meta-command's
container. A telemetry container that does would hold argument entries,
and telemetry has no arguments for them to be the values of; a
meta-command's container that extends another meta-command's without a
``BaseMetaCommand`` is `undefined 73`_.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15, says only "Each MetaCommand may have one CommandContainer".
* XTCE 1.3 schema: ``MetaCommandType`` (line 2037), its annotation
  (line 2039): "A MetaCommand's CommandContainer is private except as
  referred to in BaseMetaCommand (they are not visible to other
  containers and cannot be used in an entry list)".
* XTCE 1.2 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15, as in 1.3.
* XTCE 1.2 schema: the same annotation, ``MetaCommandType`` (lines 1973
  and 1975).
* XTCE 1.1 specification: not addressed; 7.1.3.2.3, "CommandContainer",
  p. 16, as in 1.3.
* XTCE 1.1 schema: not addressed; ``MetaCommandType`` (line 946) and its
  ``CommandContainer`` (line 1006) say only "Tells how to package this
  command" (line 1008).
* 660.1-G-2: 4.4.5.2.4.3, "ContainerRefEntry Element", p. 4-166: "It is
  probably bad form to refer to another MetaCommand/CommandContainer here";
  4.4.6.2, "CommandContainerSet Inheritance Rules", p. 4-181: "It is legal
  to use NameReference to extend either a TelemetryMetaData/ContainerSet
  container or a MetaCommand/CommandContainer Container"; 4.4.1, "General",
  p. 4-159: "MetaCommands have their own local CommandContainer". Also
  4.4.5.2.4.1, p. 4-165: a meta-command's container "is a ContainerRefEntry
  in the EntryList".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 23 in the manual
<tcs-xtce.html#reading-contradictory-23>`__.

Differences between XTCE versions that bear on it: `1112-453
<xtce-version-differences.html#v1112-453>`__.

.. _contradictory 24:

Contradictory 24: Whether ``ArgumentAssignmentList`` is required
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The annotation of ``BaseMetaCommandType`` calls its
``ArgumentAssignmentList`` required, but the schema gives the element
``minOccurs="0"``. It is open whether a ``BaseMetaCommand`` with no
argument assignments is valid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseMetaCommandType`` (line 1755), its annotation
  (line 1757): "It's required ArgumentAssignmentList narrows or this
  command from the parent"; its ``ArgumentAssignmentList`` (line 1760)
  has ``minOccurs="0"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BaseMetaCommandType`` (lines 1696 and
  1698), ``ArgumentAssignmentList`` (line 1701).
* XTCE 1.1 specification: not addressed; 7.1.3.2.1, "BaseMetaCommand",
  p. 15: arguments of the base "may be further specified in this
  MetaCommand".
* XTCE 1.1 schema: no contradiction; ``MetaCommandType``'s
  ``BaseMetaCommand`` (line 953) says "Arguments of the base MetaCommand
  are further specified" (line 955), and its ``ArgumentAssignmentList``
  (line 959) has ``minOccurs="0"``.
* 660.1-G-2: not addressed; 4.4.5.2.3.3, "ArgumentAssignmentList
  Element", p. 4-163, describes the list without saying whether it is
  required.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 24 in the manual
<tcs-xtce.html#reading-contradictory-24>`__.

Differences between XTCE versions that bear on it: `1112-461
<xtce-version-differences.html#v1112-461>`__, `1213-089
<xtce-version-differences.html#v1213-089>`__.

.. _contradictory 25:

Contradictory 25: Inheriting a ``CommandContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a ``CommandContainer``'s ``BaseContainer`` references the
base meta-command's container when one meta-command extends another. The
Element Description says a meta-command inherits its base's
``CommandContainer`` only if that ``BaseContainer`` is set, and otherwise
not at all; yet its own ``PowerON`` example, a meta-command with a
``BaseMetaCommand`` and no ``CommandContainer``, is plainly meant to be the
narrowed ``Power`` command. It is open whether a meta-command without a
``CommandContainer`` has its base's, and whether a ``CommandContainer``
without a ``BaseContainer`` extends the base's.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.1, "BaseMetaCommand",
  p. 14, says only that arguments are inherited, and 6.1.3.2.3,
  "CommandContainer", p. 15: "CommandContainers may also be constructed
  using inheritance".
* XTCE 1.3 schema: ``CommandContainerType`` (line 1869), its
  ``BaseContainer`` (line 1881), annotation (line 1883): "When a
  MetaCommand inherits/extends another MetaCommand, this references the
  CommandContainer from the BaseMetaCommand."
* XTCE 1.2 specification: not addressed; 6.1.3.2.1 and 6.1.3.2.3, pp. 14
  and 15, as in 1.3.
* XTCE 1.2 schema: the same annotation, ``CommandContainerType``'s
  ``BaseContainer`` (lines 1810, 1822 and 1824).
* XTCE 1.1 specification: not addressed; 7.1.3.2.1 and 7.1.3.2.3, pp. 15
  and 16, as in 1.3.
* XTCE 1.1 schema: not addressed; ``CommandContainerType``'s
  ``BaseContainer`` (lines 1275 and 1283) has no annotation.
* 660.1-G-2: 4.4.5.2.3.4, "MetaCommand Inheritance", p. 4-164: "Its
  CommandContainer is only inherited if the BaseContainer is explicitly set
  between the child and parent"; Table 4-20, "MetaCommand Inheritance
  Rules", p. 4-164, row ``CommandContainer``: "Otherwise, it is not
  inherited"; 5.6.2, "MetaCommand/CommandContainer Inheritance", p. 5-20:
  the ``BaseContainer`` "must be supplied in order for the child command to
  inherit the EntryList of the parent"; against these, the ``PowerON``
  example of 4.4.5.2.3.3, "ArgumentAssignmentList Element", p. 4-163, which
  has no ``CommandContainer``. Also 4.4.5.2.4.1, p. 4-165: "it is required
  by the XTCE syntax to specify MetaCommand/CommandContainer/BaseContainer",
  which the schema gives ``minOccurs="0"`` (XTCE 1.3 line 1881, XTCE 1.2
  line 1822); 4.4.5.2.4.6, p. 4-167: "It should not be included otherwise".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 25 in the manual
<tcs-xtce.html#reading-contradictory-25>`__.

.. _contradictory 62:

Contradictory 62: ``SystemName`` on an argument
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says of ``SystemName`` "Parameters, Arguments,
and MetaCommands all have this element". No schema gives an argument
one: only ``ParameterProperties`` and ``MetaCommand`` have it, so an
argument with a ``SystemName`` is invalid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SystemName`` only in ``ParameterPropertiesType``
  (line 1049) and ``MetaCommandType`` (line 2049); ``ArgumentType``
  (line 1678) has none.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 1012 and 1985; ``ArgumentType`` (line
  1619).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 599 and 975; ``Argument`` (line 986).
* 660.1-G-2: 4.3.3.9, "SystemName Element", p. 4-128.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 62 in the manual
<tcs-xtce.html#reading-contradictory-62>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
which gives ``SystemName`` only to ``ParameterProperties`` and ``MetaCommand``
(XTCE 1.3 schema, lines 1049 and 2049), so an argument with one is invalid, with
nothing to read.

Differences between XTCE versions that bear on it: `1112-534
<xtce-version-differences.html#v1112-534>`__.

.. _contradictory 63:

Contradictory 63: The significance levels, and what they mean
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text, and the Element Description, give a
meta-command's ``consequenceLevel`` as "none, watch, warning, distress,
critical and severe", and the Element Description's example uses
``consequenceLevel="watch"``; the XTCE 1.2 and 1.3 schemas allow only
``normal``, ``vital``, ``critical``, ``forbidden``, ``user1`` and
``user2``, default ``normal``, and refuse the example (so XTCE 1.2 and
1.3 also contradict their own text). The schemas' ``critical`` is a
command that "if executed at the wrong time or in the wrong
configuration, could cause irreversible loss or damage"; the Element
Description offers "One interpretation is that the mission must be in a
'critical' state in order for this command to be sent", a condition on
the mission rather than a property of the command.

Locations:

* XTCE 1.3 specification: 6.1.3.2.5, "DefaultSignificance and
  ContextSignificanceList", p. 15: "Significance levels are: none, watch,
  warning, distress, critical and severe."
* XTCE 1.3 schema: ``SignificanceType`` (lines 2116 and 2118),
  ``consequenceLevel`` (line 2126), ``default="normal"``;
  ``ConsequenceLevelType`` (line 5977), its values (lines 5982 to 6007),
  ``critical`` (lines 5992 and 5994).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.5, p. 15.
* XTCE 1.2 schema: the same, ``SignificanceType`` (lines 2052 and 2054),
  ``consequenceLevel`` (line 2062), ``ConsequenceLevelType`` (line 5559,
  values at lines 5564 to 5589).
* XTCE 1.1 specification: "DefaultSignificance and
  ContextSignificanceList", p. 16, the same list.
* XTCE 1.1 schema: no contradiction on the values; ``SignificanceType``
  (line 1398), ``consequenceLevel`` (lines 1408 and 1410), none to
  severe: "No specific meanings have been assigned to these different
  levels".
* 660.1-G-2: 4.4.5.3.3.4, "consequenceLevel Attribute", p. 4-172, as
  quoted; 9.3.2.6, "Significance", p. 9-7, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 63 in the manual
<tcs-xtce.html#reading-contradictory-63>`__.

Why no option: tcs-xtce reports a ``consequenceLevel`` as written and never acts
on it, so none of its output depends on the reading; a program that acts on it
meets the point itself.

Differences between XTCE versions that bear on it: `1112-512
<xtce-version-differences.html#v1112-512>`__, `1112-513
<xtce-version-differences.html#v1112-513>`__, `1112-514
<xtce-version-differences.html#v1112-514>`__, `1112-515
<xtce-version-differences.html#v1112-515>`__, `1213-149
<xtce-version-differences.html#v1213-149>`__, `1213-150
<xtce-version-differences.html#v1213-150>`__.

.. _contradictory 64:

Contradictory 64: Which way a transmission constraint works
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification and the schema say a transmission constraint "may
block the transmission of the command if the constraint condition is
true". The Element Description says it "checks that a command may be
sent", and its example, a ``Comparison`` of ``MissionPhase`` with
``OperatingOrbit``, comes with "the command cannot be sent until
operating orbit is achieved": a true condition allows sending. Under the
specification the example blocks the command once operating orbit is
reached.

Locations:

* XTCE 1.3 specification: 6.1.3.2.4, "TransmissionConstraintList",
  p. 15, as quoted.
* XTCE 1.3 schema: ``TransmissionConstraintType`` (line 2365), its
  annotation (line 2367), the same words.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.4, p. 15.
* XTCE 1.2 schema: the same, lines 2298 and 2300.
* XTCE 1.1 specification: 7.1.3.2.4, p. 16, the same.
* XTCE 1.1 schema: ``TransmissionConstraint`` (line 1017), its
  annotation (line 1019).
* 660.1-G-2: 4.4.5.3.2, "TransmissionConstraintList Element", p. 4-171,
  as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `contradictory 64 in the manual
<tcs-xtce.html#reading-contradictory-64>`__.

Planned, and not yet implemented, is ``--resolve-open
constraint-sense``, with the resolutions ``reject`` (a meta-command
that has a ``TransmissionConstraint`` is refused), ``block-when-true``
(the command is held while the condition is true, as the specification
and the schema say) and ``send-when-true`` (it is held until the
condition is true, as the Element Description says, and as Yamcs does).
tcs-xtce never acts on a constraint; the name would let it report which
reading an application should apply. See `Not implemented in the manual
<tcs-xtce.html#not-implemented>`__.

Differences between XTCE versions that bear on it: `1112-535
<xtce-version-differences.html#v1112-535>`__.

.. _contradictory 65:

Contradictory 65: A transmission constraint's ``timeOut``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says of a transmission constraint's ``timeOut`` "Pause during
timeOut, fail when the timeout passes": wait for the constraint to
clear, then fail the command. The Element Description says it "specifies
the relative time the constraint is valid", after which the constraint
lapses. When the time runs out one fails the command and the other lets
it be sent.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``timeOut`` (line 2378), its annotation (line 2380).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2304 and 2306.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1024 and 1026.
* 660.1-G-2: 4.4.5.3.2, "TransmissionConstraintList Element", p. 4-171,
  as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 65 in the manual
<tcs-xtce.html#reading-contradictory-65>`__.

Why no option: tcs-xtce reports a transmission constraint's ``timeOut`` as
written and never acts on it, so none of its output depends on the reading; a
program that acts on it meets the point itself.

.. _contradictory 66:

Contradictory 66: Inheriting constraints, verifiers and parameters to set
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Table 4-20 says a derived meta-command's
``TransmissionConstraintList``, ``ParameterToSetList`` and
``VerifierSet`` are "prefixed to parent's content", that "Same verifiers
are overridden by the child" and that only "CommandCompletes are
accrued". The schema says the child's constraints and parameters to set
are "Appended" (and that constraints "are checked in order", so the
order matters), and, in XTCE 1.2 and 1.3, that "the "complete" and
"execution" verifier sets are appended". The specification's text adds
only "complete" verifiers and lets the others override, agreeing with
the Element Description on execution verifiers but not on order.

Locations:

* XTCE 1.3 specification: 6.1.3.2.8, "Verifiers", p. 15: "'Complete'
  verifiers are added to the Base MetaCommand 'Complete' verifier list.
  All others will override"; 6.1.3.2.9, "ParameterToSetList", p. 15:
  "appended to the Base Command list".
* XTCE 1.3 schema: ``TransmissionConstraintListType`` (lines 2392 and
  2394): "Appended to the TramsmissionConstraint List of the base
  command. Constraints are checked in order."; ``ParameterToSetListType``
  (lines 2280 and 2282); ``VerifierSetType`` (lines 2420 and 2422).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.8 and 6.1.3.2.9, p. 15.
* XTCE 1.2 schema: the same, lines 2318 and 2320, 2216 and 2218, and
  2342 and 2344.
* XTCE 1.1 specification: 7.1.3.2.7, p. 16, and 7.1.3.2.8, p. 17, the
  same.
* XTCE 1.1 schema: lines 1011 and 1013, 1179 and 1181, and 1087 and 1089
  ("complete" verifiers only); its ``ExecutionVerifier`` (line 1143) is
  single, so there only the order conflicts.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  pp. 4-164 and 4-165.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `contradictory 66 in the manual
<tcs-xtce.html#reading-contradictory-66>`__.

Differences between XTCE versions that bear on it: `1112-539
<xtce-version-differences.html#v1112-539>`__.

.. _contradictory 67:

Contradictory 67: ``verificationProgressPercentage`` at other stages
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a verifier's ``verificationProgressPercentage`` "Only
applies when the verificationToWaitFor attribute is 'queued' or
'executing'". The Element Description sets no such limit ("prevents the
next command from being sent until this percentage of verification has
completed"), and its example pairs it with
``verificationToWaitFor="complete"``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``verificationProgressPercentage`` (line 2242), its
  annotation (line 2244).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2178 and 2180.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1075 and 1077.
* 660.1-G-2: 4.4.5.3.5.4, p. 4-174, as quoted, with
  ``verificationToWaitFor="complete" verificationProgressPercentage=
  "100.0"``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 67 in the manual
<tcs-xtce.html#reading-contradictory-67>`__.

Differences between XTCE versions that bear on it: `1112-519
<xtce-version-differences.html#v1112-519>`__.

.. _contradictory 68:

Contradictory 68: What a verifier's ``ContainerRef`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a verifier with a ``ContainerRef`` is verified by the
container's arrival: "Verification is a new instance of the referenced
container ... would be verified upon receipt of the packet". The Element
Description's Complete verifier example says "The verifier is 'kicked
off' by the receipt of the telemetry packet HealthSafety1" and "starts
its check for 10 minutes": receiving the packet starts a check rather
than passing it.

Locations:

* XTCE 1.3 specification: 6.1.3.2.8, "Verifiers", p. 15, says only that
  a verifier "provides positive indication on the processing state of a
  telecommand".
* XTCE 1.3 schema: ``CommandVerifierType`` (line 1890), its
  ``ContainerRef`` (line 1903) and annotation (line 1905).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.8, p. 15.
* XTCE 1.2 schema: the same, lines 1831, 1844 and 1846.
* XTCE 1.1 specification: 7.1.3.2.7, "Verifiers", p. 16, the same.
* XTCE 1.1 schema: ``CommandVerifierType`` (line 1308), its
  ``ContainerRef`` (line 1326) and annotation (line 1328).
* 660.1-G-2: 9.3.2.7, "Verifier--Command Complete Test", pp. 9-7 and
  9-8, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `contradictory 68 in the manual
<tcs-xtce.html#reading-contradictory-68>`__.

Why no option: tcs-xtce reports a verifier's ``ContainerRef`` as written and
never acts on it, so none of its output depends on the reading; a program that
acts on it meets the point itself.

Differences between XTCE versions that bear on it: `1112-552
<xtce-version-differences.html#v1112-552>`__.


.. _contradictory 74:

Contradictory 74: Whether a base meta-command's significance adds to its own
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text says "MetaCommands will also inherit any
Significance defined in the Base MetaCommand", which may mean that a
base's significance holds in addition to a derived meta-command's own.
The Element Description's Table 4-20 says instead that a derived
meta-command's ``DefaultSignificance`` "will override parent's content if
present; otherwise, child gets parent's content", and that its
``ContextSignificanceList`` is "prefixed to parent's content". The schema
says of ``DefaultSignificance`` only that "The level is inherited from
the Base MetaCommand".

Locations:

* XTCE 1.3 specification: 6.1.3.2.5, "DefaultSignificance and
  ContextSignificanceList", p. 15, as quoted.
* XTCE 1.3 schema: ``MetaCommandType``'s ``DefaultSignificance`` (lines
  2069 and 2071), as quoted, and ``ContextSignificanceList`` (lines 2074
  and 2076).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.5, p. 15.
* XTCE 1.2 schema: the same, lines 2005 and 2007, and 2010 and 2012.
* XTCE 1.1 specification: "DefaultSignificance and
  ContextSignificanceList", p. 16, the same.
* XTCE 1.1 schema: the same, lines 1042 and 1044, and 1047 and 1049.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-164, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `contradictory 74 in the manual
<tcs-xtce.html#reading-contradictory-74>`__.

.. _contradictory 75:

Contradictory 75: Where a base meta-command's parameters to set go
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification and the schemas say a derived meta-command's
parameters to set are "appended to the Base Command list", after the
base's, and say nothing of two for the same parameter. The Element
Description says they are "prefixed to" the base's, and that the derived
command's for the same parameter "overrides the parent's". The two give
a different order, and a different list where both set one parameter.

Locations:

* XTCE 1.3 specification: 6.1.3.2.9, "ParameterToSetList", p. 15: "New
  Parameters to Set are appended to the Base Command list."
* XTCE 1.3 schema: ``ParameterToSetListType`` (lines 2280 and 2282):
  "Appended to the Base Command list".
* XTCE 1.2 specification: the same, 6.1.3.2.9, p. 15.
* XTCE 1.2 schema: the same, lines 2216 and 2218.
* XTCE 1.1 specification: the same, 7.1.3.2.8, p. 17.
* XTCE 1.1 schema: the same, lines 1179 and 1181.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-165: ``ParameterToSetList``, "Child's content prefixed to parent's
  content if present. If the @parameterRef is the same, the child's
  overrides the parent's."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 75 in the manual
<tcs-xtce.html#reading-contradictory-75>`__.

.. _contradictory 76:

Contradictory 76: How a block's step gives argument values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schemas give a ``MetaCommandStep`` its values in an
``ArgumentAssignmentList`` of ``ArgumentAssignment`` elements, each with
``argumentName`` and ``argumentValue``. The Element Description's
example gives them in an ``ArgumentList`` of ``Argument`` elements, each
with ``name`` and ``value``, which no schema allows.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MetaCommandStepType`` (line 2028), whose only
  element is ``ArgumentAssignmentList``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, line 1964.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``MetaCommandStep`` (line 167), the same.
* 660.1-G-2: 4.4.5.4.3, "BlockMetaCommand Element", pp. 4-180 and 4-181:
  ``<xtce:ArgumentList><xtce:Argument value="ON" name="ValveState"/>``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 76 in the manual
<tcs-xtce.html#reading-contradictory-76>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
which has only the ``ArgumentAssignmentList`` (XTCE 1.3 schema,
``MetaCommandStepType``, line 2033), so the example's form is invalid, with
nothing to read; tcs-xtce's refusal already says what to write.

Differences between XTCE versions that bear on it: `1112-447
<xtce-version-differences.html#v1112-447>`__, `1112-448
<xtce-version-differences.html#v1112-448>`__, `1112-449
<xtce-version-differences.html#v1112-449>`__, `1112-450
<xtce-version-differences.html#v1112-450>`__, `1112-451
<xtce-version-differences.html#v1112-451>`__, `1112-452
<xtce-version-differences.html#v1112-452>`__.

.. _contradictory 80:

Contradictory 80: A ``CommandContainer`` extending another than its ``BaseMetaCommand``'s
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A meta-command with a ``BaseMetaCommand`` may have a ``CommandContainer``
whose ``BaseContainer`` names a container other than its
``BaseMetaCommand``'s ``CommandContainer``: another meta-command's, or one
of a ``CommandContainerSet`` or of telemetry. The documents say two
things of it:

* It may: the ``BaseContainer``'s type takes any container's name, and
  the Green Book says a ``CommandContainer`` can extend any of them.
* It may not: the ``BaseContainer``'s annotation, and the Green Book in
  the same paragraph, say that the ``BaseContainer`` of a meta-command
  that extends another names that meta-command's ``CommandContainer``,
  and the Green Book's inheritance rules inherit the
  ``BaseMetaCommand``'s container only through such a ``BaseContainer``.

Where it may, nothing says whether the ``BaseMetaCommand``'s container is
then included too, and where, or only the container named.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.1, "BaseMetaCommand",
  p. 14: "Arguments of the BaseMetaCommand are inherited by this
  MetaCommand", nothing on its container; 6.1.3.2.3, "CommandContainer",
  p. 15: "CommandContainers may also be constructed using inheritance".
* XTCE 1.3 schema: it may: ``CommandContainerType`` (line 1869), its
  ``BaseContainer`` of ``BaseContainerType`` (line 442), whose
  ``containerRef`` takes any container's name. It may not: that
  ``BaseContainer``'s annotation (line 1883): "When a MetaCommand
  inherits/extends another MetaCommand, this references the
  CommandContainer from the BaseMetaCommand".
* XTCE 1.2 specification: not addressed, as in 1.3.
* XTCE 1.2 schema: the same, ``CommandContainerType`` (line 1810), its
  ``BaseContainer`` of ``BaseContainerType`` (line 405), and the
  annotation (line 1824).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``CommandContainerType`` (line 1275),
  its ``BaseContainer`` (line 1283), unannotated but for its
  ``RestrictionCriteria``.
* 660.1-G-2: it may: 4.4.5.2.4.1, "General", p. 4-165: "A
  MetaCommand/CommandContainer can extend another
  MetaCommand/CommandContainer, CommandContainerSet, or ContainerSet
  container." It may not: the same paragraph: "When a MetaCommand
  extends another MetaCommand, it is required by the XTCE syntax to
  specify MetaCommand/CommandContainer/BaseContainer to the other
  MetaCommand/CommandContainer"; 4.4.5.2.3.4, "MetaCommand Inheritance",
  p. 4-164, rule c): "Its CommandContainer is only inherited if the
  BaseContainer is explicitly set between the child and parent", and
  its Table 4-20, "MetaCommand Inheritance Rules", for
  ``CommandContainer``: "inherited like other containers if
  CommandContainer/BaseContainer set. Otherwise, it is not inherited".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 80 in the manual
<tcs-xtce.html#reading-contradictory-80>`__.

Differences between XTCE versions that bear on it: `1112-472
<xtce-version-differences.html#v1112-472>`__.

Alarms, algorithms and names
----------------------------

.. _contradictory 26:

Contradictory 26: The default of ``minConformance``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3 the schema gives ``minConformance`` ``default="1"``, while its
annotation says that when the attribute is not given it is equal to
``minViolations``. The two differ whenever ``minViolations`` is more than
1. XTCE 1.2 has no ``default``, so there the annotation alone applies.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType``'s ``minConformance`` (line 5822) has
  ``default="1"``; its annotation (line 5824): "If this attribute is not
  specified, it is treated as being equal to minViolations (symmetric)."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no contradiction; ``AlarmType``'s ``minConformance``
  (line 5444) has the same annotation (line 5446) and no ``default``.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no ``minConformance``, only
  ``minViolations`` (line 3026).
* 660.1-G-2: not addressed; 4.3.2.3.3.2, "minConformance", p. 4-49: "the
  number of successive non-violations that remove the alarm state",
  without a default.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (no default).

tcs-xtce's reading: `contradictory 26 in the manual
<tcs-xtce.html#reading-contradictory-26>`__.

Differences between XTCE versions that bear on it: `1112-620
<xtce-version-differences.html#v1112-620>`__, `1213-143
<xtce-version-differences.html#v1213-143>`__.

.. _contradictory 27:

Contradictory 27: Change alarms: absolute or signed
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says the absolute value of each range and of each sampled
change is taken to evaluate a change alarm. The Element Description's
examples have signed ranges, a negative bound for a fall and a positive
one for a rise. Read one way, a change of -12 against a range of 10 is
in alarm; read the other, the ranges are compared with the signed change.
The schema's annotation sets the ranges with ``maxInclusive`` alone, and
doesn't say what the absolute value of a range with a negative bound is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its annotation
  (line 5920): "To set the ranges use maxInclusive" and "it is further
  assumed the absolute value of each range and sampled value it taken to
  evaluate the alarm".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ChangeAlarmRangesType`` (lines
  5524 and 5526).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; the ``ChangeAlarmRanges`` annotation
  (lines 3113 and 3115) has no such sentence.
* 660.1-G-2: 4.3.2.3.7.4, "ChangeAlarmRanges--Delta", p. 4-61: "severe
  range: x <= -10 and x >= 10"; 4.3.2.3.7.5, "ChangeAlarmRanges--Rate of
  Change", p. 4-62: "severe range: x <= -10% and x >= 10%". Its
  4.3.2.3.7.3.3, "changeBasis Attribute", p. 4-61, says of
  ``absoluteChange`` "the absolute value change between samples is
  calculated", which can be read either way.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 27 in the manual
<tcs-xtce.html#reading-contradictory-27>`__.

Differences between XTCE versions that bear on it: `1112-681
<xtce-version-differences.html#v1112-681>`__.

.. _contradictory 28:

Contradictory 28: Instance 0
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says an ``instance`` of 0 means the current value of the
parameter or the first value in a container; the Element Description says
it means the last value decoded. They differ for a parameter that is
twice in one container.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (line 1033), its
  annotation (line 1035): "a 0 value for count means use the current
  value of the parameter or the first value in a container"; ``instance``
  (line 1039), ``default="0"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 996 and 998), ``instance`` (line 1002).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 674 and 676), ``instance`` (line 680).
* 660.1-G-2: 3.4.4, "ParameterInstanceReferences", p. 3-18: "An instance
  of zero means the last decommutated value of the named Parameter (Last
  Recorded Value)"; also 4.3.2.3.6, "AlarmConditions", p. 4-56: "parameter
  instance zero (last recorded value)"; and 5.8.3, "In RestrictionCriteria",
  p. 5-29: unqualified references "that ... have an instance of zero first
  refer to the entries in that container". Also 3.4.3.2.3, "instance
  Attribute", p. 3-7: "The instance defaults to zero or the last value";
  4.3.4.9.5.3, p. 4-154: "The default instance is 'zero' (the most recent
  instance)".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 28 in the manual
<tcs-xtce.html#reading-contradictory-28>`__.

.. _contradictory 29:

Contradictory 29: Where an unqualified name is looked for
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The XTCE 1.2 and 1.3 schemas say an unqualified name refers to an item in
the ``SpaceSystem`` the reference is used in. The Element Description, and
the XTCE 1.1 schema, say it is looked for there first and then in each
``SpaceSystem`` above. Whether a relative path is looked for from each
``SpaceSystem`` above too is `undefined 91`_.

Locations:

* XTCE 1.3 specification: not addressed; 6.1, "The Root Object - The
  SpaceSystem", p. 5, says only that "The '/' is used as the SpaceSystem
  separator".
* XTCE 1.3 schema: ``NameReferenceWithPathType`` (line 5358) and
  ``ExpandedNameReferenceWithPathType`` (line 5366), their annotations
  (lines 5360 and 5368): "The unqualified form refers to an item in the
  SpaceSystem the reference is used in" (said twice in each).
* XTCE 1.2 specification: not addressed; 6.1, p. 5, as in 1.3.
* XTCE 1.2 schema: the same, ``NameReferenceType`` (lines 5011 and 5013).
* XTCE 1.1 specification: not addressed; 7.1, "The Root Object - The
  SpaceSystem", p. 5, as in 1.3.
* XTCE 1.1 schema: ``NameReferenceType`` (line 2759), its annotation (line
  2761), as the Element Description has it: "The use of an unqualified
  name will search for an item in the current SpaceSystem first, then if
  none is found, in progressively higher SpaceSystems."
* 660.1-G-2: 3.3.1, "General", p. 3-2: "Unqualified NameReferences refer
  first to an item in the local SpaceSystem. If the name does not exist,
  then all SpaceSystems in the SpaceSystem tree above it will be
  searched".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 29 in the manual
<tcs-xtce.html#reading-contradictory-29>`__.

.. _contradictory 30:

Contradictory 30: The math operators
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Several annotations of ``MathOperatorsType`` disagree with their own stack
notation: ``!`` (logical not) and ``~`` (bitwise not) are written with two
operands, and ``~``'s result "can only be 0 or 1"; ``over`` says it
duplicates the top item, where its notation copies the second; ``div``
(Euclidean division) is written with one operand; and ``%`` gives "the
modulo", while asking implementations to "verify modulo versus remainder
behavior", leaving the sign of the result open.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MathOperatorsType`` (line 4973): ``%`` (line 4999),
  "modulo (x1 x2 -- x3) Divide x1 by x2, giving the modulo x3" (line
  5001), and its ``appinfo`` (line 5002), "Implementations should verify
  modulo versus remainder behavior"; ``over`` (line 5128), "Duplicate top
  item on the stack (x1 x2 -- x1 x2 x1)" (line 5130); ``!`` (line 5169),
  "logical not (x1 x2 -- x1 ! x2)" (line 5171); ``div`` (line 5180),
  "Euclidean division quotient (x1 -- div(x1))" (line 5182); ``~`` (line
  5242), "Bitwise not operation (x1 x2 -- x1 ~ x2) The result of this can
  only be 0 or 1" (line 5244).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``MathOperatorsType`` (line
  4677): ``%`` (lines 4703, 4705 and 4706), ``over`` (lines 4832 and
  4834), ``!`` (lines 4873 and 4875), ``div`` (lines 4884 and 4886),
  ``~`` (lines 4946 and 4948).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``MathOperatorsType`` (line 2650) has
  no ``!``, ``~``, ``over`` or ``div``, and its ``%`` (line 2659) has no
  annotation; the ``Operator`` element of ``MathOperationType`` (lines
  2734 and 2736) lists ``%`` among the "Binary operators", without saying
  modulo or remainder.
* 660.1-G-2: not addressed; 4.3.7.3, "MathAlgorithm Element", p. 4-158:
  "The various available operands and operations are documented in the
  annotation of the element."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 30 in the manual
<tcs-xtce.html#reading-contradictory-30>`__.

Differences between XTCE versions that bear on it: `1112-069
<xtce-version-differences.html#v1112-069>`__.

.. _contradictory 31:

Contradictory 31: What a math algorithm is
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text describes a math algorithm as one operation on
two operands; the schema gives a ``MathAlgorithm`` a whole postfix
expression, with any number of operands and operators.

Locations:

* XTCE 1.3 specification: 6.1.2.6.1, "MathAlgorithm", p. 11: "A Math
  Algorithm is a simple mathematical operation with two operands".
* XTCE 1.3 schema: ``MathAlgorithmType`` (line 2661), its annotation
  (line 2663): "Describe a postfix (Reverse Polish Notation (RPN))
  notation based mathmatical equations"; ``MathOperationType`` (lines
  5312 and 5314): "It uses a stack where operands ... are pushed onto the
  stack".
* XTCE 1.2 specification: the same, 6.1.2.6.1, "MathAlgorithm", p. 11.
* XTCE 1.2 schema: the same, ``MathAlgorithmType`` (lines 2518 and 2520)
  and ``MathOperationType`` (lines 4981 and 4983).
* XTCE 1.1 specification: the same, 7.1.2.6.1, "MathAlgorithm", p. 12.
* XTCE 1.1 schema: ``MathAlgorithmType`` (line 1609) agrees with the
  specification's text, "A simple mathematical operation" (line 1611),
  but its ``MathOperation`` is a ``MathOperationType`` (lines 2714 and
  2716), the same postfix expression as in 1.2 and 1.3.
* 660.1-G-2: 4.3.7.3, "MathAlgorithm Element", p. 4-158: "describes
  formulas using a postfix notation"; its example in 5.11, "Defining
  Pseudo-Parameters", p. 5-31, has three operators and four operands.
* 660.0-B-2: as XTCE 1.2, p. 21.

tcs-xtce's reading: `contradictory 31 in the manual
<tcs-xtce.html#reading-contradictory-31>`__.

Why no option: the schema's structure allows any number of operations (XTCE 1.3
schema, ``MathOperationType``, lines 5312 and 5314), as the Element
Description's example shows (5.11, p. 5-31), and the specification's sentence
(6.1.2.6.1, p. 11) is garbled on its own terms, ending with an operand where an
operator is meant; no document is read differently by the two, only accepted or
not.

.. _contradictory 32:

Contradictory 32: What a name may hold
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text ("Note on Names") allows only digits, the
letters a-z, underscores, hyphens and backslashes in a name, reserving
``/``, ``.``, ``[``, ``]`` and ``:``; the 1.2 and 1.3 schemas' ``NameType``
allows every character but those and whitespace. The XTCE 1.1 schema
allows letters, digits, ``_`` and ``-`` only, and no backslash.

Locations:

* XTCE 1.3 specification: 6.1, "The Root Object - The SpaceSystem", "Note
  on Names", p. 5: names "may only contain numeric, a-z letters,
  underscores, hyphens, or backslashes".
* XTCE 1.3 schema: ``NameType`` (line 5320), its annotation (line 5322):
  "all characters are allowed except '.', '[', ']', ':', '/', and
  whitespace"; its pattern (line 5325), ``[^.\[\]:/ \t]+``.
* XTCE 1.2 specification: the same, 6.1, "Note on Names", p. 5.
* XTCE 1.2 schema: ``NameType`` (line 4989), its annotation (line 4991)
  worded differently, "all characters are allowed except '.', '[', ']',
  ':',  ' ', and '/'", and its pattern (line 4994), ``[^./:\[\] ]+``.
* XTCE 1.1 specification: the same, 7.1, "The Root Object - The
  SpaceSystem", "Note - on Names", p. 5.
* XTCE 1.1 schema: ``NameType`` (line 2741), its annotation (line 2743):
  "Only letters, digits, '_', ' ' and "-" are allowed", and its pattern
  (line 2746), ``[a-zA-Z0-9_\-]*``, which allows neither the space nor a
  backslash.
* 660.1-G-2: 3.3.3.1, "General", p. 3-3: "'NameType' is a restricted
  string with the pattern of '[^./:\[\] ]+'", the 1.2 pattern.
* 660.0-B-2: as XTCE 1.2, p. 15.

tcs-xtce's reading: `contradictory 32 in the manual
<tcs-xtce.html#reading-contradictory-32>`__.

Differences between XTCE versions that bear on it: `1213-001
<xtce-version-differences.html#v1213-001>`__.

.. _contradictory 33:

Contradictory 33: The default ``rangeForm``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema's default ``rangeForm`` is ``outside``. The Element
Description agrees in one place and calls ``inside`` "the default" in two
others, one of which also says ``inside`` is "the opposite of its
default".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmRangesType`` (line 5758), its ``rangeForm``
  (line 5791), and ``MultiRangeType`` (line 6154), its ``rangeForm``
  (line 6160): ``default="outside"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmRangesType`` (lines 5378 and 5411)
  and ``MultiRangeType`` (lines 5736 and 5742).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no ``rangeForm``.
  ``AlarmRangesType`` (line 2998) is always outside: "The ranges given
  are valid for numbers lower than the min and higher than the max
  values" (line 3000).
* 660.1-G-2: 4.3.2.3.7.2.1, "rangeForm - Outside Alarms", p. 4-58: "When
  the attribute rangeForm is 'outside' (the default)"; against it,
  4.3.2.3.7.6, "ChangeAlarm rangeForm--Outside/Inside", p. 4-62:
  "Inside, the default, and outside here have a consistent
  interpretation", and 4.3.2.3.8.1, "AlarmMultiRange--rangeForm", p. 4-64,
  the same sentence, after "the rangeForm should be set to the opposite
  of its default, to inside".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 33 in the manual
<tcs-xtce.html#reading-contradictory-33>`__.

Differences between XTCE versions that bear on it: `1112-683
<xtce-version-differences.html#v1112-683>`__, `1112-695
<xtce-version-differences.html#v1112-695>`__.

.. _contradictory 34:

Contradictory 34: A received value outside its ``ValidRange``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

For a parameter type the schema says a value outside the valid range is
"unreasonable", with the effect implementation dependent; for an argument
type's ``ValidRangeSet`` it calls the range a boundary check that
validates the input or output value. The Element Description calls the
valid range the overall or legal range of values, and says values outside
it are invalid but not alarmed, leaving the rest to the implementation.
None says whether a received value outside it is refused or decoded.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.1, "ArgumentTypeSet",
  p. 13, lists "valid range" among an argument type's information.
* XTCE 1.3 schema: ``FloatDataType``'s ``ValidRange`` (line 3562) and
  ``IntegerDataType``'s (line 3635), their annotations (lines 3564 and
  3637): "violations of the valid range make a parameter value
  "unreasonable", as opposed to reasonable to be reported. The exact
  effect of this state which should be of concern is implementation
  dependent"; ``ValidFloatRangeSetType`` (line 3785) and
  ``ValidIntegerRangeSetType`` (line 3802), the argument types'
  ``ValidRangeSet``, their ``ValidRange`` annotations (lines 3792 and
  3809): "This should be treated as a boundary check in an
  implementation to validate the input or output value."
* XTCE 1.2 specification: not addressed; 6.1.3.1, p. 13, as in 1.3.
* XTCE 1.2 schema: ``FloatDataType``'s and ``IntegerDataType``'s
  ``ValidRange`` (lines 3409 and 3482), annotations (lines 3411 and 3484)
  worded differently: "violations of the valid range make a parameter
  value "unreasonable", as opposed to reasonable to be reported, but in
  a state which should be of concern", without "implementation
  dependent"; ``ValidFloatRangeSetType`` and ``ValidIntegerRangeSetType``
  (lines 3624 and 3641), the same boundary-check annotation (lines 3631
  and 3648).
* XTCE 1.1 specification: not addressed; 7.1.3.1, "ArgumentTypeSet",
  p. 14, as in 1.3.
* XTCE 1.1 schema: ``FloatDataType``'s and ``IntegerDataType``'s
  ``ValidRange`` (lines 2042 and 2072): "The Valid Range bounds the
  universe of possible values this Parameter may have" (lines 2044 and
  2074); the argument types' ``ValidRangeSet`` (lines 901 and 923):
  "Numerical ranges that define the universe of valid values for this
  argument" (lines 903 and 925). Neither says what a value outside does.
* 660.1-G-2: 4.3.2.4.4.7, "ValidRange Element", p. 4-86: "For telemetry,
  the valid range supplies an overall possible range of value";
  4.3.2.3.9, "ValidRange and Alarms", p. 4-64: "the legal range of
  values", and p. 4-65: "values outside of this range are marked as
  invalid ... but are not really alarmed either (although this is an
  implementation-specific issue)".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema; as XTCE 1.2, p. 23,
  for 6.1.3.1.

tcs-xtce's reading: `contradictory 34 in the manual
<tcs-xtce.html#reading-contradictory-34>`__.

Differences between XTCE versions that bear on it: `1112-701
<xtce-version-differences.html#v1112-701>`__, `1213-163
<xtce-version-differences.html#v1213-163>`__, `1213-164
<xtce-version-differences.html#v1213-164>`__.

.. _contradictory 35:

Contradictory 35: Whether ``ValidRange`` applies to raw or calibrated values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema's ``validRangeAppliesToCalibrated`` defaults to ``true``, and
its annotation recommends ranges in calibrated values; the Element
Description says so once ("after calibration (typically)"), but elsewhere
that a valid range applies to the raw value, before calibration, and
that for a float type ``validRangeAppliesToCalibrated`` is ignored. Its
command-side figure allows either.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``validRangeAppliesToCalibrated`` of
  ``FloatDataType``'s and ``IntegerDataType``'s ``ValidRange`` (lines
  3569 and 3642) and of ``ValidFloatRangeSetType`` and
  ``ValidIntegerRangeSetType`` (lines 3796 and 3813), ``default="true"``,
  each annotated (lines 3571, 3644, 3798 and 3815): "By default and
  general recommendation, the valid range is specified in
  engineering/calibrated values, although this can be adjusted."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 3416, 3489, 3635 and 3652, annotated
  at lines 3418, 3491, 3637 and 3654.
* XTCE 1.1 specification: not addressed in the text; Figure 7.3, p. 8,
  shows "validRangeAppliesToCalibrated =true".
* XTCE 1.1 schema: ``validRangeAppliesToCalibrated``, ``default="true"``,
  without annotation, on ``NumericDataType`` (line 2103) and on the
  argument types' ``ValidRangeSet`` (lines 909 and 931).
* 660.1-G-2: 4.3.2.3.9, "ValidRange and Alarms", p. 4-64: "the legal
  range of values for this numeric DataEncoding after calibration
  (typically)"; against it, 4.3.2.4.4.2, "validRangeAppliesToCalibrated
  Attribute", p. 4-86: "ValidRange occurs on the raw values, before
  Calibration"; 4.3.2.4.6.2, "validRangeAppliesToCalibrated Attribute",
  p. 4-94: "The validRangeAppliesToCalibrated attribute is ignored since
  the ValidRange check is always applied before calibration"; Figure
  4-10, "Relationship of ParameterType Elements", p. 4-17, puts the
  "ValidRange Check" before "Calibration"; and for commands, 4.4.2.1,
  "General", p. 4-160: "ValidRange checks may be applied before
  calibration (units to raw) to the encoding data type or applied after
  reverse calibration".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 35 in the manual
<tcs-xtce.html#reading-contradictory-35>`__.

Differences between XTCE versions that bear on it: `1112-127
<xtce-version-differences.html#v1112-127>`__, `1112-318
<xtce-version-differences.html#v1112-318>`__, `1112-701
<xtce-version-differences.html#v1112-701>`__, `1112-703
<xtce-version-differences.html#v1112-703>`__, `1112-707
<xtce-version-differences.html#v1112-707>`__.

.. _contradictory 38:

Contradictory 38: ``useCalibratedValue="false"`` for parameters and commands
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says how a comparison's ``value`` string is to be
converted, and its two cases are the reverse of each other: for telemetry
parameters, ``useCalibratedValue="false"`` converts the value to the
data encoding's type and ``true`` to the parameter type's; for command
parameters, ``false`` uses the parameter type's and otherwise the data
encoding's. The schema makes no such difference: ``ArgumentComparisonType``
is "Identical to ComparisonType", and an argument reference's
``useCalibratedValue``, like a parameter's, defaults to the calibrated
value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType``'s ``useCalibratedValue``
  (line 1040), ``default="true"``; ``ArgumentInstanceRefType``'s (line
  1556), its annotation (line 1558): "Typically the calibrated/engineering
  value is used and that is the default."; ``ArgumentComparisonType``
  (line 1368), its annotation (line 1370): "Identical to ComparisonType
  but supports argument instance references."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterInstanceRefType`` (line 1003),
  ``ArgumentInstanceRefType`` (lines 1509 and 1511) and
  ``ArgumentComparisonType`` (line 1331).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 33:
  ``useCalibratedValue``, ``default="true"``; it has no comparisons of
  arguments.
* XTCE 1.1 schema: ``ParameterInstanceRefType``'s ``useCalibratedValue``
  (line 681), ``default="true"``; no argument comparisons.
* 660.1-G-2: 3.4.3.2.6, value Attribute, p. 3-8: "For telemetry
  parameters: 1) If the useCalibratedValue is 'false', then the value
  should be converted to the ParameterType's DataEncoding data type
  ... 2) If the flag is 'true', then the ParameterType's data type should
  be used." and "For command parameters: 1) If the useCalibratedValue is
  'false', then the data type represented by the ParameterType is used.
  2) Otherwise, the data type represented by the DataEncoding is used.";
  3.4.4, ParameterInstanceReferences, p. 3-18: "The default value of
  useCalibratedValue is 'true'."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 38 in the manual
<tcs-xtce.html#reading-contradictory-38>`__.

.. _contradictory 46:

Contradictory 46: Integer constants in a comparison
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 says an integer in a comparison's ``value`` "is base 10 form",
and its ``value`` attribute that an integer is an ``xs:integer``. XTCE
1.1 and 1.2 said "Numerical values are assumed to be base 10 unless
proceeded by 0x (hexadecimal), 0o (octal), or 0b (binary)", and the
Element Description recommends the hexadecimal, octal and binary forms
of the schema's own ``HexadecimalType``, ``OctalType`` and
``BinaryType``, which XTCE 1.3 still defines. So ``0x1F`` is a valid
constant under XTCE 1.1, 1.2 and the Element Description, and not under
XTCE 1.3's wording. None says whether a sign may precede the prefix. The
same change was made to integer types' ``initialValue``. Within the
XTCE 1.2 schema itself, an integer argument type's ``initialValue`` is a
``FixedIntegerValueType``, which takes the prefixes, while an integer
parameter type's is an ``xs:long``, which doesn't, under the same
annotation inviting them: a prefixed parameter ``initialValue`` is
invited by the annotation and refused by its type. The Element
Description also writes a ``ParameterToSet``'s ``NewValue``, an
``xs:integer`` in XTCE 1.2 and 1.3 alike, in hexadecimal.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (line 4684), its annotation (line
  4686): "For integer types it is base 10 form."; its ``value`` (line
  4695), its annotation (line 4697): "integer=xs:integer";
  ``ArgumentComparisonType`` (line 1368), "Identical to ComparisonType";
  ``FixedIntegerValueType`` (line 4847), "A simple union type combining
  integer, octal, binary, and hexadecimal types", with
  ``HexadecimalType`` (line 4900), ``0[xX][0-9a-fA-F]+``, ``OctalType``
  (line 5449) and ``BinaryType`` (line 4573); ``IntegerDataType``'s
  ``initialValue`` (lines 3652 and 3654): "Specify the value as a base 10
  integer."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ComparisonType`` (line 4410), its annotation (line
  4412): "Numerical values are assumed to be base 10 unless proceeded by
  0x (hexadecimal), 0o (octal), or 0b (binary)."; its ``value`` (lines
  4421 and 4423): "integer=xs:integer"; ``ArgumentComparisonType`` (line
  1331); ``FixedIntegerValueType`` (line 4551); ``IntegerDataType``'s
  ``initialValue`` (lines 3499 and 3501), an ``xs:long``: "binary, octal,
  or hexadecimal values may be given by preceding value with 0[b|B],
  0[o|O|, 0[x|X] respectively."; ``ArgumentIntegerDataType``'s
  ``initialValue`` (lines 3452 and 3454), a ``FixedIntegerValueType``,
  with the same annotation.
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 63,
  ``ComparisonType``: "Numerical values are assumed to be base 10 unless
  proceeded by 0x (hexadecimal), 0o (octal), or 0b (binary)."
* XTCE 1.1 schema: ``ComparisonType`` (line 2397), the same annotation
  (line 2399); its ``value`` (line 2404), a plain ``string`` without an
  annotation; ``FixedIntegerValueType`` (line 2546).
* 660.1-G-2: 3.4.3.2.6, value Attribute, p. 3-8, among its
  recommendations: "Numerical integer values use xsd:integer,
  xtce:HexadecimalType, xtce:OctalType, and xtce:BinaryType rules." Also
  4.4.5.3.5, p. 4-174: ``value="0xffff"``; 9.3.2.9, "ParameterToSet", p.
  9-8, and Annex A, pp. A-3 and A-4: ``<xtce:NewValue>0x00</xtce:NewValue>``
  and ``0x55``, where ``ParameterToSetType``'s ``NewValue`` is
  "integer=xs:integer" (XTCE 1.3 schema lines 2266 and 2268, XTCE 1.2 lines
  2202 and 2204).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 46 in the manual
<tcs-xtce.html#reading-contradictory-46>`__.

Differences between XTCE versions that bear on it: `1112-268
<xtce-version-differences.html#v1112-268>`__, `1112-272
<xtce-version-differences.html#v1112-272>`__, `1112-278
<xtce-version-differences.html#v1112-278>`__, `1112-585
<xtce-version-differences.html#v1112-585>`__, `1213-048
<xtce-version-differences.html#v1213-048>`__, `1213-055
<xtce-version-differences.html#v1213-055>`__, `1213-067
<xtce-version-differences.html#v1213-067>`__.

.. _contradictory 69:

Contradictory 69: The Header's ``validationStatus``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says ``validationStatus`` "indicates the XTCE
document validation status (successful, failed, etc.). The content of
the validationStatus attribute is left up to the end user." Every
schema makes it a required enumeration, ``Unknown``, ``Working``,
``Draft``, ``Test``, ``Validated``, ``Released`` or ``Withdrawn``,
"the state of this document in the evolution of the project using it",
so the values the Element Description suggests are invalid, and the
attribute means a stage of the document's life, not a result.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.1, "The Header Record",
  p. 6.
* XTCE 1.3 schema: ``HeaderType`` (line 4853), ``validationStatus``
  (line 4894), ``use="required"``, its annotation (line 4896);
  ``ValidationStatusType`` (line 5668), its values (lines 5670 to 5676).
* XTCE 1.2 specification: not addressed; 6.1.1, p. 6.
* XTCE 1.2 schema: the same, ``HeaderType`` (line 4557),
  ``validationStatus`` (line 4598), ``ValidationStatusType`` (line 5308).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 67,
  reprints the values.
* XTCE 1.1 schema: ``HeaderType`` (line 2552), ``validationStatus`` (line
  2583), the same seven values (lines 2586 to 2592).
* 660.1-G-2: 4.2.7.6, "validationStatus Attribute", p. 4-6, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 69 in the manual
<tcs-xtce.html#reading-contradictory-69>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
whose enumeration decides the values (XTCE 1.3 schema, ``ValidationStatusType``,
line 5668), and tcs-xtce computes nothing from the ``Header``, so none of its
output depends on the meaning.

.. _contradictory 70:

Contradictory 70: Aliases in references
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says "Aliases are not visible to
NameReferences." XTCE 1.3 reserves ``:`` "for implementations to use to
separate names from aliases using alias namespaces", so a reference may
name an item through an alias there. XTCE 1.1 and 1.2 reserved ``:``
"for future use as a selector for data from other SpaceSystems", which
doesn't conflict.

Locations:

* XTCE 1.3 specification: 6.1, "The Root Object - The SpaceSystem",
  "Note on Names", p. 5, as quoted.
* XTCE 1.3 schema: not addressed; ``AliasType`` (line 4473), its
  ``alias`` annotation (line 4484): "The alias does not have the
  restrictions that apply to name attributes."
* XTCE 1.2 specification: no contradiction; 6.1, "Note on Names", p. 5,
  as quoted.
* XTCE 1.2 schema: not addressed; ``AliasType`` (lines 4204 and 4215).
* XTCE 1.1 specification: no contradiction; 7.1, "Note - on Names",
  p. 5, as XTCE 1.2.
* XTCE 1.1 schema: not addressed; ``Alias`` (line 2325).
* 660.1-G-2: 3.4.2.5, "AliasSet Element", p. 3-5, its note, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 15 (no contradiction).

tcs-xtce's reading: `contradictory 70 in the manual
<tcs-xtce.html#reading-contradictory-70>`__.

Differences between XTCE versions that bear on it: `1112-433
<xtce-version-differences.html#v1112-433>`__, `1112-446
<xtce-version-differences.html#v1112-446>`__, `1112-467
<xtce-version-differences.html#v1112-467>`__, `1112-476
<xtce-version-differences.html#v1112-476>`__, `1112-516
<xtce-version-differences.html#v1112-516>`__, `1112-518
<xtce-version-differences.html#v1112-518>`__, `1112-581
<xtce-version-differences.html#v1112-581>`__, `1112-586
<xtce-version-differences.html#v1112-586>`__, `1112-727
<xtce-version-differences.html#v1112-727>`__, `1112-728
<xtce-version-differences.html#v1112-728>`__, `1112-730
<xtce-version-differences.html#v1112-730>`__, `1112-762
<xtce-version-differences.html#v1112-762>`__.

.. _contradictory 71:

Contradictory 71: ``spanOfInterestInSamples`` for a change per second
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says ``spanOfInterestInSamples`` "should be
ignored if changeType is set to 'changePerSecond'", and that
``spanOfInterestInSeconds`` "must be set to a positive value" then. The
schema says "The alarm also requires the spanOfInterest in both samples
and seconds to have passed before it is to trigger", and its defaults
are ``changeType="changePerSecond"`` and
``spanOfInterestInSeconds="0"``: a ``ChangeAlarmRanges`` that gives
neither is valid under the schema and an issue under the Element
Description, and a change per second waits for both spans under the
schema and for the seconds alone under the Element Description.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920), its attributes (lines 5924 to 5927).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 5524, 5526 and 5530 to 5533.
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same "both
  samples and seconds".
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115), its attributes (lines 3136 and 3137).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", and
  4.3.2.3.7.3.5, "spanOfInterestInSeconds Attribute", p. 4-61, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 71 in the manual
<tcs-xtce.html#reading-contradictory-71>`__.

.. _contradictory 88:

Contradictory 88: ``spanOfInterestInSamples`` above 1
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a change alarm's change "is calculated over the number
of samples specified in spanOfInterestInSamples": with a span of 2,
each sample is compared with the one two before it, the change taken
whole or, as the words also allow, per sample over the span. The Element
Description says a span of 2 means "every other sample is used in the
calculation": only every second sample is judged, against the one
judged before it, and the samples between are left out. For a span of
1 the two agree, as every sample is compared with the one before it;
above 1 they judge different samples. This is a change per sample's
span; for a change per second, whose span the Element Description says
to ignore, see `contradictory 71`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920), and its ``spanOfInterestInSamples`` (line
  5926), default 1.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ChangeAlarmRangesType`` (lines 5524 and
  5526).
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115) and its ``spanOfInterestInSamples`` (line 3136).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", p.
  4-61: a value of two means "every other sample is used in the
  calculation".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 88 in the manual
<tcs-xtce.html#reading-contradictory-88>`__.

.. _contradictory 72:

Contradictory 72: Argument types and command parameter types of one name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Annex B gives ``argumentTypeNameKey`` with the
selector ``xtce:CommandMetaData/xtce:ArgumentTypeSet/*|
xtce:CommandMetaData/xtce:ParameterTypeSet/*``, keys it says "properly
enforce" XTCE 1.2's uniqueness of names, so an argument type may not
share a name with a command parameter type. XTCE 1.2's key is the same,
but XTCE 1.3's selects only ``xtce:CommandMetaData/xtce:ArgumentTypeSet/*``,
so an XTCE 1.3 document may give the two one name.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``argumentTypeNameKey`` (lines 92 and 96).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no contradiction; ``argumentTypeNameKey`` (lines 92
  and 96), as the Element Description gives it.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no such key.
* 660.1-G-2: Annex B, "Keys", pp. B-1 and B-2.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (no contradiction).

tcs-xtce's reading: `contradictory 72 in the manual
<tcs-xtce.html#reading-contradictory-72>`__.

Why no option: the XTCE 1.3 schema's ``argumentTypeNameKey`` selects only
argument types (lines 92 and 96), so an argument type and a parameter type may
share a name, and a reference names which of the two it means
(``argumentTypeRef`` or ``parameterTypeRef``), so no lookup is ambiguous; XTCE
1.2's key belongs to the reading of XTCE 1.1 and 1.2 documents.
