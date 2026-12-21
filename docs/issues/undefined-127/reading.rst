127. .. _reading-undefined-127:

     **A** ``CustomAlgorithm`` **without a** ``TriggerSet``
     (`undefined 127`_). By default tcs-xtce refuses as unsupported such
     an algorithm in a packet that holds one of its inputs, naming it
     (``--resolve-open trigger-none:reject``); with
     ``--skip-unsupported`` that packet leaves it out. Under
     ``trigger-none:never``, tcs-xtce 0's reading, no packet runs it;
     ``trigger-none:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. Under
     ``trigger-none:any-input`` a packet that holds one of its inputs
     runs it, as though each input were the parameter of an
     ``OnParameterUpdateTrigger``, so that ``trigger-update`` says
     whether every value the packet holds is an update (see
     `reading-ambiguous-104`_), and ``algorithm-loop`` counts its inputs
     among its triggers (see `reading-undefined-130`_).
