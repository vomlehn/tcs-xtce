63. .. _reading-contradictory-63:

    **The significance levels, and what they mean** (`contradictory 63`_).
    tcs-xtce follows the XTCE 1.2 and 1.3 schemas: a ``consequenceLevel``
    is one of ``normal``, ``vital``, ``critical``, ``forbidden``,
    ``user1`` and ``user2``, ``normal`` when not given, and is reported
    as given, with no meaning attached; what a level demands is the
    application's to decide. The specifications' levels (``none``,
    ``watch``, ``warning``, ``distress`` and ``severe``) are refused by
    the reader.

    Why no option: tcs-xtce reports a ``consequenceLevel`` as written and never
    acts on it, so none of its output depends on the reading; a program that
    acts on it meets the point itself.
