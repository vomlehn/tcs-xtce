45. .. _reading-undefined-45:

    **Static alarm ranges that don't nest** (`undefined 45`_). tcs-xtce
    takes each level's range as written, whether or not the ranges nest,
    and a value in the ranges of more than one level is at the most severe
    of them.

    Why no option: the only text that says the ranges nest is the
    documentation of ``AlarmRangesType`` (XTCE 1.3 schema, line 5760; XTCE
    1.2 schema, line 5380), and only the schema and the rules its appinfo
    annotations state make a document invalid (XTCE 1.3, 6.3, p. 16), so
    ranges that don't nest are valid. ``rangeForm`` gives each level's
    range its set of values (line 5791), and where a value lies in more
    than one level's set the Element Description gives the more severe
    level (4.3.2.3.7.2.1 and 4.3.2.3.7.2.2, pp. 4-58 and 4-59), as XTCE
    1.1 said of ranges that overlap; any meaning given to such ranges
    gives that. Earlier versions refused them by default, with the
    ``--resolve-open`` issue ``alarm-nesting`` and its reading
    ``most-severe`` to allow them; the issue is gone.
