153. .. _reading-undefined-153:

     **When the alarm of a command parameter's value is checked**
     (`undefined 153`_). By default tcs-xtce refuses, as it reads the
     document, a value whose type is a parameter type a
     ``CommandMetaData`` defines with an alarm (its own, or a member's
     or an element's) where something other than decoding gives it its
     value: a ``ParameterToSet`` that sets it, and a container or
     meta-command of the ``CommandMetaData`` that packs it, whose value
     the program sets (``--resolve-open command-alarm-check:reject``).
     Each refusal names the meta-command, container or
     ``ParameterToSet``, the value and the issue.
     ``command-alarm-check:on-set`` checks the alarm each time the
     value is set, as a decoded value's is checked when it arrives: each
     ``ParameterToSet`` that sets such a value says so
     (``check_alarm``), for the program that sets it to check its
     alarm, and ``Mission::set_alarms`` gives the levels of the values
     set in a store, as ``Mission::alarms`` gives a decoded packet's.
     ``command-alarm-check:decode-only`` checks it only on a value
     decoded: no ``ParameterToSet`` asks for it, and
     ``Mission::set_alarms`` is refused, naming both readings. Under
     every reading, a decoded value's alarm is checked as any other's.
     ``decode-only`` was the reading before 1.0, which ``tcsxtce-0``
     gives.
