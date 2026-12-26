* - ``message-match-layout``
  - ``reject``
  - A message whose criteria compare a parameter that the containers
    of the messages told apart with it don't all lay out at one place
    in a container they share is refused as unsupported
    (`incomplete 21`_).
* -
  - ``each-candidate``
  - Each message's criteria are tested in its own container. It was
    the default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
    own.
* -
  - ``shared-base``
  - The parameter must be laid out in a base the containers share.
    Source: the Element Description's "items of interest in a
    BaseContainer" (4.3.5, p. 4-155).
