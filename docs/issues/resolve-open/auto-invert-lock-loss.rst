* - ``auto-invert-lock-loss``
  - ``reject``
  - A fixed frame stream with an ``AutoInvert`` is refused as
    unsupported, as XTCE doesn't say whether losing the lock undoes
    the inversion (`ambiguous 114`_).
* -
  - ``keep``
  - The inversion stays after the lock is lost. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``revert``
  - Losing the lock undoes the inversion. Source: tcs-xtce's own.
