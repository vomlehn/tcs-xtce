143. .. _reading-undefined-143:

     **What a name directly after an index means** (`undefined 143`_).
     tcs-xtce refuses, as it reads the document, a ``parameterRef`` or
     ``outputParameterRef`` with a name directly after an index, with no
     ``.`` before it, such as ``ab[1]c``, ``ab.c[1]d``, ``S/ab[1]c`` or
     ``ab[1][2]c``, naming the value, the attribute and the element, and
     saying to put a ``.`` before a member's name, as in ``ab[1].c``. It
     does so whatever the length of the name before the index (see
     `contradictory 89`_), and no setting relaxes it.

     Why no option: no reading of the pattern is reasonable. Nothing in
     XTCE says what a name after an index would name: the annotation of
     ``ExpandedNameReferenceWithPathType`` says the reference is an array
     element or an aggregate member, the specification's "Note on Names"
     reserves ``.`` for a member and the square brackets for an index,
     and 660.1-G-2, 3.3.3.2, gives a member or a cell only after a ``.``
     or a bracket. A reading would be invented, not read, and the
     one plausible intent, a member of the indexed element, is what
     ``ab[1].c`` already says.
