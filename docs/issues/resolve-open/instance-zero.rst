* - ``instance-zero``
  - ``reject``
  - A ``ParameterInstanceRef`` of instance 0 to a value the packet holds more
    than once before it is rejected; so is the commit to a current value
    table of a packet that holds more than once a parameter that a
    condition reads from the table (``CvtError::HeldTwice``).
* -
  - ``last``
  - A ``ParameterInstanceRef``'s instance 0 is the value decoded last
    (`contradictory 28`_), and a current value table's commit records
    each copy in the packet's order, so that the last is the entry's
    value. It was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``first-in-packet``
  - It is the first in the packet, as the schema has it, and a current
    value table's commit records the first copy.
