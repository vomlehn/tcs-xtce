187. .. _reading-undefined-187:

     **A CustomStream's line code and inversion** (`undefined 187`_).
     tcs-xtce gives a ``CustomStream``'s ``DecodingAlgorithm`` the bytes
     of its input as they come, and refuses, as unsupported, one whose
     ``pcmType`` isn't ``NRZL`` or whose ``inverted`` is ``true``
     (``--resolve-open custom-stream-line-code:reject``, its only
     resolution), naming the stream: no reasonable reading has yet been
     found, as nothing in XTCE places the line code and the inversion
     before the ``DecodingAlgorithm`` or after it, and either could hold
     of an algorithm XTCE leaves to the application. The defaults, written
     or not, pass the bytes on unchanged and are read. tcs-xtce 0 ignored
     them, which no reading gives, so ``tcsxtce-0`` and
     ``all:tcsxtce-0`` refuse them too. Decode the line code and any
     inversion in the ``DecodingAlgorithm``.
