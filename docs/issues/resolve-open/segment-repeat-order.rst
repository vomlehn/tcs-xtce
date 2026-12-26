* - ``segment-repeat-order``
  - ``reject``
  - A parameter's segment entry with an ``order`` that a
    ``RepeatEntry`` repeats a fixed number of times, more than once, is
    refused as unsupported (`undefined 87`_).
* -
  - ``count-up``
  - The repeats are the parts numbered up from the ``order``. Source:
    tcs-xtce's own. It was the default before 1.0; ``tcsxtce-0`` takes
    it.
* -
  - ``same``
  - Every repeat is the part the ``order`` numbers, the repeats one
    after another in packet order. Source: tcs-xtce's own.
