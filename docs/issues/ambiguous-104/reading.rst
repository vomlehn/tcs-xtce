104. .. _reading-ambiguous-104:

     **What counts as an update for an** ``OnParameterUpdateTrigger``
     (`ambiguous 104`_). Every value of the parameter a packet holds is an
     update, whether or not it differs from the last, so each packet that
     holds the parameter runs the algorithm.

     Why no option: the texts settle it for a value received. The XTCE
     1.3 specification makes triggers events such as a "new parameter or
     container instance" (6.1.2.6.5, p. 11), an instance being an
     occurrence of the value rather than a distinct value, and the
     schema fires the trigger "when a Parameter update is received"
     (``TriggerSetType``, XTCE 1.3 schema, line 2764) and when the
     parameter is "updated (processed) with a new value"
     (``OnParameterUpdateTriggerType``, line 2707). Earlier versions had a
     ``--resolve-open`` option, ``trigger-update``, which refused such an
     algorithm by default; its reading ``every-sample``, tcs-xtce 0's, is
     what tcs-xtce now always does, and its reading ``changed-value`` is
     gone. Whether an algorithm's output, or a command's
     ``ParameterToSet``, counts as an update the texts leave open, but it
     is not reached: an output triggers no algorithm in a packet, and
     tcs-xtce sets no parameter for a command.
