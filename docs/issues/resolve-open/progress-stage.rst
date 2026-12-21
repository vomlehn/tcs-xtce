* - ``progress-stage``
  - ``reject``
  - An ``Interlock`` with a ``verificationProgressPercentage`` and a
    ``verificationToWaitFor`` other than ``queued`` or ``executing`` is
    refused as unsupported (`contradictory 67`_).
* -
  - ``as-given``
  - It is reported as given, with a warning. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: the Element Description
    (4.4.5.3.5.4, p. 4-174).
