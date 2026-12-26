130. .. _reading-undefined-130:

     **Algorithms whose outputs trigger each other in a loop**
     (`undefined 130`_). By default tcs-xtce refuses as unsupported an
     algorithm in such a loop where a packet triggers it, naming every
     link, such as "A's output X triggers B, B's output Y triggers A"
     (``--resolve-open algorithm-loop:reject``), as a loop through
     references is refused elsewhere; with ``--skip-unsupported`` that
     packet leaves it out. A link is an ``OnParameterUpdateTrigger`` on
     an algorithm's output, or, under ``trigger-none:any-input``, an
     output that is an input of a ``CustomAlgorithm`` without a
     ``TriggerSet``. Under ``algorithm-loop:once-per-update``, tcs-xtce
     0's reading, each algorithm runs at most once for each update from
     outside the algorithms; ``algorithm-loop:tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. A packet runs each algorithm it
     triggers once, and an algorithm's output triggers no other in it,
     so a loop changes nothing there.
