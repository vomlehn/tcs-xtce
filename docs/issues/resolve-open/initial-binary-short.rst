* - ``initial-binary-short``
  - ``reject``
  - A binary ``initialValue`` shorter than its size is rejected, as
    XTCE doesn't say what fills it out (`incomplete 2`_).
* -
  - ``pad``
  - It is padded with zeros at the front, as tcs-xtce did before.
