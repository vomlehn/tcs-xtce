* - ``string-size-includes``
  - ``reject``
  - A ``Variable`` string, which has a ``LeadingSize`` or a
    ``TerminationChar``, is refused as unsupported, as its
    ``maxSizeInBits`` may count them or not (`undefined 12`_). A fixed
    size always counts them, under every reading.
* -
  - ``counted-in``
  - The size tag and the terminator count in ``maxSizeInBits`` and in a
    size another value gives, which is the string's whole allocation. It
    was the default before 1.0; ``tcsxtce-0`` takes it. Source:
    tcs-xtce's own.
* -
  - ``counted-apart``
  - ``maxSizeInBits`` counts the characters alone: the size tag takes
    bits of its own just before them, and the terminator just after
    them. A terminated or tagged string whose size a ``DynamicValue`` or
    ``DiscreteLookupList`` gives is refused, as that size is its whole
    allocation, which leaves nothing outside it; this is a refusal only,
    as no reading fits both (use ``counted-in``).
