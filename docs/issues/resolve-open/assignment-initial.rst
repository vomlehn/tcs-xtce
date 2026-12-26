* - ``assignment-initial``
  - ``reject``
  - A meta-command whose ``ArgumentAssignment`` gives an argument of
    its base another value than the argument's ``initialValue``, its
    own or its type's, is refused as unsupported, with those derived
    from it (`undefined 37`_).
* -
  - ``assignment-wins``
  - The assignment fixes the value, which the meta-command sends; the
    ``initialValue`` is only where the argument starts. It was the
    default before 1.0; ``tcsxtce-0`` takes it, though the run-time
    codec then refuses to pack the ``initialValue`` against the
    assignment, as tcs-xtce 0's did. Source: tcs-xtce's own.
