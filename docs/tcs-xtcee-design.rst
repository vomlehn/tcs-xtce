================
tcs-xtcee Design
================

.. contents:: Contents
   :depth: 2
   :local:

How ``tcs-xtcee``, the XTCE editor, works inside, and why. How to use it is
in the `tcs-xtcee manual <tcs-xtcee.html>`__.

The editor
==========

The editor is a Rust program in ``editor/``, its windows in Slint, as
the TCS ground programs' are.  Its parts, each a module of the
``tcs-xtcee`` crate, except ``tree``, ``schema``, ``content``,
``validate``, ``fetch`` and ``convert``, which are the
``tcs-xtce-schema`` crate's (``rust/tcs-xtce-schema/``), with no window
in them, so that the parser can share them; the editor re-exports them
under the same names:

``tree``
   The document as it was written.  The XML binding reads a document into
   typed structures and writes it in its own hand, losing comments and
   layout; an editor that did that would turn a one-attribute change into
   a rewrite of the file.  So the editor keeps every piece of the text --
   the whitespace inside a tag, each attribute's quote character, the
   character references in a value, the text between elements -- and
   writes it back byte for byte.  A comment is a node among its siblings,
   so it stays where it was put.  Elements and comments carry ids that
   do not change while the document is open, so that an edit can name
   what it changes without depending on where it is.

``schema`` and ``content``
   Each version's schema, read from the file OMG published, which the
   program does not carry, OMG not allowing it to be redistributed: it is
   read the first time a document of its version is opened, made or
   converted to, from ``references/`` in a checkout or the user's data
   directory, where ``fetch`` downloads it once the person agrees.  What
   is read is element and attribute declarations, complex types with
   their bases merged in, simple types with their enumerations, patterns
   and ranges, and keys.  The part of XML Schema the XTCE schemas use is
   read, and anything else is refused, so that a schema using more of the
   language cannot be held to less than it says.  A complex type's
   content is an automaton over element names, which answers three
   questions: whether a list of children is allowed, and which
   declaration each child is of; which elements may go in at a place; and
   the shortest list that completes an element.

``validate``
   A document against its version's schema, the version chosen by the
   root's namespace and no other.  It agrees with ``xmllint`` on every
   shipped document and on random documents of every version and their
   conversions (``make editor-check``); two quirks of the schemas are
   followed as a validator follows them: 1.2's Derivation is of an
   abstract type, so no 1.2 document may hold one, and 1.2's message key
   takes in a MessageSet's LongDescription, which has no name.

``edit`` and ``session``
   Every change is one of three ops -- replacing some of an element's
   children, setting an attribute, renaming an element -- each holding
   what it replaces as well as what it puts, so its inverse is read off
   rather than worked out again.  The session makes a change only if it
   gives no element or attribute an error it did not have and adds no
   error; otherwise it undoes the ops it made and says why.  The comments
   written just before an element, with no blank line between, belong to
   it: they go where it goes and are taken out with it.  The undo
   histories are in memory only, as asked: the file is what lasts.

``transfer``
   Deleting, moving and copying several rows at once.  A window has a
   selected row, the one Insert, Paste and the other one-row items act
   on, and the rows selected together, which Cut, Copy, Delete, Move and
   a drag act on; a click makes the two the same row.  What is acted on
   is the elements and comments among the rows selected together, less
   any inside another of them, in document order, each element taking
   the comments that belong to it.  Each act is one change, its ops made
   one after another on a copy of each document it changes, so that each
   op is made for the document as the ops before it left it.

   Move up and Move down move a run of sibling elements next to each
   other by moving the element on the other side of the run round it,
   which leaves the run's ids, and so its selection, as they were; rows
   that are not such a run cannot be moved up or down.

   Rows are copied as XTCE text: the elements as written, each given the
   ``xmlns`` declarations, from around it, of the prefixes it uses and
   does not declare, so that the text means the same wherever it goes.
   Text is pasted in the document's namespace prefix, with the
   declarations the place already has, or no longer needs, taken out.
   Text that declares no namespace is taken to be in the document's:
   that is what a piece of a file copied in a text editor is, and the
   schema check that every change gets judges the result.  Text in
   another XTCE version's namespace is refused rather than converted
   silently.  Whether the clipboard's first element may go before,
   after or in the selected row is asked as Insert asks it, of the
   content automaton at that place; that greys the Paste items, and the
   paste itself is checked whole, as every change is.

   XTCE 1.3's schema keys give each parameter, type, container and
   command of a SpaceSystem a name of its own, so a copy pasted beside
   what it copies is refused, as any change that adds a schema error is.
   Two definitions of one name that the schema allows, such as a
   telemetry and a command parameter, are pasted, and the duplicate-name
   warning ``refs`` gives marks the copy; the editor does not rename
   anything itself, since a new name would also have to be given to
   references in what is pasted.

   A move -- a cut then a paste, or a drag -- takes the rows out and puts
   them in as one change, in one document or two.  In one document they
   keep their ids; into another they go by way of the copy's text, which
   puts them in its prefix, and are given its ids.  Rows cut and then
   pasted are a move only while the cut is still the last change to
   their document and the clipboard still holds their text: the paste
   then undoes the cut and makes the move in its place, so that the
   history holds one step, named "move ... before, after or into ...".
   Otherwise a paste is a copy.

   A move keeps references whole.  Every reference that resolved before
   the move is resolved again, by the parser's rule, in the documents
   as the move leaves them, with what moved followed to its new place;
   one that would name something else, or nothing, is written again in
   the same change, as Rename everywhere writes references: by the
   definition's name alone if that finds it from where the reference is,
   or else by its path from the root, an absolute reference staying
   absolute, any member part kept.  This covers references in every open
   document and in what moved, and a definition moved in front of
   another of the same name, which would otherwise take its references.
   A delete that would leave a reference outside what is deleted naming
   nothing asks first.

   A copy keeps the references in it naming what they named, and touches
   no others, since the original is still there.  As rows are copied,
   what each reference in them resolves to is noted: a definition copied
   with it, by its place among the copied elements, or one outside the
   copy, by its kind and its path from the root.  The note is kept with
   the text the copy was put on the clipboard as, and a paste of that
   text, or a drag with Ctrl held, resolves the copy's references where
   it goes and writes again, in the same change and as a move does, each
   that does not name what was noted.  A reference to a definition
   copied with it names the copy, not the original: a container copied
   with the types it uses is then a whole that stands by itself, as a
   SpaceSystem copied whole is, rather than half a copy leaning on the
   original; and a copy of a definition beside the original in one
   SpaceSystem is refused by the schema's keys anyway.  A reference to a
   definition outside the copy names the original.  Text that did not
   come from this editor has no notes, and is pasted as it is.

``refs``
   The references between definitions, resolved by the parser's rule
   (``scoped`` in ``tcsxtce_parse::compile``, which the parser's
   references and its run-time lookups use too) under the readings the
   parser is given, so the editor and the parser agree about what a
   mission means and what it refuses; its tests hold it to the shipped
   missions, which the parser builds.

``convert``
   A version at a time.  The rules were made by comparing the three
   schemas element by element and attribute by attribute -- 1,330
   differences between 1.1 and 1.2, 377 between 1.2 and 1.3, most of
   them type names that never appear in a document -- and reading the
   schemas' own annotations, the only place the changes are explained:
   the specifications have no history of changes.  A rename or a rewrite
   the schemas show is a rule; what the older version cannot say is
   found by checking the result against its schema and taken out, and
   reported as lost; an element the older version requires and that may
   be empty is put in; a value neither document holds is asked for.  The
   rest is refused, saying why.

``codec`` and ``tools``
   The packet layout, encoding and decoding, and the parser's check
   are the parser's: the editor runs its command line,
   ``tcs_xtce::cli::run``, in its own process, rather than working out a
   field's size again, which would be a second statement of the same
   rules; encoding and decoding then run the Python codecs it writes,
   with ``python3`` and the ``tcsxtce`` package.  The digest is the
   ``tcs-xtce`` crate's.

``make``
   New elements made complete, and random valid documents of any version
   for the tests, from the content automata.

``settings``, ``find`` and ``help``
   What the File, Edit and Help menus need apart from the windows, each
   tested on its own: the settings file, which holds whether autosave is
   on, the recent files File > Open Recent offers and the readings
   Tools > Readings gives the parser, checked by the parser's own
   reading of its flags (``Resolutions`` in ``tcsxtce_parse::resolve``),
   read again before every change and written whole, so that two editors
   running at once add to each other's list; the element Find selects next, in the
   outline's order, coming round to the top; and which copy of the
   manual Help opens, the one on this machine before the one on the web.

A document opened in an older version is converted to 1.3 only in memory
when the parser is asked about it.  The editor never changes a
document's version except when asked to convert it.

The windows
===========

The windows are Slint, their behaviour in ``gui``.  The clipboard is the
desktop's, through the ``arboard`` crate, which Slint's own text fields
use; the editor reads it once a second, so that text another program put
there decides which Paste items are offered.  The tests and the
screenshots use a clipboard kept in memory and never touch the desktop's.
The menus' keys are Slint's menu shortcuts, so each item shows its key.
Slint gives a menu's shortcuts every key before whatever has the focus,
which would take Ctrl+Z, Ctrl+Shift+Z, Ctrl+X, Ctrl+C and Ctrl+V from a
field being edited; so the items those keys belong to have them only
while no text field has the focus, as Slint's
``TextInputInterface.text-input-focused`` says, and in a field the keys
are the field's, for its text.

Going to an element -- by Find, by a reference or from a problem -- asks
the outline to keep the selection in view.  The window scrolls once the
selected row has been laid out and says where it is, and goes on keeping
it in view, as the rows around it are laid out, until a row is pressed
on or the outline is scrolled by hand.

A drag by a row's grip is followed in the window, which works out from
the pointer's height in a row whether the rows would go before it, after
it or in it; the editor is asked what that would do, by the same check a
paste makes, and the answer is shown beside the pointer and decides
whether a line, an arrowhead and the words, or a cross and the reason,
are drawn.  A drop is made by the code a paste of cut rows uses, or with
Ctrl held by the code a paste of copied rows uses.  Ctrl is followed
through the drag, from the pointer's events, which carry the keyboard's
modifiers, and from the key itself pressed or let go while the pointer
is still, and the words and the marks are asked for again when it
changes; a copy is drawn reddish purple with a + beside the line or box,
a move blue without (not orange, which the editor keeps for errors), so
that the shape says which as well as the colour.  The row whose grip is
pressed is not selected until the drop, since selecting draws the
outline again and would end the drag: the editor is told which row it
is, and drags it alone if it is not selected.

Colours say the same as the TCS windows' (tcs-ui's ``colors.slint`` in
tcspecial).  An error is orange and a warning, which might be meant,
yellow: each filling the mark beside a row, with *E* or *W* in it in
black, and darkened for the problem's words on white.  Red is not used:
it is kept for what is safety-critical, which nothing in an editor is
(IEC 60073 and ISO 3864 keep red for danger, emergency and stop).  No
colour is the only sign: every mark has its letter and every problem its
words.

Embedded Documentation
======================

The documentation made from the comments in the code, as HTML. Only
``make embedded-docs`` in the top directory makes it, into ``docs/api``,
which isn't committed, so these links work in a checkout once it has
run, not on the project's site.

`tcs-xtcee <api/rust-editor/tcs_xtcee/index.html>`__
    The editor's workings, its windows included.

See Also
========

`The tcs-xtce design documents <design.html>`__
    What each of tcs-xtce's design documents covers.

`The tcs-xtce design <tcs-xtce-design.html>`__
    The code generator and the runtimes, whose Python package the editor's
    packet layout, encode and decode window and check use.

`The tcs-xtcee manual <tcs-xtcee.html>`__
    Using the editor.
