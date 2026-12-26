160. .. _reading-undefined-160:

     **Which entries a derived container's transform covers**
     (`undefined 160`_). By default (``--resolve-open
     derived-transform-span:reject``) tcs-xtce refuses the transform
     algorithms of a container that inherits at least one entry its bases
     declare (an inherited entry with an ``IncludeCondition`` counts), and
     of an abstract container a ``ContainerRefEntry`` includes whose
     derived containers are matched after it. The readings are one rule,
     whether the container is the derived one or a base, and whether the
     derived container is fixed or matched dynamically:

     * ``derived-transform-span:own-entries``: each container's transform
       covers its own entries only; inherited entries, and those of the
       derived container matched after an abstract one, are read as they
       stand on the wire.
     * ``derived-transform-span:whole-container``: the transform covers
       the whole container, inherited entries and matched derived
       containers too. It applies only to a container a
       ``ContainerRefEntry`` includes (once, repeated, or in a command).
       Anywhere else it is refused, naming ``own-entries``: a packet's
       own container; a meta-command's ``CommandContainer``; the container
       a ``CommandContainer`` extends through its ``BaseContainer``; a
       ``BaseMetaCommand``'s container; and another meta-command's
       ``CommandContainer`` that one extends under
       ``command-container-extend:own-arguments``. Those are inheritance,
       not inclusion, and their bases' entries are read on their own.

     Where a base's ``ErrorDetectCorrect`` may run into the derived
     container's transformed entries, ``own-entries`` leaves the check
     outside the transform, and ``whole-container`` puts both in one span,
     which ``transform-check`` (`reading-undefined-27`_) reads as before.
     A base's check stops before them only where it runs up to its field
     (``check-span:to-field``, from the start) and its field is in a base.
     Under ``own-entries``, one whose field is in a base and whose bits
     run on into them is `reading-undefined-27`_'s second case:
     ``transform-check:after`` covers the bytes as sent, as tcs-xtce 0 did
     for a packet, and the pins give it. One whose field is in the
     transformed entries is refused as ``check-into-transform``
     (`reading-undefined-74`_). Both readings hold alike for telemetry and commands,
     in the run-time codec and in the code generated for Rust, C and
     Python.

     ``derived-transform-span:tcsxtce-0`` and ``all:tcsxtce-0`` give
     ``own-entries`` everywhere (the user, 2026-12-25). tcs-xtce 0 read a
     packet's and a meta-command's own container so, but covered the
     whole container elsewhere, and so under the pin these now read
     differently, the transform no longer covering the inherited
     entries or the matched derived container:

     * a telemetry container a ``ContainerRefEntry`` includes once, and
       each copy of one it repeats;
     * a container a command includes, and a meta-command's
       ``CommandContainer`` a ``ContainerRefEntry`` includes;
     * the container a ``CommandContainer`` extends through its
       ``BaseContainer``, where that container is itself derived;
     * a ``BaseMetaCommand``'s ``CommandContainer`` that has a
       ``BaseContainer``, in a command that includes the derived one;
     * another meta-command's ``CommandContainer`` extended under
       ``command-container-extend:own-arguments``;
     * an included abstract container's transform, which no longer
       covers the derived containers matched after it.

     ``derived-transform-span:whole-container`` keeps tcs-xtce 0's
     reading for the included containers among these; for the others,
     which are inheritance, no reading keeps it.
