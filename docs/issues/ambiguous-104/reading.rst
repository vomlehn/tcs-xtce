104. .. _reading-ambiguous-104:

     **What counts as an update for an** ``OnParameterUpdateTrigger``
     (`ambiguous 104`_). By default tcs-xtce refuses as unsupported an
     algorithm that a packet triggers only by holding the parameter of
     one of its ``OnParameterUpdateTrigger`` elements, naming it
     (``--resolve-open trigger-update:reject``); one the packet's
     container triggers too is run, as every reading runs it. With
     ``--skip-unsupported`` that packet leaves it out. Under
     ``trigger-update:every-sample``, tcs-xtce 0's reading, every value
     the packet holds is an update, so each packet that holds the
     parameter runs the algorithm; ``trigger-update:tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. ``trigger-update:changed-value``,
     only a value that differs from the last, is refused as not
     implemented: it needs the value an earlier packet held, which a
     codec, decoding each packet alone, doesn't keep. Whether an
     algorithm's output, or a command's ``ParameterToSet``, counts as an
     update has no reading yet: an output triggers no algorithm in a
     packet, and tcs-xtce sets no parameter for a command.
