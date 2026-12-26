* - ``context-run``
  - ``reject``
  - Under a reading of ``alarm-context-count`` that counts each alarm
    definition's samples apart, an alarm with more than one definition,
    any of them with ``minViolations`` or ``minConformance`` above 1,
    is to be refused as unsupported, as XTCE doesn't say what a
    context's run does while another context applies (`undefined
    89`_). No such reading is built yet, so it refuses nothing.
* -
  - ``pause``
  - A definition's run keeps its count while another definition judges
    the samples. Source: tcs-xtce's own. Not implemented: giving it is
    an error until ``alarm-context-count:count-per-context`` is built.
* -
  - ``reset``
  - A definition's run starts again from zero each time its context
    applies again. Source: tcs-xtce's own. Not implemented, as
    ``pause``.
