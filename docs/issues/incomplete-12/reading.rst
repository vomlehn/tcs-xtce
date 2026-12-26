12. .. _reading-incomplete-12:

    **When a stage that no verifier checks is reached**
    (`incomplete 12`_). A stage, other than ``release`` and ``failed``,
    that none of a meta-command's verifiers checks, its bases' included,
    is reached when the stage before it is reached, in the order
    ``VerifierEnumerationType`` gives them; a stage with no verifier
    before it in that order is reached on release. tcs-xtce acts on
    none of these stages: it reports each as written, and this is how a
    commanding system that uses its data is to read them.

    For a ``ParameterToSet``, tcs-xtce follows the Element Description
    (4.4.5.3.7, p. 4-178), which says that a command with no verifier of
    the stage a parameter is set at is taken to have reached it, and
    refuses nothing. Why no option: the specification and the schemas
    leave the point open, and the Element Description settles it, as
    `Where the Element Description settles a point`_ says.

    For an ``Interlock`` and an alarm suspension, which the Element
    Description doesn't settle, ``--resolve-open stage-without-verifier``
    chooses: ``reject``, the default, refuses a meta-command whose
    ``Interlock`` (its own or its nearest base's) waits for such a
    stage, or one of whose alarm suspensions starts at one; ``assumed``
    reads the stage as a parameter to set's is read, and reports it as
    given. ``tcsxtce-0`` takes ``assumed``. A suspension at
    ``release``, the default, is never refused, and nor is one, or an
    ``Interlock``, at ``failed``. Nor is an alarm suspension of a
    meta-command with no verifiers at all, its bases' included: the
    Element Description (4.4.5.3.8, p. 4-179) takes such a command to
    have been released, and tcs-xtce follows it with no option, its
    suspensions starting at its release.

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
