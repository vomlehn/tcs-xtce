107. .. _reading-ambiguous-107:

     **Values for the copies of a repeated entry** (`ambiguous 107`_). An
     entry with a ``RepeatEntry`` is decoded as a list of its copies, one
     value each, under every reading: a parameter's or argument's values,
     or for a ``ContainerRefEntry``, each copy's entries. Encoding is where
     the readings differ. Under ``--resolve-open repeat-encode:each-copy``,
     the reading tcs-xtce has always taken, the program gives a list with
     a value for each copy, and encoding fails with ``BadSize`` unless it
     holds as many as the count; a count another value gives is worked
     out from the list's length, and isn't a field of its own. Under
     ``repeat-encode:same-value`` the program gives a list of one value,
     which encoding writes into every copy, failing with ``BadSize`` for
     a list of any other length; a count another value gives is then a
     field of its own, which the program sets, as nothing else says how
     many copies there are. A list decoded under ``same-value`` holds
     every copy, and so must be cut to one value before it is encoded
     again. With ``X`` repeated 3 times, ``each-copy`` encodes [1, 2, 3]
     as 1, 2 and 3, and ``same-value`` encodes [7] as 7, 7 and 7.

     The one value is given as the list is: a ``Vec`` or ``FixedVec`` of
     one element in the generated Rust, a list of one in the generated
     Python, ``len`` 1 in the generated C, and in the run-time codec, the
     first copy's slots alone (``X[0]``, or each entry of ``Rec[0]``). A
     fixed-size list that ``each-copy`` starts full of the type's initial
     values starts empty under ``same-value``; one with an
     ``initialValue`` starts with that one value, as ``repeat-initial``
     concerns only ``each-copy``'s copies.

     By default tcs-xtce refuses, as unsupported, an entry with a
     ``RepeatEntry`` whose count can be above 1 (``--resolve-open
     repeat-encode:reject``), naming the entry and the readings. The
     document is refused when it is read, as the readings give the
     encoder of every such entry another interface, and give the
     generated code a count field under ``same-value`` that ``each-copy``
     has not, whatever count a packet turns out to have; a count another
     value gives is taken as able to be above 1. A fixed count of 1 is no
     repeat, and is accepted under every reading. The repeats of a
     segment entry are parts of one value (see `reading-undefined-87`_),
     and this doesn't apply to them. ``each-copy`` is tcs-xtce 0's
     reading, which ``repeat-encode:tcsxtce-0`` and ``all:tcsxtce-0`` give
     too. Both readings are tcs-xtce's own, applied alike in the generated
     Rust, C and Python and in the run-time codec.
