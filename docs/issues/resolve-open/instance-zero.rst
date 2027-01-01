* - ``instance-zero``
  - ``reject``
  - A ``ParameterInstanceRef`` of instance 0 to a value the packet holds more
    than once before it, two entries' or a ``RepeatEntry``'s copies, is
    rejected, and so is a negative instance, which counts back from instance 0
    (`undefined 90`_), there and outside any packet; so is the commit to a
    current value table of a packet that holds more than once a parameter that a
    condition reads from the table (``CvtError::HeldTwice``).
* -
  - ``last``
  - A ``ParameterInstanceRef``'s instance 0 is the value decoded last
    (`contradictory 28`_), the last copy of a repeated entry, and a
    current value table's commit records each copy in the packet's
    order, so that the last is the entry's value. A negative instance
    counts back from it. It was the default before 1.0; ``tcsxtce-0``
    takes it.
* -
  - ``first-in-packet``
  - It is the first in the packet, as the schema has it, the first copy
    of a repeated entry, and a current value table's commit records the
    first copy. Nothing in the packet comes before it, so a negative
    instance there is refused.
