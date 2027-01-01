67. .. _reading-contradictory-67:

    ``verificationProgressPercentage`` **at other stages** (`contradictory
    67`_). The attribute is an ``Interlock``'s, which tcs-xtce reports as
    data and never acts on (see Sending a command under `Supported
    XTCE`_). A ``verificationProgressPercentage`` with a stage other than
    ``queued`` or ``executing`` has no effect: the document is valid, and
    tcs-xtce reports the ``Interlock`` without the percentage, with a
    warning that says it doesn't apply at that stage.

    Why no option: the schema's annotation says the attribute "Only
    applies when the verificationToWaitFor attribute is 'queued' or
    'executing'" (XTCE 1.3 schema, line 2244; XTCE 1.2 schema, line
    2180). Being documentation, it can't make the document invalid (XTCE
    1.3, 6.3, p. 16), but it gives the attribute its meaning: none at
    other stages. The Element Description's example, which pairs it with
    ``complete`` and gives it an effect (4.4.5.3.5.4 and 4.4.5.3.5.5, p.
    4-174), contradicts the schema and, being informative, gives way.
    Earlier versions refused such an ``Interlock`` by default, or, under
    the reading ``as-given``, reported the percentage as given; the
    option is gone.
