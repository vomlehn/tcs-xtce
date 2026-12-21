* - ``instance-past``
  - ``reject``
  - A ``ParameterInstanceRef`` of a negative ``instance`` is refused as
    unsupported where ``from-latest`` and ``from-instance-zero`` pick
    different values (`undefined 90`_); under ``instance-zero:last``
    they agree.
* -
  - ``from-latest``
  - It is an earlier value of the parameter in the same packet, counted
    back from the latest; outside a packet, in a meta-command's
    verifiers and conditions, it is reported as written. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
    own.
* -
  - ``from-instance-zero``
  - It is an earlier value of the parameter in the same packet, counted
    back from instance 0, wherever ``instance-zero`` puts it; a packet
    without one that far back is refused. Source: tcs-xtce's own.
