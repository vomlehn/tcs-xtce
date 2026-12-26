105. .. _reading-ambiguous-105:

     **An** ``OnContainerUpdateTrigger`` **on a base container**
     (`ambiguous 105`_). By default tcs-xtce refuses as
     unsupported an algorithm whose ``OnContainerUpdateTrigger`` names a
     container that the packet's own derives from, where nothing else
     triggers it in that packet, naming both (``--resolve-open
     trigger-abstract-container:reject``); with ``--skip-unsupported``
     that packet leaves it out. Under
     ``trigger-abstract-container:derived-too``, tcs-xtce 0's reading,
     every container derived from the one named triggers it, as the
     Element Description says a Service's abstract container stands for
     those derived from it; ``trigger-abstract-container:tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. Under
     ``trigger-abstract-container:exact`` only a packet of the container
     named triggers it, so a trigger on an abstract container never
     fires.
