* - ``instance-zero``
  - ``reject``
  - A ``ParameterInstanceRef`` of instance 0 to a value the packet holds more
    than once before it is rejected.
* -
  - ``last``
  - A ``ParameterInstanceRef``'s instance 0 is the value decoded last
    (`contradictory 28`_). It was the default before 1.0;
    ``tcsxtce-0`` takes it.
* -
  - ``first-in-packet``
  - It is the first in the packet, as the schema has it.
