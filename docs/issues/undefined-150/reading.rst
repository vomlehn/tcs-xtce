150. .. _reading-undefined-150:

     **White space at the ends of a Unit's text** (`undefined 150`_). By default tcs-xtce refuses a ``Unit``
     whose text starts or ends with a space, tab, carriage return or line
     feed (``--resolve-open unit-text-space:reject``), naming the type
     and the text. ``unit-text-space:as-written`` keeps the text as
     written, and ``unit-text-space:trim`` drops the white space at
     either end. White space inside the text, as in ``m / s``, is kept
     under every reading.
