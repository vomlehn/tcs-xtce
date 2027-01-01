33. .. _reading-contradictory-33:

    **The default** ``rangeForm`` (`contradictory 33`_). tcs-xtce takes
    an alarm range without a ``rangeForm`` as of the outside form, the
    schema's default, always: a value outside it is in alarm.

    Why no option: both schemas give ``rangeForm`` the default
    ``outside``, on ``AlarmRangesType`` and on ``MultiRangeType`` alike
    (XTCE 1.3 schema, lines 5791 and 6160; XTCE 1.2 schema, lines 5411
    and 5742), and an XML Schema attribute default is what a document
    that leaves the attribute out has; the annotations of both call
    ``outside`` the default too. The Element Description agrees in
    4.3.2.3.7.2.1 (p. 4-58) and 4.3.2.3.8.1 (p. 4-64, "the opposite of
    its default, to inside"), but conflicts with it in two sentences,
    4.3.2.3.7.6 (p. 4-62) and the last of 4.3.2.3.8.1 (p. 4-64), which
    call inside "the default". tcs-xtce follows the schema: the XTCE 1.3
    specification makes the schema its normative part (clause 2, p. 1,
    and 6.3, p. 16), and 660.1-G-2 is an Informational Report. Earlier
    versions had a ``--resolve-open`` option for the point,
    ``range-form``, which refused such a range by default; its reading
    ``outside``, tcs-xtce 0's, is what tcs-xtce now always does, and its
    reading ``inside`` is gone.
