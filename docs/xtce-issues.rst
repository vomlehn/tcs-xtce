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
     - OMG, *XML Telemetric and Command Exchange, Version 1.2*
     - formal/18-10-04, January 2019
   * - XTCE 1.2 schema
     - Its normative schema, ``SpaceSystem.xsd``
     - 20180204
   * - XTCE 1.1 specification
     - OMG, *XML Telemetric and Command Exchange (XTCE), v1.1*
     - formal/2008-03-01, March 2008
   * - XTCE 1.1 schema
     - Its schema
     - 06-11-06 (20061101)
   * - 660.1-G-2
     - CCSDS, *XML Telemetric and Command Exchange (XTCE) -- Element
       Description*, Informational Report (Green Book), Issue 2
     - CCSDS 660.1-G-2, August 2021
   * - 660.0-B-2
     - CCSDS, *XML Telemetric and Command Exchange -- Version 1.2*,
       Recommended Standard (Blue Book), Issue 2
     - CCSDS 660.0-B-2, February 2020

The OMG documents are at https://www.omg.org/spec/XTCE/: each version's
specification at ``https://www.omg.org/spec/XTCE/<version>/PDF``, and the
schemas at https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd (1.3),
https://www.omg.org/spec/XTCE/20180204/SpaceSystem.xsd (1.2) and
https://www.omg.org/spec/XTCE/20061101/06-11-06.xsd (1.1). In a checkout
of tcs-xtce, ``make editor`` in ``references/`` fetches the four of 1.2
and 1.3 into that directory, as ``XTCE-<version>.pdf`` and ``xtce-<version>.xsd``, and
``make references`` in the top directory fetches the latest
specification and schema, as ``XTCE.pdf`` and ``SpaceSystem.xsd``. The
CCSDS documents are at https://public.ccsds.org/Pubs/660x1g2.pdf and
https://public.ccsds.org/Pubs/660x0b2.pdf; tcs-xtce's ``references/``
keeps copies, ``CCSDS-660x1g2.pdf`` and ``CCSDS-660x0b2.pdf``.

tcs-xtce doesn't read XTCE 1.1 documents. The XTCE 1.1 locations are
kept as history: they show where each issue began, which a proposal to
the committee needs.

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
133.0-B-2, *Space Packet Protocol* (June 2020), whose conventions for
numbering bits and for spare bits XTCE leaves unstated; W3C, *XML Schema
Part 2: Datatypes, Second Edition* (October 2004), the version XTCE's
schemas use, and W3C, *XML Schema Definition Language (XSD) 1.1 Part 2:
Datatypes* (April 2012), which define the ``xs:`` types XTCE's values
are written in; and IEEE 754-2019, *Standard for Floating-Point
Arithmetic*, which defines the double those types hold. They are cited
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

..
   A new issue goes in files of its own, docs/issues/<kind>-<n>/
   (table-row.rst, section.rst, reading.rst, place.txt), and edits
   nothing in this file: the tables of issues and the sections below
   include lists that issue_includes.py makes from those files, so
   that branches that each add an issue never conflict over the same
   lines.  issue_includes.py's head says what each file holds.

.. list-table:: The undefined issues
   :header-rows: 1
   :widths: 8 56 22 14

   .. include:: issues/undefined-rows.rst

.. list-table:: The incomplete issues
   :header-rows: 1
   :widths: 8 56 22 14

   .. include:: issues/incomplete-rows.rst

.. list-table:: The ambiguous issues
   :header-rows: 1
   :widths: 8 56 22 14

   .. include:: issues/ambiguous-rows.rst

.. list-table:: The contradictory issues
   :header-rows: 1
   :widths: 8 56 22 14

   .. include:: issues/contradictory-rows.rst

Undefined
=========

.. include:: issues/undefined-sections.rst

Incomplete
==========

.. include:: issues/incomplete-sections.rst

Ambiguous
=========

.. include:: issues/ambiguous-sections.rst

Contradictory
=============

.. include:: issues/contradictory-sections.rst
