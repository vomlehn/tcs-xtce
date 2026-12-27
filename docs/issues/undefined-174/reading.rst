174. .. _reading-undefined-174:

     **Parts of an argument assigned across an inheritance chain**
     (`undefined 174`_). A meta-command that assigns an argument, or an
     element or member of it, where a base meta-command assigns parts of
     it, or one that assigns parts of an argument a base meta-command
     assigns, is refused as unsupported by default (``--resolve-open
     assignment-parts-inherited:reject``), the refusal naming the
     meta-command and what each level assigns.

     ``merge-parts`` takes each part from the nearest meta-command that
     assigns it: a base's assignments to parts the derived meta-command
     doesn't assign still hold. ``derived-replaces-argument`` takes the
     derived meta-command's assignments to the argument alone, the
     base's discarded. Under both, a part both levels assign takes the
     derived meta-command's value, as the Element Description's Table
     4-20 says of an argument; two levels that each assign the argument
     whole are no part of this point. An abstract meta-command may assign
     some parts of an argument and leave the rest to the meta-commands
     derived from it; a concrete one whose assignments, with its bases',
     leave a part unassigned is refused as not yet supported. A whole
     value of an aggregate or an array, at either level, is read as
     ``--resolve-open assignment-whole-value`` says
     (`reading-undefined-179`_): under ``merge-parts`` a derived
     meta-command's parts are laid over a base's whole value, and a
     derived whole value replaces a base's parts.
