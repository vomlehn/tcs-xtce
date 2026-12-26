159. .. _reading-undefined-159:

     **What a derived container's own check covers** (`undefined 159`_).
     By default (``--resolve-open derived-check-span:reject``) tcs-xtce
     refuses the ``ErrorDetectCorrect`` of a container with a
     ``BaseContainer``, or of a ``CommandContainer`` that extends its
     ``BaseMetaCommand``'s container, that has no transform algorithms of
     its own and inherits at least one entry its bases declare; an
     inherited entry with an ``IncludeCondition`` counts, as it is
     declared whether or not it is there. ``derived-check-span:whole-packet``
     reads the check as covering the whole packet or command from its
     start, inherited entries too, and, for a container a
     ``ContainerRefEntry`` includes, the whole container from its start,
     as tcs-xtce always did; where the bits stop is `undefined 25`_'s. It
     holds alike for telemetry and commands, in the run-time codec and in
     the code generated for Rust, C and Python. tcs-xtce 0 read it so,
     which ``derived-check-span:tcsxtce-0`` and ``all:tcsxtce-0`` give
     too.
