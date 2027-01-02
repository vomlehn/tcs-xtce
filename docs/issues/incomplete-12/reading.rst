12. .. _reading-incomplete-12:

    **When a stage that no verifier checks is reached**
    (`incomplete 12`_). A stage, other than ``release`` and ``failed``,
    that none of a meta-command's verifiers checks, its bases' included,
    is reached when the stage before it is reached, in the order
    ``VerifierEnumerationType`` gives them; a stage with no verifier
    before it in that order is reached on release. tcs-xtce acts on
    none of these stages: it reports each as written, and this is how a
    commanding system that uses its data is to read them.

    For a ``ParameterToSet`` on a meta-command with no verifiers at all,
    its bases' included, tcs-xtce follows the Element Description
    (4.4.5.3.7, p. 4-178), which takes such a command to have completed
    successfully, and refuses nothing. Why no option: the specification
    and the schemas leave the point open, and the Element Description
    settles it, as `Where the Element Description settles a point`_
    says.

    A ``ParameterToSet`` at ``complete``, given or by default, on a
    meta-command with verifiers but no ``CompleteVerifier``, its bases'
    included, is set once all the command's verifiers have passed
    (``failed`` not being a stage in the order, a ``FailedVerifier``
    doesn't count as one), and is never refused for the missing
    verifier (the user, 2026-12-31, Q-dp-3). Why no option: the XTCE 1.3
    schema sets the parameter "after the command has been verified (all
    verifications have passed)" (``ParameterToSetType``'s annotation,
    line 2255), and by default "when the command have all verifications
    complete" (``setOnVerification``'s annotation, line 2274), and the
    Element Description (4.4.5.3.7, p. 4-178) takes the stage as
    completed where no ``CompleteVerifier`` is given, whether the
    command has other verifiers or none. When the stages are reached in
    order this is the moment ``assumed`` gives, the last verifier's
    passing. A stage before it whose every verifier has an
    ``ArgumentRestrictionList`` is still `reading-undefined-156`_'s.

    For a ``ParameterToSet`` at a stage other than ``complete`` on a
    meta-command with some verifiers, an ``Interlock`` and an alarm
    suspension, which no document settles, ``--resolve-open
    stage-without-verifier`` chooses: ``reject``, the default, refuses a
    meta-command whose ``Interlock`` (its own or its nearest base's)
    waits for such a stage, one of whose alarm suspensions starts at
    one, or one with verifiers whose ``ParameterToSet`` (its own or a
    base's) has a ``setOnVerification`` naming one before ``complete``;
    ``assumed`` takes the stage as reached when the stage before it is,
    and reports it as given. ``tcsxtce-0`` takes ``assumed``. The
    Element Description takes such a stage as completed for a parameter
    to set (4.4.5.3.7), but doesn't say when, and the schema's "all
    verifications have passed" conflicts with taking it when the stage
    before it is, as later verifications may not have passed by then
    (the user, 2026-12-27, Q-180-1). A ``ParameterToSet``, an
    ``Interlock`` or an alarm suspension waiting for ``complete`` on a
    meta-command whose only verifiers, its bases' included, are
    ``FailedVerifier`` elements is left to this setting too, as no
    verifier it has marks a stage in the order, and its passing would
    mean the command failed. For those waits alone there is a third
    reading, ``failed-windows-close`` (the user, 2027-01-01, Q-dp-15 for
    a parameter to set, Q-dp-24 for the ``Interlock`` and the alarm
    suspension): ``complete`` is reached once every ``FailedVerifier``'s
    check window has closed without its condition holding; the parameter
    is set then, the ``Interlock`` released and the suspension started.
    If any holds, the command failed: the parameter isn't set, the
    ``Interlock`` is never released, and the suspension ends as the
    command fails. Where a ``FailedVerifier`` has an
    ``ArgumentRestrictionList``, which windows are waited for is
    `reading-undefined-156`_'s. Everything else this setting covers
    ``failed-windows-close`` refuses as ``reject`` does.
    A suspension or a parameter to set at ``release``, the default for
    a suspension, is never refused, and nor is one, or an ``Interlock``, at ``failed``,
    which `reading-undefined-154`_ and `reading-undefined-155`_ cover
    for a parameter to set. Nor is an alarm suspension of a meta-command
    with no verifiers at all, its bases' included: the Element
    Description (4.4.5.3.8, p. 4-179) takes such a command to have been
    released, and tcs-xtce follows it with no option, its suspensions
    starting at its release. A ``ParameterToSet`` at a stage whose
    every verifier has an ``ArgumentRestrictionList``, or, under
    ``assumed``, one reached from such a stage, is refused like an
    ``Interlock`` or an alarm suspension waiting for it (the user,
    2026-12-30 and 31, Q-asv-1 and Q-asv-2; see
    `reading-undefined-156`_ and `reading-undefined-157`_).

    The ``Interlock`` of a meta-command with no verifiers at all, waiting
    for a stage after ``release`` (``complete`` unless
    ``verificationToWaitFor`` says otherwise), is read by the same
    setting. The Element Description has no passage on an ``Interlock``
    waiting for a stage that no verifier checks; it says only that the
    ``Interlock`` "is tied to a verifier" (4.4.5.3.5.5, p. 4-174). So
    ``reject``, the default, refuses it, and ``assumed`` reads it by
    analogy with the parameter to set (4.4.5.3.7) and the alarm
    suspension (4.4.5.3.8): each stage is reached in turn from
    ``release``, and so the ``Interlock`` is released when the command
    is. tcs-xtce 0.8.1 and earlier read it so, as they read every such
    wait, and so read a document that ``reject`` now refuses.

    Under ``--resolve-open verifier-restricted:per-values``, not built
    yet (see `Not implemented`_), the same holds for argument values
    that leave the stage an ``Interlock`` waits for with no verifier,
    where every verifier of that stage has an
    ``ArgumentRestrictionList``: ``reject`` refuses the document, and
    ``assumed`` takes the stage as reached, as above, when the command
    is sent with such values. A CompleteVerifier restricted to an
    argument ``a`` of 1, with an ``Interlock`` waiting for
    ``complete``, so leaves a command sent with ``a`` = 2 with no
    verifier of ``complete``.
