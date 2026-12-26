* - ``auto-invert-count``
  - ``reject``
  - A fixed frame stream with an ``AutoInvert`` is refused as
    unsupported, as XTCE doesn't say what ``badFramesToAutoInvert``
    counts (`ambiguous 114`_).
* -
  - ``bits-searched``
  - Search inverts the bits after that many frames' worth of bits
    without finding the sync pattern. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: the schema's note on searching
    "for some number of bits".
* -
  - ``failed-verify``
  - The bits are inverted after that many failed attempts to verify a
    pattern found, since the stream last locked or was inverted.
    Source: the attribute's name, which counts bad frames.
