190. .. _reading-undefined-190:

     **A negative** ``timeOut`` **or** ``suspenseTime`` (`undefined
     190`_). tcs-xtce refuses, as unsupported, a meta-command whose
     ``TransmissionConstraint`` has a negative ``timeOut`` or whose
     ``ParameterToSuspendAlarmsOn`` has a negative ``suspenseTime``
     (``--resolve-open negative-duration:reject``, its only resolution),
     naming the attribute: no reasonable reading exists, as treating it
     as zero would hide a slip in typing, and nothing says what else it
     would mean (the user, 2026-12-22). A negative zero, such as
     ``-PT0S``, is zero, as XML Schema makes it, and is read. tcs-xtce 0
     took a negative one as given, which no reading gives, so
     ``tcsxtce-0`` and ``all:tcsxtce-0`` refuse it too. With
     ``--skip-unsupported`` the meta-command is left out.
