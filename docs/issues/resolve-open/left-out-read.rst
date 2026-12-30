* - ``left-out-read``
  - ``reject``
  - A condition that reads a parameter an entry before it holds, which
    the packet may leave out, such as an entry whose
    ``IncludeCondition`` doesn't hold, is refused as unsupported
    (`undefined 37`_). It is a change of default: tcs-xtce 0 read such
    a value as absent.
* -
  - ``absent``
  - Where the packet leaves the entry out, its value is absent, which
    ``absent-compare`` then reads. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``last-value``
  - Where the packet leaves the entry out, the condition reads the
    current value table's value, the value from the last packet that
    held it, as Yamcs reads it (``MatchCriteriaEvaluatorFactory``,
    Yamcs 5.14.2). Only the run-time codec keeps the table, through
    ``Mission::unpack_with``; the generated codecs refuse it.
