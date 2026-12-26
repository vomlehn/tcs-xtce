94. .. _reading-undefined-94:

    **No context and no default calibrator** (`undefined 94`_). An
    encoding's ``DefaultCalibrator`` applies "when no Context Calibrators
    are provided or evaluate to true" (XTCE 1.3 schema,
    ``IntegerDataEncodingType``, line 4148), but it is optional, and
    nothing says what the engineering value is where there is none and
    no context matches. Under ``--resolve-open context-no-match:raw``,
    tcs-xtce 0's reading, it is the raw value, as for a type with no
    calibrator (a time's units, scale and offset still apply). Under
    ``context-no-match:runtime-error`` decoding and encoding refuse the
    value with ``Calibration``.

    By default tcs-xtce refuses as unsupported an encoding with context
    calibrators and no ``DefaultCalibrator`` (``--resolve-open
    context-no-match:reject``), unless its contexts always match: as far
    as tcs-xtce can tell, where one context compares a value that is
    never absent with a constant by ``==`` and another compares it with
    the same constant by ``!=``. Contexts that cover every value in some
    other way, such as by ranges, are refused all the same. The reading
    of tcs-xtce 0 is ``context-no-match:raw``, which
    ``context-no-match:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    `Contradictory 13`_, a context that replaces the default with
    nothing, is near it.
