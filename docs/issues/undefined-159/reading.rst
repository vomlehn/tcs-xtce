159. .. _reading-undefined-159:

     **What a derived container's own check covers** (`undefined 159`_).
     tcs-xtce reads the ``ErrorDetectCorrect`` of a container with a
     ``BaseContainer``, or of a ``CommandContainer`` that extends its
     ``BaseMetaCommand``'s container, that has no transform algorithms of
     its own, as covering the whole packet or command from its start,
     inherited entries too, and, for a container a ``ContainerRefEntry``
     includes, the whole container from its start; where the bits stop is
     `undefined 25`_'s. It holds alike for telemetry and commands, in the
     run-time codec and in the code generated for Rust, C and Python.

     Why no option: the specification says only that a container may
     extend another, and the schema and the Element Description together
     settle it. The Element Description copies the parent's
     ``EntryList`` "to the beginning of the child's EntryList"
     (4.3.4.9.5.2 b), p. 4-152, and Table 4-19, p. 4-153), so a derived
     container starts with its inherited entries; the schema applies a
     check "to all or part of this container definition" (XTCE 1.3
     schema, lines 4826 to 4843) and starts its bits "at the beginning or
     the end of the container" (line 3966), which is the start of those
     inherited entries. No text takes "container" to mean only a derived
     container's own entries. XTCE 1.2's ``reference`` attributes have no
     annotation, so there the start of the container is implied rather
     than stated. tcs-xtce so follows the Element Description, as `Where
     the Element Description settles a point`_ says. Earlier versions had
     a ``--resolve-open`` option for the point, ``derived-check-span``,
     which refused such a check by default; its reading ``whole-packet``,
     tcs-xtce 0's, is what tcs-xtce now always does.
