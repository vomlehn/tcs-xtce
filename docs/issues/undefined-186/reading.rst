186. .. _reading-undefined-186:

     **An AutoInvert in a VariableFrameStream** (`undefined 186`_).
     tcs-xtce refuses, as unsupported, a ``VariableFrameStream`` whose
     ``SyncStrategy`` has an ``AutoInvert`` (``--resolve-open
     variable-stream-auto-invert:reject``, its only resolution), naming
     the stream: no reasonable reading has yet been found, as XTCE
     describes ``AutoInvert`` only by a sync marker missed for some
     number of frames, and a variable stream has no sync marker, no frame
     length and no Verify state, so nothing gives what it would count or
     when it would invert the stream. tcs-xtce 0 ignored the
     ``AutoInvert``, which no reading gives, so ``tcsxtce-0`` and
     ``all:tcsxtce-0`` refuse it too. Leave out the ``AutoInvert``, and
     give the stream ``inverted="true"`` if its levels are known to be
     inverted.
