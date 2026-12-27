172. .. _reading-undefined-172:

     **An argument assigned twice in one list** (`undefined 172`_). A
     ``BaseMetaCommand``'s ``ArgumentAssignmentList``, or a
     ``BlockMetaCommand``'s ``MetaCommandStep``'s, that assigns an
     argument, or an element or member of one, more than once is refused
     as unsupported by default (``--resolve-open
     assignment-repeated:reject``), the refusal naming the meta-command,
     or the block and its step, and the argument or part as written.

     ``last-wins``, tcs-xtce 0's reading, which
     ``assignment-repeated:tcsxtce-0`` and ``all:tcsxtce-0`` give too,
     takes the last value the list gives, in the run-time codec and in
     the generated codecs alike, and as the value a block's step gives. A derived meta-command's assignment to
     an argument a base meta-command assigns is no part of this point:
     it takes the base's place, as the Element Description's Table 4-20
     says.
