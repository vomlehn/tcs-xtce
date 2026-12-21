* - ``string-size-includes``
  - ``reject``
  - A string with a ``LeadingSize`` or a ``TerminationChar`` is refused
    as unsupported, as its fixed size or ``maxSizeInBits`` may count
    them or not (`undefined 12`_).
* -
  - ``counted-in``
  - The size tag and the terminator count in the fixed size, in
    ``maxSizeInBits`` and in a size another value gives, which is the
    string's whole allocation. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``counted-apart``
  - A fixed size and ``maxSizeInBits`` count the characters alone: the
    size tag takes bits of its own just before them, and the terminator
    just after them, a fixed-size string's terminator following it even
    where it fills its size. A terminated or tagged string whose size a
    ``DynamicValue`` or ``DiscreteLookupList`` gives is refused, as that
    size is its whole allocation, which leaves nothing outside it; this
    is a refusal only, as no reading fits both (use ``counted-in``).
