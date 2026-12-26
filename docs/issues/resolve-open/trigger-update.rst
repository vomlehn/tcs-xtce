* - ``trigger-update``
  - ``reject``
  - An algorithm that a packet triggers only by holding a parameter of
    one of its ``OnParameterUpdateTrigger`` elements is refused as
    unsupported, as XTCE doesn't say whether a value equal to the last
    one is an update (`ambiguous 104`_).
* -
  - ``every-sample``
  - Every value the packet holds is an update. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``changed-value``
  - Only a value that differs from the last is. Not implemented: it
    needs a processor (see `reading-ambiguous-104`_).
