126. .. _reading-undefined-126:

     **The prefix and suffix of zero** (`undefined 126`_). By default
     tcs-xtce refuses as unsupported a type whose values can be zero
     where its ``NumberFormat`` has a ``positivePrefix`` or
     ``positiveSuffix``, and refuses with ``Unformattable`` negative
     zero, and a negative float shown as zero once rounded, where it has
     any prefix or suffix, the default ``negativePrefix`` of ``-``
     included (``--resolve-open number-format-zero:reject``). Under
     ``by-sign`` zero takes the positive prefix and suffix, so that with
     a ``positivePrefix`` of ``+`` it is ``+0``, and negative zero takes
     the negative ones, so that -0.0, and -0.25 with no fraction digits,
     are ``-0``. The reading is tcs-xtce's own, applied alike in the
     generated Rust, C and Python and in the run-time codec.
