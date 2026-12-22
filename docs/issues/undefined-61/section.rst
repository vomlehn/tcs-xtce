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
