=======================
tcs-xtcee User Manual
=======================

.. contents:: Contents
   :depth: 2
   :local:

.. note::

   This is an alpha release of tcs-xtcee. It is not fully tested and not
   feature complete. Comments are very welcome, as are people interested in
   collaborating on it. Please open an issue or a pull request at
   https://github.com/vomlehn/tcs-xtce; the contributing guide,
   https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html, says
   how.

Introduction
============


``tcs-xtcee`` is a graphical editor for XTCE documents.  It holds a
document to the XTCE version it is written in: XTCE 1.1, 1.2 or 1.3,
each checked against the schema OMG published for it.  It changes a
document only where it is edited, so a file it saves differs from the
file it opened only in what was changed: comments, blank lines,
indentation, quoting and the order of attributes are kept as written,
and a comment stays where it was put when the elements around it are
edited, moved or deleted.

XTCE 1.0 is not one of the versions: its schema was published only
inside its specification, never in a form a program can read.

Building it
===========

.. code-block:: sh

   make editor                  # builds it
   editor/target/release/tcs-xtcee FILE...

The tcs-xtce package installs it as ``/opt/tcs/bin/tcs-xtcee``,
already built, with the Python package it uses installed beside it.

The packet layout and the parser's check run the parser, ``tcs-xtce``
(`Running the parser <tcs-xtce.html#running-the-parser>`__), inside the
editor. The encode and decode window runs the Python codecs the parser
generates with ``python3`` and the ``tcsxtce`` Python package, the packet
runtime: from a checkout, run ``make python`` first, or set
``TCS_XTCE_PYTHONPATH`` to the directory that holds ``tcsxtce``.

OMG's files
===========

The editor holds each document to the schema OMG published for its XTCE
version, and opens OMG's specification at an element.  OMG does not allow
either to be redistributed, so neither is built into the editor or
packaged with it.  Each is downloaded from OMG, with ``curl``, the first
time it is needed, and only once you have agreed:

* a version's schema when a document of that version is opened or made,
  or a document is converted to it;
* a version's specification when Tools > Specification of this element
  asks for it.

The editor asks in a dialog, saying what is to be downloaded, from where
and to where; Cancel downloads nothing and leaves the document unopened,
and the status line says how to download the file yourself.  The
commands (`From the command line`_) ask on the terminal, and without a
terminal, as in a Makefile or a CI job, download nothing and stop, unless
given ``--download``.

What is downloaded is kept in ``~/.local/share/tcs-xtcee/``
(``$XDG_DATA_HOME/tcs-xtcee`` if set), as ``xtce-1.3.xsd`` and
``XTCE-1.3.pdf`` (or ``1.1``, ``1.2``), so each is asked about once.  A
file you download yourself and save there under that name is used as it
is.  In a checkout, the editor uses the copies in ``references/``
instead, which ``make test-editor`` fetches (``make -C references
editor``), so that its tests need no network and ask nothing.

Its windows
===========

``tcs-xtcee FILE...`` opens each file in a window of its own.  The files
given together are one mission (`Missions in several documents
<tcs-xtce.html#missions-in-several-documents>`__): a reference in one can
name a definition in another, and File > Open adds another document to
the mission.  File > Open Recent offers the last ten files opened or
saved (`Opening again, and leaving`_).

Each window shows:

* the document as a tree.  Each element's row is its start tag, as the
  source gives it: its name after a ``<``, then its attributes, each its
  name, ``=`` and its value in a box, separated by spaces, and a ``>``.
  The attributes wrap to the width of the window, a long row going on
  under its first attribute.  A box is one em wide when it is empty and
  grows across with what is typed in it.  A value is never wrapped: a
  box is a line taller only for each line its text starts, and a value
  wider than the window makes the outline scroll across.  Where the
  schema gives the values an attribute may take, the box is a list of
  them.  Only the attributes an element gives, and
  those it must, are shown; its right-click menu adds the rest, and one
  added is put in when it is given a value.  An open element shows, one
  level deeper, its value if it holds one, its comments and the
  elements in it.  An element with a problem in it is marked **E** for
  an error or **W** for a warning, on its row and on every row above
  it, so a closed row shows that something inside it is wrong, and what
  is wrong is written under the element's row, marked the same way, and
  an attribute it is about is marked too.  Resting the pointer on a
  name shows what the schema says of it; on an attribute's, whether it
  is required and what it is when not given.  Each element's and
  comment's row starts with a grip, six dots, by which it is dragged
  (`Dragging rows`_);
* the problems: every schema error; as an error, every reference whose
  meaning the readings refuse (`Readings`_); and, as warnings, every
  reference that names nothing in the open documents and every two
  definitions of one name.  Picking one selects the element it is
  about;
* a Source tab, where the document's text can be edited and applied as
  a whole.

The window's title says the XTCE version and the file, its path
shortened the way file managers shorten one -- your home directory as
``~``, and the directories between the first and the last few left out,
as ``…``, where the window is too narrow for them -- so that it always
ends with the file's name; it starts with ``*`` while the document has
changes that are not saved.  The pictures in
this manual are the editor's own windows, opened on the documents in
``examples/`` and drawn by ``make screenshots``.

.. figure:: shots/tcs-xtcee-open-1.png
   :alt: The editor's window just after tcs-xtcee housekeeping.xtce: the
         menus File, Edit, View, Insert, Version, Tools and Help; the
         Structure and
         Source tabs; an outline whose only open row, <SpaceSystem
         name=[Housekeeping] >, is selected, and under it the closed
         <TelemetryMetaData>; below it a line of hints, "Problems: 0
         error(s), 0 warning(s)", and the status line saying which file
         was opened.

   ``tcs-xtcee housekeeping.xtce``: the root, SpaceSystem Housekeeping,
   is open and selected.  Its row is its start tag, with its required
   attribute ``name`` in a box; its right-click menu adds the others it
   may have.  Below the outline are the problems, none here, and the
   status line.

Selecting, opening and closing
==============================

A click on a name selects its row, which the Edit and Insert menus act
on; Ctrl+click adds a row to the selection or takes it out, and
Shift+click selects every row from the selected one to it.  Dragging
across names selects every row dragged across, Ctrl added to those
already selected; dragged past the top or the bottom, the tree scrolls,
faster the further past the pointer goes.

The rows selected together are what Cut, Copy, Delete and Move up and
down act on; the row clicked last is the one Insert, Paste and the other
menu items act on.

Right-clicking a row opens a menu of what can be done to it, at the
pointer:

* on an element: **Insert**, listing what may go in it as the Insert
  menu does, and **Insert ready-made**; **Add an attribute**, listing
  the attributes the schema allows that it does not give yet; an
  **Edit** submenu holding the Edit menu's Cut, Copy, Paste, Move,
  comment, Rename and Find usages; and **Delete**.  A right click on an
  element that is not selected selects it alone first; on one already
  selected, the menu acts on the whole selection;
* on a comment: the same Edit submenu and Delete, and **Edit the
  comment**, which puts the cursor in its text;
* on an attribute's name: **Edit** followed by its name, which puts the
  cursor in its box, or, where the schema gives the values it may take,
  **Set ... to**, listing them; **Remove**, greyed and marked
  *(required)* for one the schema requires; and, for a reference that is
  given, **Go to what it names**;
* on an element's value: **Edit value**.

An item that can do nothing is greyed, and says why in its words where
the reason is not plain: *Insert (nothing more fits)*, *Add an attribute
(none left)*.

The selection is marked by its rows' colour and by a line down the
column where its topmost element starts, with a ↔ handle at the middle
of the part of the line in view.  Dragging the handle opens or closes
every selected element, and everything in it, to the depth whose column
the pointer is let go over; the line follows the pointer, and words
beside it say what letting go will do.  Dragged right, it opens each
element less deep than that, so that the rows down to that depth are
shown, and leaves open what is open.  Dragged left, it closes each
element as deep or deeper, so that none deeper is shown, and leaves
closed what is closed.  Elements outside the selection are not changed.
The triangle beside a name opens or closes that element alone.

View > Expand all opens every element of the document, so that the
outline shows all of it.  View > Collapse all closes every element but
the root, as a document is when it is opened; a selection closed away
moves to the row above it that is still shown.

Finding your way round a document
---------------------------------

A first look round ``housekeeping.xtce``, from the window it opens in:
opening the outline a few levels at once, reading what the schema says
of an element, and following a reference to what it names.

.. figure:: shots/tcs-xtcee-open-2.png
   :alt: The selected root row, with the round handle dragged a few
         columns right of the line marking the selection, and beside it a
         box saying "open to depth 3".

   **1.** The ↔ handle of the selection, the root, dragged right: the words
   beside it say what letting go will do.

.. figure:: shots/tcs-xtcee-open-3.png
   :alt: The outline opened three levels deep: TelemetryMetaData, in it
         ParameterTypeSet and ParameterSet, and in them five types and
         five parameters, each closed.

   **2.** Let go, the selection is opened so that the rows down to depth
   3 are shown: the root is depth 0, so the types and the parameters.

.. figure:: shots/tcs-xtcee-browse-1.png
   :alt: The outline with ParameterTypeSet closed, and under the name
         ParameterSet a box saying "A list of Parameters for this Space
         System" (XTCE 1.3 schema, line 236).

   **3.** ParameterTypeSet closed with the triangle beside it, and the
   pointer resting on the name ParameterSet, which shows what the schema
   says of it.

.. figure:: shots/tcs-xtcee-browse-2.png
   :alt: Parameter Temperature selected, its row <Parameter
         name=[Temperature] parameterTypeRef=[TemperatureType] >, and the
         menu of parameterTypeRef open: Edit parameterTypeRef, Remove
         parameterTypeRef (required) greyed, and Go to what it names.

   **4.** Parameter Temperature selected with a click on its name, and
   its ``parameterTypeRef`` right-clicked.  It is a reference, so its
   menu offers **Go to what it names**.

.. figure:: shots/tcs-xtcee-browse-3.png
   :alt: ParameterTypeSet open again, and FloatParameterType
         TemperatureType selected in it.

   **5.** **Go to what it names** selects the type the reference names,
   FloatParameterType TemperatureType, opening the rows above it.

Finding an element by its name
------------------------------

Edit > Find... (Ctrl+F) asks for some text, and selects the first
element, from the top of the document, whose ``name`` attribute holds
it, upper or lower case alike: ``volt`` finds ``BusVoltage`` and
``VoltageType``.  The rows above it are opened and the outline scrolls
to it, as **Go to what it names** does, and the status line names it.
Edit > Find next (F3) selects the next such element below the one
selected, coming round to the top after the last, so pressing F3 again
and again goes through them all.  F3 before anything has been looked
for asks, as Find does.  The status line says so when no name holds the
text, and the selection is left as it was.  What is looked for is
kept for every window, so the same text can be looked for in each
document of a mission.

Find looks at names only.  To list where a definition is used, select
it and use Edit > Find usages (`Deleting, moving and copying`_).

Editing a value
===============

An attribute's box is edited in place, and Enter sets it (Ctrl+Enter in
a comment, whose Enter starts a new line); until then, nothing is
changed.  Setting it is a change, which is checked as every change is
(`Changes the version does not allow`_).

.. figure:: shots/tcs-xtcee-edit-1.png
   :alt: Parameter Temperature selected, and its menu open: Insert, Add
         an attribute, Edit and Delete.

   **1.** The menu of Parameter Temperature, right-clicked: **Add an
   attribute** lists the attributes the schema allows that it does not
   give.

.. figure:: shots/tcs-xtcee-edit-2.png
   :alt: The parameter's row with shortDescription before its name, its
         box holding "The heater plate's temperature" with the text cursor
         at its end, and parameterTypeRef wrapped onto a second line.

   **2.** ``shortDescription`` chosen: its box, one em wide when empty,
   grows as it is typed in, and the attributes after it go on the next
   line to make room.

.. figure:: shots/tcs-xtcee-edit-3.png
   :alt: The Edit menu open, its first item "Undo set shortDescription";
         behind it the box holds the text.

   **3.** Enter sets it: the change is taken, and Edit > Undo names it.
   The attribute's name is now in bold, as the names of those the
   element gives are.

Changes the version does not allow
==================================

Every change is held to the document's version.  An attribute set to a
value its type does not allow, an element put where the schema does not
allow it, a required element or attribute taken out, a source edit that
breaks the schema: each is refused, the document is left as it was, and
the status line says why and what the schema wants.  A document opened
with errors can be corrected a change at a time, but no change may make
it worse.

.. figure:: shots/tcs-xtcee-refuse-1.png
   :alt: The name box of Parameter Temperature holding "Plate
         temperature", typed but not yet set.

   **1.** A name with a space in it typed into the parameter's ``name``.

.. figure:: shots/tcs-xtcee-refuse-2.png
   :alt: The whole window after Enter: the name box holds Temperature
         again, and the status line says "XTCE 1.3 does not allow that,
         so it was not done: line 70: name: "Plate temperature" is not of
         the form NameType", with the pattern NameType requires.

   **2.** Enter: XTCE 1.3 does not allow a space in a name, so the change is
   refused.  The box shows the name as it was, and the status line says
   why, with the pattern the schema's NameType requires.

So that nothing is ever put in half-made, Insert offers only the
elements the schema allows in the selected element, and each is made
complete: with its required attributes, each given a value of the right
kind, and the fewest children that complete it.  Ready-made parts are
offered where they fit: integer, float and boolean types in a
ParameterTypeSet, and in a SpaceSystem the six-byte primary header of a
CCSDS space packet (CCSDS 133.0-B), with its types, its parameters and
the abstract container a packet builds on.

.. figure:: shots/tcs-xtcee-insert-1.png
   :alt: The Insert menu open while ParameterTypeSet is selected, listing
         StringParameterType, EnumeratedParameterType,
         IntegerParameterType and the other parameter types "in
         ParameterTypeSet", then five ready-made parts: unsigned 8-bit
         and 16-bit integer types, a signed 32-bit integer type, a 32-bit
         float type and a Boolean type.

   **1.** ParameterTypeSet selected: Insert lists what may go in it, and
   below them the ready-made parts that fit.

.. figure:: shots/tcs-xtcee-insert-2.png
   :alt: A new row, <IntegerParameterType name=[new1] >, selected at the
         end of ParameterTypeSet, its required name new1; the
         line marking the selection, with its handle, is beside it, and
         ParameterTypeSet is no longer selected.

   **2.** IntegerParameterType chosen: one is put in, complete, its required
   ``name`` given a value of the right kind, and selected in place of
   ParameterTypeSet.

Deleting, moving and copying
============================

Delete, Cut, Copy, Move up and Move down, in the Edit menu, act on every
row selected (`Selecting, opening and closing`_), each element with
everything in it and the comments written just before it, as one change
that one Undo takes back.  A row inside another selected row goes with
it.  The root cannot be deleted or cut.

Move up and Move down move a run of selected elements next to each other
under one element, together, past the element before or after the run.
For rows under different elements, or with others between them, the two
items are greyed, though such rows can still be deleted, cut and copied.

.. figure:: shots/tcs-xtcee-delete-1.png
   :alt: Parameter HeaterOn and Parameter BusVoltage selected together,
         each with a bar at its left, Parameter Temperature between them
         not selected.

   **1.** Parameter HeaterOn clicked, and Parameter BusVoltage added with
   Ctrl+click.

Deleting a definition that a reference outside what is deleted still
names asks first, listing the references.  **Show the usages** lists them
in place of the problems, as Edit > Find usages does, and deletes
nothing.

.. figure:: shots/tcs-xtcee-delete-2.png
   :alt: A question: "2 elements are still named by 3 reference(s):",
         then HeaterOn on lines 78 and 83 and BusVoltage on line 80 of
         housekeeping.xtce, "Delete anyway?  The references will then
         name nothing.", and the buttons Delete anyway, Show the usages
         and Cancel.

   **2.** Edit > Delete: the container Status names both parameters.

.. figure:: shots/tcs-xtcee-delete-3.png
   :alt: The outline without HeaterOn and BusVoltage, Parameter
         PacketLength selected, the rows above it marked W, and three
         warnings that HeaterOn and BusVoltage name no parameter; the
         status line says "delete 2 elements: done".

   **3.** Delete anyway: both go, as one change, and the references
   that named them are now warnings.  The row before them is selected.

Cut, copy and paste
-------------------

Edit > Cut (Ctrl+X) and Copy (Ctrl+C) put the selected rows on the
desktop's clipboard as XTCE text, the elements as they are written, each
with the namespace declarations it needs, so they can be pasted in
another document, in another window, or in a text editor.  Paste before,
Paste after and Paste in, last put what the clipboard holds before the
selected row, after it, or in it, after what it holds; each is greyed
where the schema does not allow the clipboard's first element, as Insert
offers only what fits.  Edit > Paste (Ctrl+V) pastes after the selected
row, or in it when after it is not allowed.  While a field is being
edited, Ctrl+X, Ctrl+C and Ctrl+V, and Ctrl+Z and Ctrl+Shift+Z, are the
field's: they cut, copy, paste, undo and redo its text, not rows, and the
Edit menu shows no keys beside those items until the field is left.

Text pasted is put in the document's namespace prefix.  Text that
declares no namespace, as a piece copied from a file in a text editor
usually does, is taken to be in the document's own; text of another XTCE
version is refused, to be converted first (`Converting between
versions`_).  A paste is checked as every change is: one that breaks
the schema is refused, the status line saying why.  XTCE gives the
parameters, types, containers and commands of a SpaceSystem names of
their own, so a copy pasted beside what it copies is refused until one
of them is renamed; where the schema allows two definitions of one name,
the paste is made, the copy is marked **W** and the status line says
so.

A copy pasted keeps the references in it naming what they named where
they were copied, writing again, by name or by path from the root as a
move does (`References kept whole`_), each that would name something
else, or nothing, where the copy goes.  A reference to a definition
copied with it names the copy, so that a container copied with the types
it uses uses the copied types; a reference to a definition outside the
copy names the original.  References elsewhere are not touched: the
original is still there.  This holds for rows copied in this editor;
text from another program is pasted as it is.

.. figure:: shots/tcs-xtcee-copy-1.png
   :alt: rover.xtce's Parameter battery selected, its parameterTypeRef
         volts, a type of the Rover SpaceSystem.

   **1.** ``split-mission``'s documents open, and Rover's parameter
   ``battery``, of the type ``volts``, copied with Edit > Copy.

.. figure:: shots/tcs-xtcee-copy-2.png
   :alt: pus.xtce's window: Parameter battery first in its ParameterSet,
         selected, its parameterTypeRef /Rover/volts; no
         problems; the status line "paste Parameter battery before
         Parameter ccsds-version: done; 1 reference(s) written again to
         name what they named".

   **2.** Paste before the PUS document's first parameter: ``volts``
   names nothing in PUS, so the copy's reference is written
   ``/Rover/volts``, which names the type it named.

Rows cut and then pasted are moved, not copied: the paste puts them
back as one change, named "move ... after ..." in Edit > Undo, in place
of the cut, so long as the clipboard still holds them and nothing else
has been changed in their document since the cut.  Their references are
kept whole as a move keeps them (`References kept whole`_).

.. figure:: shots/tcs-xtcee-cut-1.png
   :alt: The Edit menu open after cutting Parameter HeaterOn, with
         Parameter HeaterPower selected: "Undo cut Parameter HeaterOn",
         Cut, Copy, Paste, Paste before and Paste after available, with
         their keys beside them, and Paste in, last greyed.

   **1.** Parameter HeaterOn cut with Ctrl+X, and Parameter HeaterPower
   clicked: a Parameter may go before or after another, not in it.

.. figure:: shots/tcs-xtcee-cut-2.png
   :alt: The outline with Parameter HeaterOn selected after Parameter
         HeaterPower, no problems, and the status line "move Parameter
         HeaterOn after Parameter HeaterPower: done".

   **2.** Ctrl+V: the parameter is moved, as one change.

References kept whole
---------------------

A move -- a cut and its paste, or a drag -- that changes how a
reference finds what it named writes the reference again, in the same
change, so that it names what it named: by the definition's name alone
where that finds it, an absolute reference staying absolute; or else
by its path from the root, as the readings of where an absolute path
starts find it (``--resolve-open absolute-path``, see `undefined 101
<tcs-xtce.html#reading-undefined-101>`__ in the tcs-xtce manual); or
else, where they refuse every absolute path, as by default, by a path
relative to the reference's own SpaceSystem, such as ``../Rover/uint16``.
An absolute reference the readings refuse names nothing for the editor,
and so is not written again.
This holds for references in every open document of the mission, and
for those in what is moved.  The status line says how many were
written again.

.. figure:: shots/tcs-xtcee-move-1.png
   :alt: The Edit menu of rover.xtce's window after IntegerParameterType
         uint16 was cut from dt.xtce, with ParameterTypeSet selected:
         Paste before and Paste after greyed, Paste in, last available.

   **1.** ``split-mission``'s three documents open; the type ``uint16``
   cut from ``dt.xtce``, and Rover's ParameterTypeSet selected.

.. figure:: shots/tcs-xtcee-move-2.png
   :alt: Rover's ParameterTypeSet with IntegerParameterType uint16 at
         its end, selected; no problems; the status line "move
         IntegerParameterType uint16 into ParameterTypeSet: done; 4
         reference(s) written again to name what they named".

   **2.** Paste in, last: the type moves to ``rover.xtce``, and the four
   references to it, written ``/dt/uint16``, are written again.

.. figure:: shots/tcs-xtcee-move-3.png
   :alt: Rover's Parameter event-data selected, its parameterTypeRef now
         /Rover/uint16.

   **3.** ``event-data``'s type is now ``/Rover/uint16``; so are the
   PUS document's.  One Undo, in any of the three windows, puts it all
   back.

Dragging rows
-------------

Each element's and comment's row has a grip at its left, six dots, by
which it is dragged; dragging across names still selects rows.  A grip
on a selected row drags every row selected; on another row, that row
alone.  While dragging, a line with an arrowhead before or after the row
under the pointer, or a box round it, shows where the rows would go,
and words beside the pointer say what letting go will do, or, after a
cross, why it would do nothing: the schema does not allow them there, or
it is where they are.  Near a row's top they go before it, near its
bottom after it, and between, in it; over an attribute's row, in its
element.  Dragged past the top or the bottom, the outline scrolls.  Let
go, they are moved as one change, their references kept whole.

Held while letting go, Ctrl copies the rows instead of moving them,
pressed or let go at any time in the drag: the line or box is reddish
purple, not blue, with a **+** in a black circle beside it, and the words say
"copy" rather than "move".  The copy is put in as one change, checked
as a paste is, its references kept naming what they named as a pasted
copy's are; and since a copy leaves the rows where they are, it may go
beside them or in them.

.. figure:: shots/tcs-xtcee-drag-1.png
   :alt: Parameters HeaterOn and Temperature selected; a blue line with
         an arrowhead at its left under Parameter HeaterPower, and beside
         the pointer a box saying "move 2 elements after Parameter
         HeaterPower".

   **1.** The two parameters dragged by HeaterOn's grip to the bottom of
   HeaterPower's row.

.. figure:: shots/tcs-xtcee-drag-2.png
   :alt: The same selection dragged to the top of ParameterTypeSet's
         row: no line, and a box saying "not here: XTCE 1.3 does not
         allow Parameter there, in TelemetryMetaData" after a cross.

   **2.** Over the top of ParameterTypeSet, where a Parameter may not go.

.. figure:: shots/tcs-xtcee-drag-3.png
   :alt: The parameters in the order PacketLength, BusVoltage,
         HeaterPower, HeaterOn, Temperature, the last two still selected.

   **3.** Let go after HeaterPower: both move, and stay selected.

.. figure:: shots/tcs-xtcee-copy-drag-1.png
   :alt: The container Status open, its five ParameterRefEntry rows; a
         blue line with an arrowhead under the last, and the words "move
         ParameterRefEntry after ParameterRefEntry".

   **4.** The container's second entry, HeaterOn's, dragged by its grip
   to the end of the list.  It is not selected, so it is dragged alone.

.. figure:: shots/tcs-xtcee-copy-drag-2.png
   :alt: The same, with Ctrl held: the line reddish purple, a + in a black
         circle left of its arrowhead, and the words "copy
         ParameterRefEntry after ParameterRefEntry".

   **5.** Ctrl pressed: letting go now copies it.

.. figure:: shots/tcs-xtcee-copy-drag-3.png
   :alt: Six ParameterRefEntry rows, the new last one selected.

   **6.** Let go: a copy of the entry is put at the end, and selected;
   the entry itself stays where it was.

.. figure:: shots/tcs-xtcee-remove-1.png
   :alt: The menu of the root's name attribute: Edit name, and Remove
         name (required), greyed.

   An attribute the schema requires cannot be removed: its menu's
   **Remove** is greyed and says why.

Problems in a document
======================

The problems list is drawn again after every change, and a click on a
problem selects the element it is about, opening the rows above it.  The
pictures are of a copy of ``housekeeping.xtce`` with two mistakes put in
it: a coefficient that is not a number, and a parameter whose type is
named ``PowrType``, which nothing defines.

.. figure:: shots/tcs-xtcee-problems-1.png
   :alt: The window just after opening the faulty copy: the root and the
         closed TelemetryMetaData marked E; the problems list titled
         "Problems: 1 error(s), 1 warning(s)", an error marked E on line
         44, "coefficient: "one eighth" is not a number", and a warning
         marked W on line 72, "PowrType names no parameter type in this
         mission".

   **1.** Opened: the list gives each problem with its line, an error marked
   **E** and a warning **W**, and every row above a problem carries the
   worse mark, closed or not.

.. figure:: shots/tcs-xtcee-problems-2.png
   :alt: After clicking the warning: Parameter HeaterPower, marked W,
         is selected, its parameterTypeRef, which holds PowrType, marked
         W, and under the row the problem's text, marked W.

   **2.** A click on the warning selects Parameter HeaterPower.  Its row
   marks the attribute the problem is about **W**, as a warning, as it
   is in the list, and says under it what is wrong.

.. figure:: shots/tcs-xtcee-problems-3.png
   :alt: After setting parameterTypeRef to PowerType: no W marks, and the
         list titled "Problems: 1 error(s), 0 warning(s)" holding only
         the error on line 44.

   **3.** ``PowerType`` typed in its place and Enter pressed: the warning is
   gone, from the list and from the rows.

Undo and redo
=============

Edit > Undo (Ctrl+Z) and Redo (Ctrl+Shift+Z) name the change they undo
or redo.  Each document has a history of its own.  A rename across documents -- Edit > Rename
everywhere, which renames a definition and every reference to it in the
open documents -- is one step in each document's history, and is undone
in all of them at once, when it is the last change in each.  The
histories are kept only while the editor runs: they are gone when it is
closed.

Saving, autosave and recovery
=============================

The editor looks at its documents once a second, and does what is
below once two seconds have passed since the last change: so two to
three seconds after it.

With autosave on, a changed document is then written to its file.
File > Autosave turns it off and on, and the setting is kept in
``~/.tcs/tcs-xtcee/settings``, where every TCS program keeps its own, with
the list File > Open Recent offers (`Opening again, and leaving`_) and the
readings Tools > Readings gives the parser (`Readings`_).  With it
off, a changed document that has not been saved is kept in a recovery
copy in ``~/.local/state/tcs-xtcee/`` (``$XDG_STATE_HOME`` if set), so
that a crash loses at most the last seconds; the next time the document
is opened, the editor offers the copy's changes, which Undo then takes
back if they are not wanted.  Saving removes the copy.

Autosave on or off, a document never yet saved -- one made with File >
New document -- has no file to write over, so it gets a recovery copy
until File > Save writes it; so does a document whose file another
program has changed, until you choose what to do (below).

.. figure:: shots/tcs-xtcee-save-1.png
   :alt: The File menu open: New document (Ctrl+N), Open (Ctrl+O), Open
         Recent, Add a document to the mission, Save (Ctrl+S), Save as
         (Ctrl+Shift+S), "Autosave: on (turn off)", Close (Ctrl+W) and
         Exit (Ctrl+Q).

   File > Save (Ctrl+S) writes the document now, and Save as
   (Ctrl+Shift+S) writes it to another file and goes on with that one;
   the item below Save as says whether autosave is on, and turns it off
   or on.

.. figure:: tcs-xtcee-change.svg
   :alt: A flow chart.  A change -- a field and Enter, Insert, Delete,
         Move, Apply the source or Convert -- is checked against the
         document's XTCE version.  If it adds an error, or gives an
         element one it did not have, it is refused, shown by a dashed
         vermillion box with a cross: the document is left as it was and
         the status line says why.  Otherwise it is taken, shown by a
         solid bluish green box with a tick: Edit > Undo names it, the
         title starts with *, and the outline and problems are drawn
         again.  Two to three seconds after the last change, with
         autosave on, it is written to its file through a temporary file
         renamed over it; with autosave off, it is kept in a recovery
         copy in ~/.local/state/tcs-xtcee/ until File > Save writes it
         the same way and removes the copy.

   What happens to a change, from the check to the file.

A file is written whole or not at all: to a temporary file beside it,
flushed, then renamed over it.  A file changed on disk by another
program -- git, another editor -- is noticed, and the editor asks
whether to reload it, which Undo can undo, or keep its own version; it
does not write over the other change until one is chosen.

Opening again, and leaving
--------------------------

File > Open Recent lists the last ten files opened or saved, the most
recent at the top, each once and by its whole path.  Choosing one opens
it as File > Open does.  A file that is no longer there is taken off the
list, and the status line says so.  **Clear the list**, at the bottom,
empties it.  The list is kept in the settings file, above, so it is
there the next time the editor runs; an editor running beside another
adds to the list the other keeps rather than writing over it.

File > Close (Ctrl+W) closes the window and its document, offering to
save it first when it has changes autosave would not write.  File > Exit
(Ctrl+Q) closes every window in the same way, one after another, and the
editor ends with the last; closing a window with its title bar's button
does the same as Close.  Cancel, in the question about a document, keeps
that window open.

Converting between versions
===========================

Version > Convert to XTCE *version* converts the document to another
version, a version at a time, as one change that Undo undoes.  Before
anything is changed the conversion dialog lists:

* **Changed**: what is written another way in the other version, such
  as an element 1.3 renamed (``RelativeTimeAgumentType``, as 1.2 spells
  it, becomes ``RelativeTimeArgumentType``), 1.1's byte order list
  becoming 1.2's ``byteOrder`` attribute, or a default the versions read
  differently written out so that its meaning is kept;
* **Lost**: what the older version cannot say, on the way down, such as
  1.3's ``disabled`` on an alarm.  A conversion that loses anything is
  made only when the box agreeing to the loss is ticked;
* **Needed**: what the document does not hold and the other version
  requires, such as the sizes of an array's dimensions, which 1.1 does
  not give, or a DiscreteLookupList's ``defaultValue``, which 1.3
  requires.  Each is asked for in the dialog;
* **Refused**: what cannot be converted at all, with why, such as a 1.3
  unit 1.2 has no word for.

.. figure:: shots/tcs-xtcee-convert-1.png
   :alt: The Version menu open on simple_string.xtce, offering "Convert
         to XTCE 1.1..." and "Convert to XTCE 1.2...".

   **1.** The Version menu offers the versions the document is not in;
   ``simple_string.xtce`` is in 1.3.

.. figure:: shots/tcs-xtcee-convert-2.png
   :alt: The conversion dialog: "The conversion can be made."; under
         "Lost: what the other version cannot say (1)", the
         TerminationChar of String8Type's encoding, and under "Changed
         (2)", an empty LongDescription and an empty UnitSet that XTCE 1.1
         requires; an unticked box "Convert anyway, losing what is listed
         as lost"; the Convert button, not available, and Cancel.

   **2.** Convert to XTCE 1.1, by way of 1.2: 1.1 cannot say the string's
   termination character, so Convert waits for the box agreeing to lose it.

The rules come from comparing the three schemas element by element and
attribute by attribute; the design describes them.  A converted document
is checked against its new version's schema before it is taken.

Tools
=====

Tools > Packet layout
   Draws each packet's fields to scale, each with its name and size
   written in it, as the tcs-xtce parser lays the packet out, and shows
   the parser's size report (`Size report <tcs-xtce.html#size-report>`__).

Tools > Encode and decode
   Encodes values given as JSON into a packet's bytes, and decodes bytes
   given in hexadecimal, with the Python codecs the parser generates
   for the mission, so what it shows is what the generated code does.

Tools > Compare with a file
   Lists how another file differs from the document in what it means:
   comments, layout, attribute order, prefixes and the order of
   unordered sets are ignored, as the digest ignores them.

Tools > Digest
   Gives the document's digest, as ``xtce-digest`` computes it.

Tools > Specification of this element
   Opens the version's specification, searching it for the selected
   element where the PDF viewer can (Evince can), asking first to
   download it the first time (`OMG's files`_).

Tools > Readings
   Shows and changes the readings the parser is given (`Readings`_).

A mission in XTCE 1.1 or 1.2 is converted to 1.3 in memory for the
parser's tools, which read 1.3; its files are not changed.

Readings
--------

XTCE leaves some things open, and the tcs-xtce parser refuses what
relies on one of them unless it is told how to read it, with
``--resolve-open ISSUE:READING``; it copies another implementation's
departure from XTCE only when asked to, with ``--match-implementation
DEPARTURE:IMPLEMENTATION`` (`Resolving open issues
<tcs-xtce.html#resolving-open-issues-resolve-open>`__, `Matching other
implementations
<tcs-xtce.html#matching-other-implementations-match-implementation>`__);
and which kinds of behaviour it reads without evaluating, as a build
without its ``behaviour`` feature needs, with ``--allow-behaviour KIND``
(`Structure and behaviour
<tcs-xtce.html#structure-and-behaviour-allow-behaviour>`__).
The editor gives the parser the readings Tools > Readings shows,
whenever it runs it: for Packet layout, and for Encode and decode.  A
mission whose calibrated values are held as integers, for example, is
refused until the readings say how to round them, such as
``calibrated-rounding:half-up``.

Tools > Readings shows the items of each flag, one a line, to change.
OK takes them if the parser would, and keeps them in the settings file
(`Saving, autosave and recovery`_), a line each, as
``resolve-open=calibrated-rounding:half-up`` or
``match-implementation=DEPARTURE:IMPLEMENTATION`` or
``allow-behaviour=KIND``; if the parser would
not, the dialog stays open and says why under the items, marked **E**
and in orange, with the parser's own message: an item not written
``ISSUE:READING``, an issue or reading the parser does not know, or a
departure given to both flags.  Cancel leaves the readings as they
were.  With none, the default, every issue is read as its default
reading, as the parser reads it given no flags.

The readings decide what a reference names, too, as the parser resolves
it.  Whether an unqualified name is looked for in each SpaceSystem that
encloses the reference's, as well as in its own, is ``name-scope``
(``upward`` looks there, ``local`` doesn't); whether a relative path is
looked for from each of them is ``path-scope`` (``upward``, its
default, does, ``exact`` doesn't).  Under ``reject``, the default of
``name-scope`` and a reading of ``path-scope``, a reference that names
something only from an enclosing SpaceSystem is an error, marked
**E**, with the parser's message naming the flag that relaxes it, and
Find usages does not count it.

The command line can give readings for one run, in place of the kept
ones, in the parser's own syntax:

.. code-block:: sh

   tcs-xtcee --resolve-open calibrated-rounding:half-up FILE...
   tcs-xtcee --resolve-open=name-scope:upward,path-scope:exact FILE...
   tcs-xtcee --allow-behaviour=alarms,verifiers FILE...

Each flag may be given more than once, and its items, given on the
command line, take the place of the kept items of that flag; the kept
ones are not changed.  The items of every ``--resolve-open`` add up, in
the order given, and when an issue appears more than once its last
occurrence overrides every earlier one, as the parser reads them; an
empty value or item (two commas in a row, or a comma first or last) of
any flag is refused, as the parser refuses it, and so is white space other
than the one space that may follow a comma, with a message that says which
item and column.  In Tools > Readings, blank lines are passed over, but an
empty item within a line is refused.  The editor does not start if the parser would
refuse them, and says why.  Kept readings the parser would refuse, as
from a settings file edited by hand, are kept as they are, and the
status line says what is wrong with them.

Help
====

Help > tcs-xtcee manual
   Opens this manual in the desktop's browser, with ``xdg-open``: the
   copy in the checkout the editor is run in, or was built in, or the
   copy installed beside it (``/opt/tcs/share/doc/tcs-xtce``), and
   where there is none, the copy on the web,
   https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee.html.  The status
   line says which.

Help > About tcs-xtcee
   Gives the editor's version and its license (`License`_).

Keys
====

The menus' keys, written beside their items:

.. list-table:: The menus' keys
   :header-rows: 1

   * - Keys
     - Menu item
   * - Ctrl+N
     - File > New document...
   * - Ctrl+O
     - File > Open...
   * - Ctrl+S
     - File > Save
   * - Ctrl+Shift+S
     - File > Save as...
   * - Ctrl+W
     - File > Close
   * - Ctrl+Q
     - File > Exit
   * - Ctrl+Z
     - Edit > Undo
   * - Ctrl+Shift+Z
     - Edit > Redo
   * - Ctrl+F
     - Edit > Find...
   * - F3
     - Edit > Find next
   * - Ctrl+X
     - Edit > Cut
   * - Ctrl+C
     - Edit > Copy
   * - Ctrl+V
     - Edit > Paste

While a field is being edited, Ctrl+Z, Ctrl+Shift+Z, Ctrl+X, Ctrl+C and
Ctrl+V are the field's, for its text (`Cut, copy and paste`_).  A key
does nothing where its item is greyed.  In a field, Enter sets it
(`Editing a value`_).

From the command line
=====================

The schema checking and the converting run without the windows, for a
Makefile or a CI job:

.. code-block:: sh

   tcs-xtcee check FILE...
   tcs-xtcee --check FILE...
   tcs-xtcee convert FILE --to 1.2 [--allow-loss] [--set KEY=VALUE]...
                 [-o OUT]
   tcs-xtcee sample VERSION SEED

Each takes ``--download``, which downloads a schema not yet on this
machine without asking (`OMG's files`_).  ``check`` holds each file, on
its own, to its version's schema, prints each error as
``FILE:LINE: error: ...``, and fails if there is one.  It does not look
at references: a reference that names nothing, or two definitions of one
name, is a warning in the editor, not an error, so ``check`` neither
prints it nor fails on it.  ``convert`` prints what it changed, lost, needs and
refuses; it writes nothing if anything is refused or needed, or, without
``--allow-loss``, if anything would be lost.  Each need is printed with
the ``--set`` that answers it.  ``sample`` prints a random valid document
of a version, which the tests use.

``--check`` reads each file as the editor opens one and holds it to its
version's schema, as ``check`` does, if that schema is on this machine;
if it is not, it prints ``FILE:1: note: ...``, saying the file was read
but not held to the schema, and does not fail.  It never downloads
anything, even given ``--download``.  It is what the package's
installation check runs (``/opt/tcs/libexec/check/tcs-xtce``), where no
schema has been downloaded yet and nothing may be.

Testing
=======

``make test`` in the tcs-xtce checkout runs the editor's tests with the
rest (``make test-editor`` runs them alone): its documents, schemas,
checker, conversions and windows, the windows drawn without a display.
``make editor-check`` holds the editor to ``xmllint``: it makes random
documents of every version, converts each to every other, and has
``xmllint`` judge every document made.

License
=======

tcs-xtcee is part of tcs-xtce, and is licensed as it is: under either of
the Apache License, Version 2.0 (``LICENSE-APACHE``, or
http://www.apache.org/licenses/LICENSE-2.0) or the MIT license
(``LICENSE-MIT``, or http://opensource.org/licenses/MIT), at your option.

See Also
========

`The tcs-xtce manuals <manual.html>`__
    What each of tcs-xtce's manuals covers.

`The tcs-xtce manual <tcs-xtce.html>`__
    The code generator, the runtimes and ``xtce-digest``, which the editor's
    packet layout, encode and decode window and check use.

`The tcs-xtcee design <tcs-xtcee-design.html>`__
    How the editor works inside, and why.

`XTCE, the OMG specification <https://www.omg.org/spec/XTCE/>`__
    The Object Management Group's XML Telemetric and Command Exchange
    standard, whose versions 1.1, 1.2 and 1.3 the editor edits.
