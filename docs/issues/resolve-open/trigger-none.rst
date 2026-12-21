* - ``trigger-none``
  - ``reject``
  - A ``CustomAlgorithm`` without a ``TriggerSet`` is refused as
    unsupported in a packet that holds one of its inputs
    (`undefined 127`_).
* -
  - ``never``
  - No packet runs it. It was the default before 1.0; ``tcsxtce-0``
    takes it. Source: tcs-xtce's own.
* -
  - ``any-input``
  - A packet that holds one of its inputs runs it, as one that holds a
    parameter of an ``OnParameterUpdateTrigger`` does, and
    ``trigger-update`` applies. Source: tcs-xtce's own.
