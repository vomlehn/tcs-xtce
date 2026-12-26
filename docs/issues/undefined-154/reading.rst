154. .. _reading-undefined-154:

     **When a parameter to set at the failed stage is set**
     (`undefined 154`_). tcs-xtce gives a parameter to set to the
     application as data and never sets it (see Sending a command under
     `Supported XTCE`_), so the reading is one it reports: each parameter
     to set whose ``setOnVerification`` is ``failed`` carries
     ``failed_when``, which says when the application is to set it. It is
     absent (``None`` in Rust and Python, ``std::nullopt`` in C++,
     ``has_failed_when`` false in C) for every other
     ``setOnVerification``.

     By default tcs-xtce refuses as unsupported a meta-command with a
     parameter to set at ``failed``, its own or one it inherits
     (``--resolve-open set-on-failed:reject``).
     ``set-on-failed:failed-verifier`` reports, for a command that has a
     ``FailedVerifier``, its own or a base's, that the parameter is set
     only when that verifier passes (``failed_when`` ``failed-verifier``);
     for a command without one, `undefined 155`_ decides. A
     ``FailedVerifier`` counts whatever its ``ArgumentRestrictionList``,
     as a verifier does under `incomplete 12`_. Under every reading a
     parameter to set is set at most once for one command.

     To come: ``set-on-failed:any-failure``, which would report that the
     parameter is set whenever the command's verification ends in
     failure, a stage that timed out and failed it included
     (``failed_when`` ``any-failure``, a value the interfaces already
     name and never give). It rests on a reading of whether a stage that
     times out fails the command, which tcs-xtce doesn't have yet, and is
     to be built with it (see `Not implemented`_).

     The Rust, C, C++ and Python run-time interfaces report
     ``failed_when`` alike: Rust's ``ParameterToSet::failed_when``, an
     ``Option<FailedWhen>``; C's ``has_failed_when`` and ``failed_when``,
     an ``XTCE_DYN_FAILED_WHEN_`` code, in
     ``xtce_dyn_parameter_to_set_info``; C++'s ``failed_when``, a
     ``std::optional`` of that code; and Python's ``"failed_when"`` key,
     ``"failed-verifier"``, ``"any-failure"``, ``"never"``,
     ``"at-release"`` or ``None``. The generated code holds no parameters
     to set.
