* - ``custom-stream-line-code``
  - ``reject``
  - A ``CustomStream`` whose ``pcmType`` isn't ``NRZL``, or whose
    ``inverted`` is ``true``, is refused as unsupported, as XTCE doesn't
    say whether they apply before or after its ``DecodingAlgorithm``
    (`undefined 187`_). It is the only resolution, as no reasonable
    reading has yet been found (see `reading-undefined-187`_). tcs-xtce
    0 ignored them, which no reading gives, so ``tcsxtce-0`` takes
    ``reject`` too.
