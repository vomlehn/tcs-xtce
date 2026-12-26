21. .. _reading-incomplete-21:

    **Where a message's criteria find their values** (`incomplete
    21`_). Messages are told apart by their ``MatchCriteria``; those
    that tell a packet apart with one another are a ``MessageSet``'s, or
    a service's. Where their containers differ, and the criteria compare
    a parameter that the containers don't all lay out at one place in a
    container they share, tcs-xtce refuses each such message as
    unsupported by default (``--resolve-open
    message-match-layout:reject``), naming the parameter and the
    messages. Under ``message-match-layout:each-candidate``, tcs-xtce
    0's reading, each message's criteria are tested in its own
    container, as a container derived from it, each where its container
    lays the parameter out; ``message-match-layout:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. Under ``shared-base`` the parameter
    must be laid out in a base container the messages' containers all
    derive from, and a message whose isn't is refused, naming
    ``each-candidate``; it accepts the documents ``reject`` does, where
    both readings agree. The readings are tcs-xtce's own, applied alike
    in the generated Rust, C and Python and in the run-time codec.
