65. .. _reading-contradictory-65:

    **A transmission constraint's** ``timeOut`` (`contradictory 65`_). No
    reading needed: tcs-xtce reports a transmission constraint's
    ``timeOut`` as data and never acts on it (see Sending a command under
    `Supported XTCE`_), so the application decides whether the command
    fails or may be sent when the time runs out.

    Why no option: tcs-xtce reports a transmission constraint's ``timeOut`` as
    written and never acts on it, so none of its output depends on the reading;
    a program that acts on it meets the point itself.
