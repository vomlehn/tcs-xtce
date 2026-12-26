* - ``stream-sources``
  - ``reject``
  - A stream fed from two places, through a ``StreamRef`` or a
    ``CustomStream``, is refused as unsupported, with the streams it
    feeds (`undefined 84`_). It is the only resolution, as no reading
    is reasonable (see `reading-undefined-84`_).
