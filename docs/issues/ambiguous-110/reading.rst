110. .. _reading-ambiguous-110:

     **Whether a** ``BlockMetaCommand`` **is one packet or one per step**
     (`ambiguous 110`_). By default tcs-xtce refuses, as
     unsupported, a ``BlockMetaCommand`` of more than one step, its
     nested blocks' steps counted under ``block-nesting:expand``, naming
     it (``--resolve-open block-packets:reject``); a block of one step is
     one packet under both readings. ``--resolve-open
     block-packets:per-step`` sends each step as a packet of its own, in
     order, as tcs-xtce's block API has always presented a block: steps,
     each with its meta-command and argument values, for the application
     to pack and send; ``tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
     ``block-packets:joined`` sends the steps as one packet, the steps'
     packets one after another, in order, with nothing between them.
     ``Mission::pack_block`` packs a block as its reading says, each
     step's arguments given the step's values and the others their
     ``ArgumentAssignment``\ s' or ``initialValue``\ s, and gives each
     packet to a function the caller passes: once for each step under
     ``per-step``, once under ``joined``; ``Mission.pack_block`` gives
     them in Python as a list, ``xtce_dyn_pack_block`` to a C function,
     and ``tcsxtce::pack_block`` in C++ as a vector. Packing a block
     allocates, as it reads the steps' values from their text; it is for
     tools.
